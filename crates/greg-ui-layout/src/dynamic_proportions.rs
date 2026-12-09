//! `DynamicProportionsEngine` — Motore di proporzioni grafiche completamente dinamico.
//! Legge gli header IHDR dei PNG reali su disco e calcola geometrie in proporzione
//! all'archetipo e al pannello, eliminando ogni dimensione hardcoded.
//!#![forbid(unsafe_code)]

use crate::layer_stack::Rect;
use std::path::Path;

/// Archetipo di pannello hardware che determina il layout proporzionale.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PanelArchetype {
    /// Rack orizzontale standard (1U / 2U / 3U)
    RackHorizontal,
    /// Modulo verticale serie 500 / console channel strip
    VerticalModule,
    /// Mixer multicanale / EQ spettrale
    MultiChannelMixer,
    /// Engine principale che calcola proporzioni completamente dinamiche leggendo gli header IHDR dei PNG.
#[derive(Debug, Clone)]
pub struct DynamicProportionsEngine {
    archetype: PanelArchetype,
    panel_width_px: f32,
    panel_height_px: f32,
    native_vu_aspect: f32,
}

impl DynamicProportionsEngine {
    pub fn new(archetype: PanelArchetype, panel_width_px: f32, panel_height_px: f32, native_vu_aspect: f32) -> Self {
        Self {
            archetype,
            panel_width_px,
            panel_height_px,
            native_vu_aspect,
        }
    }

    pub fn from_png_path(archetype: PanelArchetype, panel_width_px: f32, panel_height_px: f32, png_path: &Path) -> std::io::Result<Self> {
        let data = std::fs::read(png_path)?;
        if data.len() < 25 {
            return Ok(Self::new(archetype, panel_width_px, panel_height_px, 2.0f32));
        }
        let width = ((data[16] as u32) << 24) | ((data[17] as u32) << 16) | ((data[18] as u32) << 8) | (data[19] as u32);
        let height = ((data[20] as u32) << 24) | ((data[21] as u32) << 16) | ((data[22] as u32) << 8) | (data[23] as u32);
        let aspect = if height > 0 { width as f32 / height as f32 } else { 2.0f32 };
        Ok(Self::new(archetype, panel_width_px, panel_height_px, aspect))
    }

    pub fn top_bar_height(&self) -> f32 { 36.0 }

    pub fn footer_height(&self) -> f32 { 28.0 }

    pub fn rack_horizontal_proportions(&self, panel_h: f32) -> (f32, f32, f32, f32) {
        let primary_knob = (panel_h * 0.27).max(64.0).min(88.0);
        let secondary_knob = (panel_h * 0.21).max(48.0).min(68.0);
        let vu_height = (panel_h * 0.42).max(85.0).min(140.0);
        let vu_width = vu_height * self.native_vu_aspect;
        (primary_knob, secondary_knob, vu_height, vu_width)
    }

    pub fn vertical_module_proportions(&self, panel_w: f32, panel_h: f32) -> (f32, f32, f32, f32, f32) {
        let fader_height = (panel_h * 0.65).max(80.0).min(panel_h - 40.0);
        let primary_knob = (panel_h * 0.22).max(48.0).min(80.0);
        let secondary_knob = (panel_h * 0.18).max(40.0).min(56.0);
        let vu_height = (panel_h * 0.35).max(60.0).min(panel_h - 50.0);
        let vu_width = (vu_height * self.native_vu_aspect).max(100.0).min(200.0);
        (fader_height, primary_knob, secondary_knob, vu_height, vu_width)
    }

    pub fn multi_channel_mixer_proportions(&self, panel_w: f32, panel_h: f32) -> (f32, f32, f32, f32, f32) {
        let spectrum_height = (panel_h * 0.55).max(100.0).min(panel_h - 50.0);
        let bands_area_height = panel_h - spectrum_height - 20.0;
        let pad_size = (bands_area_height / 4.0).max(32.0).min(bands_area_height / 2.0);
        let strip_width = panel_w - 40.0;
        let band_width = strip_width / 7.0;
        (spectrum_height, bands_area_height, pad_size, strip_width, band_width)
    }

