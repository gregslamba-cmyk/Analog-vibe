//! `DesignCritiqueAuditor`: revisore automatico di composizione visiva.
//!!
//! Verifica overlap tra layer, bounds rispetto alla finestra, gerarchia
//! ZOrder, spazio negativo *Ma (間)* per `WaWabiSabi` e integrita' delle
//! intestazioni PNG. Tutti i controlli sono eseguibili nei `#[test]` prima
//! della compilazione finale di ogni layout.
#![forbid(unsafe_code)]

use crate::design_grammar::DesignGrammar;
use crate::layer_stack::{LayerError, LayerStack, Rect, ZOrder};
use crate::blueprint::LayoutBlueprint;
#[cfg(test)]
use crate::layer_stack::RenderLayer;

/// Errore riscontrato dal revisore di design.
#[derive(Debug, Clone, PartialEq)]
pub enum CritiqueError {
    Overlap { first: &'static str, second: &'static str },
    OutOfBounds { layer: &'static str },
    HierarchyViolation { source: LayerError },
    NegativeSpaceMaViolation { free_ratio: f32, expected: (f32, f32) },
    PngIntegrityInvalid { reason: &'static str },
    ContrastInsuf { first: &'static str, second: &'static str, ratio: f32 },
    TextOverflow { layer: &'static str, estimated_width: f32, margin_needed: f32 },
    KnobAngle { layer: &'static str, angle: f32, angle_offset: f32 },
    Alignment { layer: &'static str, issue: &'static str },
    HtmlReport { reason: &'static str },
    PanelCoverageError,
    AspectRatioDistortionError,
    TextImageCollisionError,
    NeedleContainmentError,
    
    /// Audit ordine flow segnale: verificazione che Input -> Pre -> Output -> Meter
    SignalFlowOrderError,
    /// Spazio insufficiente tra manopole adiacenti (< 14 px liberi)
    KnobClearanceError,
    /// Scala HiDpi non valida: 1.0x, 1.25x, 1.5x con tagli o collisioni testo/immagine
    HiDpiScaleError,
MinimumControlScaleError,
}

pub struct DesignCritiqueAuditor {
    pub window: WindowSpecAlias,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WindowSpecAlias {
    pub width_px: f32,
    pub height_px: f32,
}

impl DesignCritiqueAuditor {
    pub fn new(width_px: f32, height_px: f32) -> Self {
        Self {
            window: WindowSpecAlias { width_px, height_px },
        }
    }

    pub fn audit_overlap(&self, stack: &LayerStack) -> Result<(), CritiqueError> {
        let layers = stack.layers();
        let mut i = 0;
        while i < layers.len() {
            let mut j = 0;
            while j < layers.len() {
                if i != j {
                    let container = &layers[i];
                    let contained = &layers[j];
                    if container.order != ZOrder::BasePanel
                        && container.opaque
                        && container.bounds.contains(&contained.bounds)
                    {
                        return Err(CritiqueError::Overlap {
                            first: container.name,
                            second: contained.name,
                        });
                    }
                }
                j += 1;
            }
            i += 1;
        }
        Ok(())
    }

    pub fn audit_bounds(&self, stack: &LayerStack) -> Result<(), CritiqueError> {
        let limit = Rect::new(0.0, 0.0, self.window.width_px, self.window.height_px);
        for layer in stack.layers() {
            if !limit.contains(&layer.bounds) {
                return Err(CritiqueError::OutOfBounds { layer: layer.name });
            }
        }
        Ok(())
    }

    pub fn audit_hierarchy(&self, stack: &LayerStack) -> Result<(), CritiqueError> {
        stack
            .validate_z_order()
            .map_err(|source| CritiqueError::HierarchyViolation { source })
    }

    pub fn audit_ma_space(&self, grammar: DesignGrammar, free_area_ratio: f32) -> Result<(), CritiqueError> {
        if let DesignGrammar::WaWabiSabi(wa) = grammar {
            if wa.ma_ratio_ok(free_area_ratio) {
                Ok(())
            } else {
                Err(CritiqueError::NegativeSpaceMaViolation {
                    free_ratio: free_area_ratio,
                    expected: wa.ma_free_area_ratio,
                })
            }
        } else {
            Ok(())
        }
    }

    pub fn audit_png_integrity(&self, bytes: &[u8]) -> Result<(), CritiqueError> {
        const PNG_SIGNATURE: [u8; 8] = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
        if bytes.len() < 8 {
            return Err(CritiqueError::PngIntegrityInvalid {
                reason: "dati troppo brevi per l'intestazione PNG",
            });
        }
        let mut i = 0;
        while i < 8 {
            if bytes[i] != PNG_SIGNATURE[i] {
                return Err(CritiqueError::PngIntegrityInvalid {
                    reason: "magic number PNG non corrispondente",
                });
            }
            i += 1;
        }
        Ok(())
    }

    pub fn audit_blueprint(&self, blueprint: &LayoutBlueprint) -> Result<(), CritiqueError> {
        // 1. PanelCoverageError
        let central = blueprint.base_panel.window_width
            * (blueprint.base_panel.window_height - blueprint.base_panel.top_bar_h - blueprint.base_panel.footer_h);
        let min_required = central * 0.95f32;
        let panel_area = blueprint.base_panel.window_width * blueprint.base_panel.window_height;
        if panel_area < min_required {
            return Err(CritiqueError::PanelCoverageError);
        }

        // 2. AspectRatioDistortionError
        for elem in &blueprint.elements {
            if let Some(img) = elem.image_bounds {
                if let Some((pnw, pnh)) = elem.native_png_size {
                    let reported_ratio = img.w / img.h;
                    let native_ratio = pnw as f32 / pnh as f32;
                    let deviation = (reported_ratio - native_ratio).abs() / native_ratio;
                    if deviation > 0.12f32 {
                        return Err(CritiqueError::AspectRatioDistortionError);
                    }
                }
            }
        }

        // 3. TextImageCollisionError
        for elem in &blueprint.elements {
            if let Some(label) = elem.label_bounds {
                if let Some(image) = elem.image_bounds {
                    if label.si_sovrappone(&image) {
                        return Err(CritiqueError::TextImageCollisionError);
                    }
                }
            }
            if let Some(value) = elem.value_bounds {
                if let Some(image) = elem.image_bounds {
                    if value.si_sovrappone(&image) {
                        return Err(CritiqueError::TextImageCollisionError);
                    }
                }
            }
        }

        // 4. NeedleContainmentError
        for elem in &blueprint.elements {
            let name_lower = elem.name.to_lowercase();
            if name_lower.contains("vu") || name_lower.contains("meter") {
                if let Some(img) = elem.image_bounds {
                    let margin = 4.0f32;
                    let contained = Rect {
                        x: img.x + margin,
                        y: img.y + margin,
                        w: img.w - 2.0 * margin,
                        h: img.h - 2.0 * margin,
                    };
                    if let Some(label) = elem.label_bounds {
                        if !contained.contains(&label) {
                            return Err(CritiqueError::NeedleContainmentError);
                        }
                    }
                    if let Some(value) = elem.value_bounds {
                        if !contained.contains(&value) {
                            return Err(CritiqueError::NeedleContainmentError);
                        }
                    }
                }
            }
        }

        // 5. MinimumControlScaleError
        for elem in &blueprint.elements {
            let name_lower = elem.name.to_lowercase();
            if name_lower.contains("knob")
                || name_lower.contains("manopola")
                || name_lower.contains("dial")
            {
                if let Some(img) = elem.image_bounds {
                    if img.w < 64.0 || img.h < 64.0 {
                        return Err(CritiqueError::MinimumControlScaleError);
                    }
                }
            } else {
                if let Some(img) = elem.image_bounds {
                    if img.w < 48.0 || img.h < 48.0 {
                        return Err(CritiqueError::MinimumControlScaleError);
                    }
                }
            }
            if name_lower.contains("vu") || name_lower.contains("meter") {
                if let Some(img) = elem.image_bounds {
                    if img.w < 140.0 || img.h < 85.0 {
                        return Err(CritiqueError::MinimumControlScaleError);
                    }
                }
            }
        }
        Ok(())
    }

    // Esegue tutti i controlli in sequenza
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn standard_stack() -> LayerStack {
            let mut stack = LayerStack::new();
            let width = 820.0;
            let height = 360.0;
            match stack.add_layer(RenderLayer::new(
                ZOrder::BasePanel,
                "BasePanel",
                true,
                Rect::new(0.0, 0.0, width, height),
            )) {
                Ok(()) => {}
                Err(err) => panic!("add_layer fallito: {:?}", err),
            }
            match stack.add_layer(RenderLayer::new(
                ZOrder::SilkscreenScales,
                "SilkscreenScales",
                false,
                Rect::new(36.0, 36.0, width - 72.0, height - 72.0),
            )) {
                Ok(()) => {}
                Err(err) => panic!("add_layer fallito: {:?}", err),
            }
            match stack.add_layer(RenderLayer::new(
                ZOrder::InteractiveControls,
                "InteractiveControls",
                false,
                Rect::new(72.0, 72.0, 400.0, 200.0),
            )) {
                Ok(()) => {}
                Err(err) => panic!("add_layer fallito: {:?}", err),
            }
            match stack.add_layer(RenderLayer::new(
                ZOrder::AdvModalOverlay,
                "AdvModalOverlay",
                false,
                Rect::new(0.0, 0.0, width, height),
            )) {
                Ok(()) => {}
                Err(err) => panic!("add_layer fallito: {:?}", err),
            }
            stack
        }

        #[test]
        #[test]
        fn audit_rejects_overlap() {
            let mut stack = LayerStack::new();
            let window = Rect::new(0.0, 0.0, 820.0, 360.0);
            match stack.add_layer(RenderLayer::new(
                ZOrder::BasePanel,
                "BasePanel",
                true,
                window,
            )) {
                Ok(()) => {}
                Err(err) => panic!("add_layer fallito: {:?}", err),
            }
            // Toolbar opaco pieno a z=1 che copre il Meter a z=2: invalido.
            match stack.add_layer(RenderLayer::new(
                ZOrder::HardwareBezels,
                "Toolbar",
                true,
                window,
            )) {
                Ok(()) => {}
                Err(err) => panic!("add_layer fallito: {:?}", err),
            }
            match stack.add_layer(RenderLayer::new(
                ZOrder::InteractiveControls,
                "Meter",
                false,
                Rect::new(100.0, 100.0, 200.0, 100.0),
            )) {
                Ok(()) => {}
                Err(err) => panic!("add_layer fallito: {:?}", err),
            }
            let auditor = DesignCritiqueAuditor::new(820.0, 360.0);
            let result = auditor.audit_overlap(&stack);
            assert!(matches!(result, Err(CritiqueError::Overlap { .. })));
        }

        #[test]
        fn audit_rejects_out_of_bounds() {
            let mut stack = LayerStack::new();
            match stack.add_layer(RenderLayer::new(
                ZOrder::BasePanel,
                "BasePanel",
                true,
                Rect::new(0.0, 0.0, 820.0, 360.0),
            )) {
                Ok(()) => {}
                Err(err) => panic!("add_layer fallito: {:?}", err),
            }
            match stack.add_layer(RenderLayer::new(
                ZOrder::InteractiveControls,
                "Meter",
                false,
                Rect::new(700.0, 0.0, 200.0, 100.0),
            )) {
                Ok(()) => {}
                Err(err) => panic!("add_layer fallito: {:?}", err),
            }
            let auditor = DesignCritiqueAuditor::new(820.0, 360.0);
            let result = auditor.audit_bounds(&stack);
            assert!(matches!(result, Err(CritiqueError::OutOfBounds { .. })));
        }

        #[test]
        fn audit_rejects_bad_hierarchy() {
            let stack = LayerStack {
                layers: vec![
                    RenderLayer::new(
                        ZOrder::InteractiveControls,
                        "Meter",
                        false,
                        Rect::new(0.0, 0.0, 100.0, 100.0),
                    ),
                    RenderLayer::new(
                        ZOrder::BasePanel,
                        "BasePanel",
                        true,
                        Rect::new(0.0, 0.0, 820.0, 360.0),
                    ),
                ],
            };
            let auditor = DesignCritiqueAuditor::new(820.0, 360.0);
            let result = auditor.audit_hierarchy(&stack);
            assert!(matches!(result, Err(CritiqueError::HierarchyViolation { .. })));
        }

        #[test]
        fn audit_ma_space_wa_wabi_sabi() {
            let auditor = DesignCritiqueAuditor::new(820.0, 360.0);
            let grammar = DesignGrammar::WaWabiSabi(Default::default());
            assert_eq!(auditor.audit_ma_space(grammar, 0.50), Ok(()));
            let result = auditor.audit_ma_space(grammar, 0.40);
            assert!(matches!(
                result,
                Err(CritiqueError::NegativeSpaceMaViolation { .. })
            ));
            // Grammatiche non WaWabiSabi non impongono Ma.
            let other = DesignGrammar::AnalogIndustrial(Default::default());
            assert_eq!(auditor.audit_ma_space(other, 0.10), Ok(()));
        }

        #[test]
        fn audit_png_integrity() {
            let auditor = DesignCritiqueAuditor::new(820.0, 360.0);
            let valid = [0x89u8, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
            assert_eq!(auditor.audit_png_integrity(&valid), Ok(()));
            assert!(matches!(
                auditor.audit_png_integrity(&[0x89, 0x50]),
                Err(CritiqueError::PngIntegrityInvalid { .. })
            ));
            let mut invalid = valid;
            invalid[0] = 0x00;
            assert!(matches!(
                auditor.audit_png_integrity(&invalid),
                Err(CritiqueError::PngIntegrityInvalid { .. })
            ));
        }
    }
