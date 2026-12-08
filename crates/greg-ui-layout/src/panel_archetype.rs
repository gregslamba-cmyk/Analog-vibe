//! Enciclopedia archetipi di pannello (zero marchi commerciali).

#![forbid(unsafe_code)]

use crate::{
    design_grammar::{AnalogIndustrial, DesignGrammar, MinimalStudio, WaWabiSabi},
    layer_stack::{LayerError, LayerStack, Rect, RenderLayer, ZOrder},
};

/// Archetipi di pannello supportati dalla libreria di composizione.
/// Nessun nome fa riferimento a marchi commerciali o modelli depositati.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelArchetype {
    /// Limitatore FET veloce 2U: 2 manopole grandi + 2 medie + bancate pulsanti + VU crema.
    FetFastLimiter2U,
    /// Livellatore opto-tubo 2U: 2 manopole grandi simmetriche + VU + bagliore valvolare.
    OptoTubeLeveler2U,
    /// Vari-Mu dual 3U: simmetria Dual-Mono/Linked + doppio VU rotondo.
    VariMuDual3U,
    /// Compressore bus VCA 1U: 5 manopole in linea + tasti quadrati illuminati + VU.
    VcaBusComp1U,
    /// EQ passivo programmabile 2U: Low/High Boost-Atten simmetrici.
    PassiveProgramEq2U,
    /// Strip console serie 500: manopole concentriche + levetta 3-way + VU stretto.
    ConsoleStrip500,
    /// Nastro bobina a bobina 3U: 2 bobine superiori + ponte velocità + doppio VU inferiore.
    ReelToReelTape3U,
    /// Strip canale console: binario fader verticale + tasti MUTE/SOLO/CUE.
    ConsoleChannelStrip,
    /// EQ spectro chirurgico: tela centrale + nodi + ispettore contestuale.
    SurgicalSpectrumEq,
    /// Rack multibanda.
    MultibandRack,
    /// Radar spaziale 3D: vista polare Top + Elevation.
    Spatial3DRadar,
    /// Sampler pad 4x4: griglia 16 pad + display waveform/slice + 4 encoder.
    PadSampler4x4,
    /// Flusso sintetizzatore modulare: Osc -> Filter -> ADSR -> Mod Matrix.
    ModularSynthFlow,
    /// Barra trasporto DAW: Play/Stop/Rec/Loop/BPM/LUFS.
    DawTransportBar,
    /// Timeline arrangiamento DAW.
    DawArrangeTimeline,
    /// Console mixer DAW.
    DawMixerConsole,
    /// Piano roll DAW.
    DawPianoRoll,
}