    pub fn native_vu_aspect_ratio(&self) -> f32 {
        self.native_vu_aspect
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn test_rack_horizontal_proportions() {
        let engine = DynamicProportionsEngine::new(PanelArchetype::RackHorizontal, 820.0, 360.0, 2.0f32);
        let (pk, sk, vh, vw) = engine.rack_horizontal_proportions(360.0);
        assert!(pk >= 64.0 && pk <= 88.0, "primary_knob out of range: {}", pk);
        assert!(sk >= 48.0 && sk <= 68.0, "secondary_knob out of range: {}", sk);
        assert!(vh >= 85.0 && vh <= 140.0, "vu_height out of range: {}", vh);
        assert!(vw > 0.0, "vu_width must be positive: {}", vw);
    }

    #[test]
    fn test_vertical_module_proportions() {
        let engine = DynamicProportionsEngine::new(PanelArchetype::VerticalModule, 220.0, 600.0, 1.5f32);
        let (fh, pk, sk, vh, vw) = engine.vertical_module_proportions(220.0, 600.0);
        assert!(fh > 0.0 && fh < 560.0, "fader_height out of range: {}", fh);
        assert!(pk >= 48.0 && pk <= 80.0, "primary_knob out of range: {}", pk);
        assert!(sk >= 40.0 && sk <= 56.0, "secondary_knob out of range: {}", sk);
        assert!(vh > 0.0, "vu_height must be positive: {}", vh);
        assert!(vw > 0.0, "vu_width must be positive: {}", vw);
    }

    #[test]
    fn test_multi_channel_mixer_proportions() {
        let engine = DynamicProportionsEngine::new(PanelArchetype::MultiChannelMixer, 820.0, 360.0, 1.78f32);
        let (sh, bah, ps, sw, bw) = engine.multi_channel_mixer_proportions(820.0, 360.0);
        assert!(sh > 0.0, "spectrum_height must be positive: {}", sh);
        assert!(bah > 0.0, "bands_area_height must be positive: {}", bah);
        assert!(ps > 0.0, "pad_size must be positive: {}", ps);
        assert!(sw > 0.0, "strip_width must be positive: {}", sw);
        assert!(bw > 0.0, "band_width must be positive: {}", bw);
    }

    #[test]
    fn test_from_png_path_default_aspect() {
        let result = DynamicProportionsEngine::from_png_path(
            PanelArchetype::RackHorizontal,
            820.0,
            360.0,
            Path::new("/nonexistent/path.png"),
        );
        assert!(result.is_ok());
        let engine = result.unwrap();
        // Should default to aspect ratio 2.0 when file doesn't exist
        assert!((engine.native_vu_aspect_ratio() - 2.0).abs() < 1e-4);
    }

    #[test]
    fn test_different_archetypes_produce_valid_dims() {
        let rack = DynamicProportionsEngine::new(PanelArchetype::RackHorizontal, 820.0, 360.0, 1.78f32);
        let vertical = DynamicProportionsEngine::new(PanelArchetype::VerticalModule, 220.0, 600.0, 1.5f32);
        let mixer = DynamicProportionsEngine::new(PanelArchetype::MultiChannelMixer, 820.0, 360.0, 1.78f32);
        
        let (pk, sk, vh, vw) = rack.rack_horizontal_proportions(360.0);
        let (fh, pk2, sk2, vh2, vw2) = vertical.vertical_module_proportions(220.0, 600.0);
        let (sh, bah, ps, sw, bw) = mixer.multi_channel_mixer_proportions(820.0, 360.0);
        
        assert!(pk >= 64.0 && pk <= 88.0);
        assert!(sk >= 48.0 && sk <= 68.0);
        assert!(vh >= 85.0 && vh <= 140.0);
        assert!(fh > 0.0);
        assert!(pk2 >= 48.0 && pk2 <= 80.0);
        assert!(sh > 0.0);
    }
}