//! Calcolo della dimensione della finestra e auto-fit per evitare tagli laterali.

#![forbid(unsafe_code)]

use crate::PanelArchetype;

/// Specifiche della finestra dell'editor in pixel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WindowSpec {
    pub width_px: f32,
    pub height_px: f32,
    pub margin_left_px: f32,
    pub margin_right_px: f32,
}

impl WindowSpec {
    pub const fn new(width_px: f32, height_px: f32, margin_left_px: f32, margin_right_px: f32) -> Self {
        Self {
            width_px,
            height_px,
            margin_left_px,
            margin_right_px,
        }
    }

    /// Larghezza disponibile per i controlli dopo i margini laterali.
    pub fn content_width(&self) -> f32 {
        self.width_px - self.margin_left_px - self.margin_right_px
    }

    /// Restituisce `true` se i controlli entrano nello spazio disponibile
    /// senza tagli laterali.
    pub fn fits_content(&self, controls_width_px: f32) -> bool {
        controls_width_px.is_finite() && controls_width_px <= self.content_width()
    }
}

/// Larghezza ottimale calcolata per evitare tagli laterali:
/// larghezza controlli + margini sinistro e destro, arrotondata per eccesso
/// alla griglia 8 px e mai inferiore alla larghezza default dell'archetipo.
pub fn auto_fit_width(archetype: PanelArchetype, controls_width_px: f32, margin_lr_px: f32) -> f32 {
    if !controls_width_px.is_finite() || controls_width_px < 0.0 || !margin_lr_px.is_finite() {
        return archetype.default_width_px();
    }
    let needed = controls_width_px + 2.0 * margin_lr_px;
    let rounded = (needed / 8.0).ceil() * 8.0;
    rounded.max(archetype.default_width_px())
}

/// Altezza consigliata per l'archetipo (dimensione default del catalogo).
pub const fn auto_fit_height(archetype: PanelArchetype) -> f32 {
    archetype.default_height_px()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_fit_width_fet_1176_uses_archetype_default() {
        // 4 manopole (68+68+54+54) + colonna 150 + VU 170 + 5 interasse da 18 px.
        let controls = 68.0 + 68.0 + 54.0 + 54.0 + 150.0 + 170.0 + 18.0 * 5.0;
        let width = auto_fit_width(PanelArchetype::FetFastLimiter2U, controls, 36.0);
        // 654 + 72 = 726 -> arrotondato 728, ma default archetipo e' 820 px.
        assert!((width - 820.0).abs() < f32::EPSILON);
    }

    #[test]
    fn auto_fit_width_small_content_uses_grid() {
        let width = auto_fit_width(PanelArchetype::VcaBusComp1U, 100.0, 20.0);
        // 100 + 40 = 140 -> arrotondato 140, default VcaBusComp1U e' 440 px.
        assert!((width - 440.0).abs() < f32::EPSILON);
    }

    #[test]
    fn auto_fit_width_huge_content_uses_rounded_value() {
        let width = auto_fit_width(PanelArchetype::VcaBusComp1U, 2000.0, 36.0);
        // 2000 + 72 = 2072 -> gia' multiplo di 8.
        assert!((width - 2072.0).abs() < f32::EPSILON);
    }

    #[test]
    fn auto_fit_width_invalid_input_falls_back_to_default() {
        let width = auto_fit_width(PanelArchetype::FetFastLimiter2U, f32::NAN, 36.0);
        assert!((width - 820.0).abs() < f32::EPSILON);
        let width = auto_fit_width(PanelArchetype::FetFastLimiter2U, -10.0, 36.0);
        assert!((width - 820.0).abs() < f32::EPSILON);
    }

    #[test]
    fn window_spec_content_and_fit() {
        let window = WindowSpec::new(820.0, 360.0, 36.0, 36.0);
        assert!((window.content_width() - 748.0).abs() < f32::EPSILON);
        assert!(window.fits_content(748.0));
        assert!(window.fits_content(0.0));
        assert!(!window.fits_content(748.0001));
        assert!(!window.fits_content(f32::NAN));
    }

    #[test]
    fn auto_fit_height_values() {
        assert!((auto_fit_height(PanelArchetype::VariMuDual3U) - 340.0).abs() < f32::EPSILON);
        assert!((auto_fit_height(PanelArchetype::DawTransportBar) - 120.0).abs() < f32::EPSILON);
        assert!((auto_fit_height(PanelArchetype::FetFastLimiter2U) - 360.0).abs() < f32::EPSILON);
    }
}