impl PanelArchetype {
    pub const fn name(self) -> &'static str {
        match self {
            PanelArchetype::FetFastLimiter2U => "FET Fast Limiter 2U",
            PanelArchetype::OptoTubeLeveler2U => "Opto-Tube Leveler 2U",
            PanelArchetype::VariMuDual3U => "Vari-Mu Dual 3U",
            PanelArchetype::VcaBusComp1U => "VCA Bus Comp 1U",
            PanelArchetype::PassiveProgramEq2U => "Passive Program Eq 2U",
            PanelArchetype::ConsoleStrip500 => "Console Strip 500",
            PanelArchetype::ReelToReelTape3U => "Reel To Reel Tape 3U",
            PanelArchetype::ConsoleChannelStrip => "Console Channel Strip",
            PanelArchetype::SurgicalSpectrumEq => "Surgical Spectrum Eq",
            PanelArchetype::MultibandRack => "Multiband Rack",
            PanelArchetype::Spatial3DRadar => "Spatial 3D Radar",
            PanelArchetype::PadSampler4x4 => "Pad Sampler 4x4",
            PanelArchetype::ModularSynthFlow => "Modular Synth Flow",
            PanelArchetype::DawTransportBar => "DAW Transport Bar",
            PanelArchetype::DawArrangeTimeline => "DAW Arrange Timeline",
            PanelArchetype::DawMixerConsole => "DAW Mixer Console",
            PanelArchetype::DawPianoRoll => "DAW Piano Roll",
        }
    }

    pub const fn default_width_px(self) -> f32 {
        match self {
            PanelArchetype::FetFastLimiter2U => 820.0,
            PanelArchetype::OptoTubeLeveler2U => 820.0,
            PanelArchetype::VariMuDual3U => 1040.0,
            PanelArchetype::VcaBusComp1U => 440.0,
            PanelArchetype::PassiveProgramEq2U => 820.0,
            PanelArchetype::ConsoleStrip500 => 420.0,
            PanelArchetype::ReelToReelTape3U => 1040.0,
            PanelArchetype::ConsoleChannelStrip => 500.0,
            PanelArchetype::SurgicalSpectrumEq => 600.0,
            PanelArchetype::MultibandRack => 900.0,
            PanelArchetype::Spatial3DRadar => 700.0,
            PanelArchetype::PadSampler4x4 => 640.0,
            PanelArchetype::ModularSynthFlow => 960.0,
            PanelArchetype::DawTransportBar => 1200.0,
            PanelArchetype::DawArrangeTimeline => 1600.0,
            PanelArchetype::DawMixerConsole => 1400.0,
            PanelArchetype::DawPianoRoll => 1100.0,
        }
    }

    pub const fn default_height_px(self) -> f32 {
        match self {
            PanelArchetype::VariMuDual3U => 340.0,
            PanelArchetype::ReelToReelTape3U => 340.0,
            PanelArchetype::DawTransportBar => 120.0,
            _ => 360.0,
        }
    }

    /// Grammatica di design suggerita per questo archetipo.
    pub fn grammar(self) -> DesignGrammar {
        match self {
            PanelArchetype::FetFastLimiter2U
            | PanelArchetype::OptoTubeLeveler2U
            | PanelArchetype::VariMuDual3U
            | PanelArchetype::VcaBusComp1U
            | PanelArchetype::PassiveProgramEq2U
            | PanelArchetype::ConsoleStrip500
            | PanelArchetype::ReelToReelTape3U
            | PanelArchetype::ConsoleChannelStrip => DesignGrammar::AnalogIndustrial(
                AnalogIndustrial::default(),
            ),
            PanelArchetype::SurgicalSpectrumEq => DesignGrammar::WaWabiSabi(WaWabiSabi::default()),
            PanelArchetype::MultibandRack
            | PanelArchetype::Spatial3DRadar
            | PanelArchetype::PadSampler4x4
            | PanelArchetype::ModularSynthFlow
            | PanelArchetype::DawTransportBar
            | PanelArchetype::DawArrangeTimeline
            | PanelArchetype::DawMixerConsole
            | PanelArchetype::DawPianoRoll => DesignGrammar::MinimalStudio(
                MinimalStudio::default(),
            ),
        }
    }

    /// Stack di livelli tipico per l'archetipo (bounds coerenti con la
    /// dimensione default della finestra).
    pub fn typical_layer_stack(self) -> Result<LayerStack, LayerError> {
        let width = self.default_width_px();
        let height = self.default_height_px();
        let mut stack = LayerStack::new();
        stack.add_layer(RenderLayer::new(
            ZOrder::BasePanel,
            "BasePanel",
            true,
            Rect::new(0.0, 0.0, width, height),
        ))?;
        stack.add_layer(RenderLayer::new(
            ZOrder::SilkscreenScales,
            "SilkscreenScales",
            false,
            Rect::new(36.0, 36.0, width - 72.0, height - 72.0),
        ))?;
        stack.add_layer(RenderLayer::new(
            ZOrder::HardwareBezels,
            "HardwareBezels",
            false,
            Rect::new(0.0, 0.0, width, 36.0),
        ))?;
        stack.add_layer(RenderLayer::new(
            ZOrder::DynamicNeedlesGraphs,
            "DynamicNeedlesGraphs",
            false,
            Rect::new(0.0, 0.0, 200.0, 200.0),
        ))?;
        stack.add_layer(RenderLayer::new(
            ZOrder::InteractiveControls,
            "InteractiveControls",
            false,
            Rect::new(72.0, 72.0, 400.0, 200.0),
        ))?;
        stack.add_layer(RenderLayer::new(
            ZOrder::TypographyReadouts,
            "TypographyReadouts",
            false,
            Rect::new(0.0, 0.0, width, 24.0),
        ))?;
        stack.add_layer(RenderLayer::new(
            ZOrder::AdvModalOverlay,
            "AdvModalOverlay",
            false,
            Rect::new(0.0, 0.0, width, height),
        ))?;
        Ok(stack)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn archetype_names_and_dimensions() {
        assert_eq!(PanelArchetype::FetFastLimiter2U.name(), "FET Fast Limiter 2U");
        assert_eq!(PanelArchetype::DawPianoRoll.name(), "DAW Piano Roll");
        assert!((PanelArchetype::FetFastLimiter2U.default_width_px() - 820.0).abs() < f32::EPSILON);
        assert!((PanelArchetype::VariMuDual3U.default_width_px() - 1040.0).abs() < f32::EPSILON);
        assert!((PanelArchetype::VariMuDual3U.default_height_px() - 340.0).abs() < f32::EPSILON);
        assert!((PanelArchetype::DawTransportBar.default_height_px() - 120.0).abs() < f32::EPSILON);
    }

    #[test]
    fn archetype_grammar_mapping() {
        assert!(matches!(
            PanelArchetype::FetFastLimiter2U.grammar(),
            DesignGrammar::AnalogIndustrial(_)
        ));
        assert!(matches!(
            PanelArchetype::ReelToReelTape3U.grammar(),
            DesignGrammar::AnalogIndustrial(_)
        ));
        assert!(matches!(
            PanelArchetype::SurgicalSpectrumEq.grammar(),
            DesignGrammar::WaWabiSabi(_)
        ));
        assert!(matches!(
            PanelArchetype::DawArrangeTimeline.grammar(),
            DesignGrammar::MinimalStudio(_)
        ));
        assert!(matches!(
            PanelArchetype::ModularSynthFlow.grammar(),
            DesignGrammar::MinimalStudio(_)
        ));
    }

    #[test]
    fn archetype_typical_layer_stack_validates() {
        let stack = match PanelArchetype::FetFastLimiter2U.typical_layer_stack() {
            Ok(stack) => stack,
            Err(err) => panic!("typical_layer_stack fallito: {:?}", err),
        };
        assert_eq!(stack.len(), 7);
        assert_eq!(stack.validate_z_order(), Ok(()));
        // Nessun layer opaco (eccetto BasePanel) copre uno superiore.
        for layer in stack.layers() {
            if layer.opaque && layer.order != ZOrder::BasePanel {
                panic!("layer opaco inaspettato: {}", layer.name);
            }
        }
        let stack_tape = PanelArchetype::ReelToReelTape3U.typical_layer_stack().unwrap();
        assert_eq!(stack_tape.validate_z_order(), Ok(()));
    }
}

