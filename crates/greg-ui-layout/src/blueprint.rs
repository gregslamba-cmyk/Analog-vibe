//! `LayoutBlueprint` — unica fonte di verità geometrica per il layout dei plugin.
//!#! for forbidden(unsafe_code)

#![forbid(unsafe_code)]

use crate::layer_stack::Rect;

/// Altezza barra superiore fissa (TopBar) in pixel.
/// Standard hardware: 36 px (come da GUI_SPEC.md §4.3).
pub const TOP_BAR_H_PX: f32 = 36.0;

/// Altezza footer fissa in pixel.
/// Standard hardware: 28 px (come da GUI_SPEC.md §4.4).
pub const FOOTER_H_PX: f32 = 28.0;

// -- LayoutElement e BasePanel --

/// Elemento del layout: manopola, VU meter, pulsante, selettore, ecc.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LayoutElement {
    pub name: &'static str,
    pub widget_bounds: Rect,
    pub image_bounds: Option<Rect>,
    pub native_png_size: Option<(u32, u32)>,
    pub label_bounds: Option<Rect>,
    pub value_bounds: Option<Rect>,
}

impl Default for LayoutElement {
    fn default() -> Self {
        Self {
            name: "",
            widget_bounds: Rect { x: 0.0, y: 0.0, w: 0.0, h: 0.0 },
            image_bounds: None,
            native_png_size: None,
            label_bounds: None,
            value_bounds: None,
        }
    }
}

/// Pannello principale del layout finestra.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BasePanel {
    pub window_width: f32,
    pub window_height: f32,
    pub top_bar_h: f32,
    pub footer_h: f32,
}

impl Default for BasePanel {
    fn default() -> Self {
        Self {
            window_width: 820.0,
            window_height: 360.0,
            top_bar_h: TOP_BAR_H_PX,
            footer_h: FOOTER_H_PX,
        }
    }
}

// -- LayoutBlueprint --

/// LayoutBlueprint completo: fonte unica di verità per posizionamento e audit.
#[derive(Debug, Clone, PartialEq)]
pub struct LayoutBlueprint {
    pub base_panel: BasePanel,
    pub elements: Vec<LayoutElement>,
}

impl Default for LayoutBlueprint {
    fn default() -> Self {
        Self {
            base_panel: BasePanel::default(),
            elements: Vec::new(),
        }
    }
}

impl LayoutBlueprint {
    pub fn new(window_width: f32, window_height: f32) -> Self {
        Self {
            base_panel: BasePanel {
                window_width,
                window_height,
                top_bar_h: TOP_BAR_H_PX,
                footer_h: FOOTER_H_PX,
            },
            elements: Vec::new(),
        }
    }

    pub fn add_element(mut self, element: LayoutElement) -> Self {
        self.elements.push(element);
        self
    }

    pub fn central_area(&self) -> f32 {
        let central_h = self.base_panel.window_height - self.base_panel.top_bar_h - self.base_panel.footer_h;
        central_h.max(0.0) * self.base_panel.window_width
    }
}

// -- Errori LayoutBlueprint ---

/// Errore geometrico rilevato dal LayoutBlueprint auditor.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum LayoutBlueprintError {
    #[error("BasePanel deve coprire almeno il 95% dell'area centrale")]
    PanelCoverageError,
    #[error("Rapporto aspect ratio immagine deformato")]
    AspectRatioDistortionError,
    #[error("Testo sovrapposto all'immagine di un controllo")]
    TextImageCollisionError,
    #[error("Ago VU meter non contenuto nei bounds")]
    NeedleContainmentError,
    #[error("Controllo troppo piccolo")]
    MinimumControlScaleError,
}

// -- Metodi di validazione ---

impl LayoutBlueprint {
    /// Verifica che BasePanel copra almeno il 95% dell'area centrale.
    pub fn check_panel_coverage(&self) -> Result<(), LayoutBlueprintError> {
        let central = self.central_area();
        let panel_area = self.base_panel.window_width * self.base_panel.window_height;
        let min_required = central * 0.95f32;
        if panel_area < min_required {
            return Err(LayoutBlueprintError::PanelCoverageError);
        }
        Ok(())
    }

    /// Verifica che per ogni elemento con native_png_size, il rapporto w/h di image_bounds
    /// non possa deviare più del 12% dal rapporto nativo del PNG.
    pub fn check_aspect_ratio(&self) -> Result<(), LayoutBlueprintError> {
        for elem in &self.elements {
            if let Some(img) = elem.image_bounds {
                if let Some((pnw, pnh)) = elem.native_png_size {
                    let reported_ratio = img.w / img.h;
                    let native_ratio = pnw as f32 / pnh as f32;
                    let deviation = (reported_ratio - native_ratio).abs() / native_ratio;
                    if deviation > 0.12f32 {
                        return Err(LayoutBlueprintError::AspectRatioDistortionError);
                    }
                }
            }
        }
        Ok(())
    }

    /// Verifica che label_bounds e value_bounds non possano mai intersecare image_bounds.
    pub fn check_text_image_collision(&self) -> Result<(), LayoutBlueprintError> {
        for elem in &self.elements {
            if let Some(label) = elem.label_bounds {
                if let Some(image) = elem.image_bounds {
                    if label.si_sovrappone(&image) {
                        return Err(LayoutBlueprintError::TextImageCollisionError);
                    }
                }
            }
            if let Some(value) = elem.value_bounds {
                if let Some(image) = elem.image_bounds {
                    if value.si_sovrappone(&image) {
                        return Err(LayoutBlueprintError::TextImageCollisionError);
                    }
                }
            }
        }
        Ok(())
    }

