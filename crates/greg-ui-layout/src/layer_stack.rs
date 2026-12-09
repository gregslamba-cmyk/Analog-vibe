//! Gestione livelli e Z-Order per la composizione visiva dei pannelli PNG.
//!
//! Definisce lo stack ordinato degli strati di rendering:
//! `BasePanel (0) -> SilkscreenScales (1) -> HardwareBezels (2) ->
//! DynamicNeedlesGraphs (3) -> InteractiveControls (4) ->
//! TypographyReadouts (5) -> AdvModalOverlay (6)`.
//!
//! `LayerStack::validate_z_order` valida automaticamente che:
//! 1. gli strati siano registrati con `ZOrder` strettamente crescente e senza duplicati;
//! 2. nessuno strato superiore venga coperto da uno sfondo opaco inferiore
//!    (lo sfondo di base `BasePanel` e' escluso: puo' essere pieno e coprire
//!    l'intero pannello, e' il suo ruolo).

#![forbid(unsafe_code)]

/// Ordine di rendering degli strati, dal basso (sfondo) verso l'alto (overlay modale).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum ZOrder {
    #[default]
    BasePanel = 0,
    SilkscreenScales = 1,
    HardwareBezels = 2,
    DynamicNeedlesGraphs = 3,
    InteractiveControls = 4,
    TypographyReadouts = 5,
    AdvModalOverlay = 6,
}

/// Errore restituito dalla validazione dello stack di livelli.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LayerError {
    /// Due layer dichiarati con lo stesso `ZOrder`.
    DuplicateZOrder { order: ZOrder },
    /// Gli strati non sono registrati in ordine strettamente crescente.
    LayerOutOfOrder { prev: ZOrder, next: ZOrder },
    /// Uno strato superiore giace interamente dentro i bounds di uno strato
    /// inferiore opaco: verrebbe coperto (non vale per lo sfondo `BasePanel`).
    UpperLayerCoveredByOpaqueLower { upper: &'static str, lower: &'static str },
    /// Stack vuoto: nessuno strato registrato.
    EmptyStack,
}

/// Rettangolo axis-aligned espresso in pixel dello spazio pannello.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    pub fn is_empty(&self) -> bool {
        !self.w.is_finite() || !self.h.is_finite() || self.w <= 0.0 || self.h <= 0.0
    }

    pub fn area(&self) -> f32 {
        if self.is_empty() {
            0.0
        } else {
            self.w * self.h
        }
    }

    /// Restituisce `true` se `other` e' interamente contenuto in `self`
    /// (bordi inclusi).
    pub fn contains(&self, other: &Rect) -> bool {
        if self.is_empty() || other.is_empty() {
            return false;
        }
        other.x >= self.x
            && other.y >= self.y
            && other.x + other.w <= self.x + self.w
            && other.y + other.h <= self.y + self.h
    }

    /// Restituisce `true` se questo rettangolo si sovrappone a `other`
    pub fn si_sovrappone(&self, other: &Rect) -> bool {
        !self.is_empty() && !other.is_empty()
            && other.x < self.x + self.w
            && other.x + other.w > self.x
            && other.y < self.y + self.h
            && other.y + other.h > self.y
    }
}

/// Uno strato dello stack: ordine di rendering, nome, opacita' e bounds.
#[derive(Debug, Clone, PartialEq)]
pub struct RenderLayer {
    pub order: ZOrder,
    pub name: &'static str,
    pub opaque: bool,
    pub bounds: Rect,
}

impl RenderLayer {
    pub const fn new(order: ZOrder, name: &'static str, opaque: bool, bounds: Rect) -> Self {
        Self {
            order,
            name,
            opaque,
            bounds,
        }
    }
}

/// Stack ordinato di layer di rendering.
/// I layer vengono inseriti in ordine `ZOrder` crescente.
#[derive(Debug, Clone, Default)]
pub struct LayerStack {
    pub(crate) layers: Vec<RenderLayer>,
}

impl LayerStack {
    pub fn new() -> Self {
        Self { layers: Vec::new() }
    }

    pub fn len(&self) -> usize {
        self.layers.len()
    }

    pub fn is_empty(&self) -> bool {
        self.layers.is_empty()
    }

    pub fn layers(&self) -> &[RenderLayer] {
        &self.layers
    }

    /// Aggiunge uno strato mantenendo l'ordinamento per `ZOrder`.
    /// Rifiuta i `ZOrder` duplicati.
    pub fn add_layer(&mut self, layer: RenderLayer) -> Result<(), LayerError> {
        if self.layers.iter().any(|l| l.order == layer.order) {
            return Err(LayerError::DuplicateZOrder { order: layer.order });
        }
        self.layers.push(layer);
        self.layers.sort_by_key(|a| a.order);
        Ok(())
    }