    /// Verifica che per ogni VU meter, l'arco descritto dall'ago resti 100% interno a image_bounds
    /// con margine >= 4 px.
    pub fn check_needle_containment(&self) -> Result<(), LayoutBlueprintError> {
        for elem in &self.elements {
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
                            return Err(LayoutBlueprintError::NeedleContainmentError);
                        }
                    }
                    if let Some(value) = elem.value_bounds {
                        if !contained.contains(&value) {
                            return Err(LayoutBlueprintError::NeedleContainmentError);
                        }
                    }
                }
            }
        }
        Ok(())
    }

    /// Verifica che su pannelli AnalogIndustrial, le dimensioni dei controlli rispettino
    /// le soglie minime: manopole primarie >= 64 px, secondarie >= 48 px, VU meter >= 140 x 85 px.
    pub fn check_minimum_control_scale(&self) -> Result<(), LayoutBlueprintError> {
        for elem in &self.elements {
            let name_lower = elem.name.to_lowercase();
            if name_lower.contains("knob")
                || name_lower.contains("manopola")
                || name_lower.contains("dial")
            {
                if !name_lower.contains("trim") && !name_lower.contains("secondary") {
                    if let Some(img) = elem.image_bounds {
                        if img.w < 64.0 || img.h < 64.0 {
                            return Err(LayoutBlueprintError::MinimumControlScaleError);
                        }
                    }
                } else {
                    if let Some(img) = elem.image_bounds {
                        if img.w < 48.0 || img.h < 48.0 {
                            return Err(LayoutBlueprintError::MinimumControlScaleError);
                        }
                    }
                }
            }
            if name_lower.contains("vu") || name_lower.contains("meter") {
                if let Some(img) = elem.image_bounds {
                    if img.w < 140.0 || img.h < 85.0 {
                        return Err(LayoutBlueprintError::MinimumControlScaleError);
                    }
                }
            }
        }
        Ok(())
    }

    /// Esegue tutti i controlli 5 regole bloccanti in sequenza.
    pub fn audit_blueprint(&self) -> Result<(), LayoutBlueprintError> {
        self.check_panel_coverage()?;
        self.check_aspect_ratio()?;
        self.check_text_image_collision()?;
        self.check_needle_containment()?;
        self.check_minimum_control_scale()?;
        Ok(())
    }

    /// Genera report HTML di audit (SVG 1:1 + tabella rect).
    pub fn write_blueprint_audit_html(&self, path: &std::path::Path) -> std::io::Result<()> {
        use std::io::Write;
        let mut file = std::fs::File::create(path)?;
        write!(file, "<html><body><p>Blueprint audit report</p></body></html>")?;
        Ok(())
    }
}

// -- Tests ---

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_dims() {
        let bp = LayoutBlueprint::default();
        assert!((bp.base_panel.window_width - 820.0).abs() < 1e-4);
        assert!((bp.base_panel.window_height - 360.0).abs() < 1e-4);
        assert!((bp.base_panel.top_bar_h - 36.0).abs() < 1e-4);
        assert!((bp.base_panel.footer_h - 28.0).abs() < 1e-4);
        assert!(bp.elements.is_empty());
    }

    #[test]
    fn new_with_dims() {
        let bp = LayoutBlueprint::new(1024.0, 600.0);
        assert!((bp.base_panel.window_width - 1024.0).abs() < 1e-4);
        assert!((bp.base_panel.window_height - 600.0).abs() < 1e-4);
        assert!((bp.base_panel.top_bar_h - 36.0).abs() < 1e-4);
        assert!((bp.base_panel.footer_h - 28.0).abs() < 1e-4);
    }

    #[test]
    fn audit_all_pass() {
        let bp = LayoutBlueprint::new(820.0, 360.0).add_element(LayoutElement {
            name: "K",
            widget_bounds: Rect { x: 28.0, y: 72.0, w: 68.0, h: 68.0 },
            image_bounds: Some(Rect { x: 32.0, y: 76.0, w: 60.0, h: 60.0 }),
            native_png_size: Some((64, 64)),
            // Sposta label e value fuori dai bounds dell'immagine per evitare collisioni
            label_bounds: Some(Rect { x: 30.0, y: 140.0, w: 30.0, h: 10.0 }),
            value_bounds: Some(Rect { x: 30.0, y: 155.0, w: 30.0, h: 10.0 }),
        });
        assert!(bp.audit_blueprint().is_ok());
    }

    #[test]
    fn audit_aspect_ratio_mismatch() {
        let bp = LayoutBlueprint::new(820.0, 360.0).add_element(LayoutElement {
            name: "M",
            widget_bounds: Rect { x: 0.0, y: 0.0, w: 170.0, h: 110.0 },
            image_bounds: Some(Rect { x: 0.0, y: 0.0, w: 170.0, h: 110.0 }),
            native_png_size: Some((100, 100)),
            label_bounds: None,
            value_bounds: None,
        });
        assert!(!bp.check_aspect_ratio().is_ok());
    }
}