    /// Valida lo stack: ordina strettamente crescente e impedisce che uno
    /// strato superiore sia interamente coperto da uno sfondo opaco inferiore
    /// (eccetto `BasePanel`, che e' lo sfondo di base del pannello).
    pub fn validate_z_order(&self) -> Result<(), LayerError> {
        if self.layers.is_empty() {
            return Err(LayerError::EmptyStack);
        }
        let mut prev: Option<ZOrder> = None;
        for layer in &self.layers {
            if let Some(p) = prev && !(p < layer.order) {
                return Err(LayerError::LayerOutOfOrder { prev: p, next: layer.order });
            }
            prev = Some(layer.order);
        }
        for lower in &self.layers {
            if !lower.opaque || lower.order == ZOrder::BasePanel {
                continue;
            }
            for upper in &self.layers {
                if !(lower.order < upper.order) {
                    continue;
                }
                if lower.bounds.contains(&upper.bounds) {
                    return Err(LayerError::UpperLayerCoveredByOpaqueLower {
                        upper: upper.name,
                        lower: lower.name,
                    });
                }
            }
        }
        Ok(())
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    fn full_window(width: f32, height: f32) -> Rect {
        Rect::new(0.0, 0.0, width, height)
    }

    #[test]
    fn layer_stack_add_and_validate_ok() {
        let mut stack = LayerStack::new();
        let width = 820.0;
        let height = 360.0;
        assert!(stack
            .add_layer(RenderLayer::new(ZOrder::BasePanel, "BasePanel", true, full_window(width, height)))
            .is_ok());
        assert!(stack
            .add_layer(RenderLayer::new(
                ZOrder::SilkscreenScales,
                "SilkscreenScales",
                false,
                Rect::new(36.0, 36.0, width - 72.0, height - 72.0)
            ))
            .is_ok());
        assert!(stack
            .add_layer(RenderLayer::new(
                ZOrder::InteractiveControls,
                "InteractiveControls",
                false,
                Rect::new(72.0, 72.0, 400.0, 200.0)
            ))
            .is_ok());
        assert!(stack
            .add_layer(RenderLayer::new(
                ZOrder::AdvModalOverlay,
                "AdvModalOverlay",
                false,
                full_window(width, height)
            ))
            .is_ok());
        assert_eq!(stack.len(), 4);
        assert_eq!(stack.validate_z_order(), Ok(()));
    }

    #[test]
    fn layer_stack_duplicate_order_rejected() {
        let mut stack = LayerStack::new();
        let rect = full_window(820.0, 360.0);
        assert!(stack
            .add_layer(RenderLayer::new(ZOrder::BasePanel, "BasePanel", true, rect))
            .is_ok());
        let result = stack.add_layer(RenderLayer::new(
            ZOrder::BasePanel,
            "BasePanelBis",
            true,
            rect,
        ));
        assert!(matches!(result, Err(LayerError::DuplicateZOrder { .. })));
        assert_eq!(stack.len(), 1);
    }

    #[test]
    fn layer_stack_opaque_lower_covering_upper_rejected() {
        let mut stack = LayerStack::new();
        let window = full_window(820.0, 360.0);
        let small = Rect::new(100.0, 100.0, 200.0, 100.0);
        assert!(stack
            .add_layer(RenderLayer::new(ZOrder::BasePanel, "BasePanel", true, window))
            .is_ok());
        // BasePanel opaco pieno e' lo sfondo: non invalida lo stack.
        assert_eq!(stack.validate_z_order(), Ok(()));
        // Uno strato intermedio opaco che copre interamente uno superiore e' invalido.
        assert!(stack
            .add_layer(RenderLayer::new(ZOrder::HardwareBezels, "Toolbar", true, window))
            .is_ok());
        assert!(stack
            .add_layer(RenderLayer::new(
                ZOrder::InteractiveControls,
                "Meter",
                false,
                small,
            ))
            .is_ok());
        let result = stack.validate_z_order();
        assert!(matches!(
            result,
            Err(LayerError::UpperLayerCoveredByOpaqueLower { .. })
        ));
    }

    #[test]
    fn layer_stack_empty_rejected() {
        let stack = LayerStack::new();
        assert!(matches!(stack.validate_z_order(), Err(LayerError::EmptyStack)));
    }

    #[test]
    fn rect_contains_and_area() {
        let outer = Rect::new(0.0, 0.0, 100.0, 100.0);
        let inner = Rect::new(10.0, 10.0, 50.0, 50.0);
        let outside = Rect::new(90.0, 90.0, 50.0, 50.0);
        assert!(outer.contains(&inner));
        assert!(!outer.contains(&outside));
        assert!((outer.area() - 10000.0).abs() < 1e-4);
        assert!(Rect::new(0.0, 0.0, 0.0, 100.0).is_empty());
    }
}
