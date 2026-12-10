//! `hardware_manifest.rs` - Mappa della calibrazione hardware per tutti i plugin della suite.
//!#
//![forbid(unsafe_code)]
//!
//!Definisce `PluginHardwareManifest` e `ControlCalibration` per mappare tutti i controlli
//!fisici di ogni plugin agli archetipi hardware, abilitando l'audit cieco
//!`GuiApproverTeam::review_blind` rispetto a `start_angle`, `sweep_direction` e asset PNG reali.

#![forbid(unsafe_code)]

use crate::blueprint::LayoutBlueprint;
use crate::gate::gate_contract::GuiSubmissionPacket;
use crate::dynamic_proportions::PanelArchetype;
use std::path::Path;

/// Calibrazione di un singolo controllo fisico.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ControlCalibration {
    SevenThirtyClockwise270,
    TwelveOClockClockwise270,
    SevenThirtyCcw90,
    TwelveOClockCcw90,
}

/// Tipo di controllo fisico hardware.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlKind {
    Potentiometer,
    Switch,
    Fader,
    Button,
    Selector,
    Knob,
}

/// Mappa hardware manifest per un plugin.
#[derive(Debug, Clone)]
pub struct PluginHardwareManifest {
    pub archetype: PanelArchetype,
    pub control_calibration: ControlCalibration,
    pub plugin_name: &'static str,
    pub panel_png_path: &'static str,
    pub neutral_normalized: f32,
    pub sweep_direction_clockwise: bool,
    pub start_angle_degrees: f32,
}

impl PluginHardwareManifest {
    pub fn new(
        archetype: PanelArchetype,
        control_calibration: ControlCalibration,
        plugin_name: &'static str,
        panel_png_path: &'static str,
        neutral_normalized: f32,
        sweep_direction_clockwise: bool,
        start_angle_degrees: f32,
    ) -> Self {
        Self {
            archetype,
            control_calibration,
            plugin_name,
            panel_png_path,
            neutral_normalized,
            sweep_direction_clockwise,
            start_angle_degrees,
        }
    }

    pub fn is_seven_thirty(&self) -> bool {
        matches!(
            self.control_calibration,
            ControlCalibration::SevenThirtyClockwise270 | ControlCalibration::SevenThirtyCcw90
        )
    }

    pub fn is_twelve_o_clock(&self) -> bool {
        matches!(
            self.control_calibration,
            ControlCalibration::TwelveOClockClockwise270 | ControlCalibration::TwelveOClockCcw90
        )
    }
}

/// Lista parziale di plugin nella suite (prime 10 voci).
pub const HALF_PLUGIN_HARDWARE_MANIFEST: &[PluginHardwareManifest] = &[
    // 1. 1176LN
    PluginHardwareManifest::new(
        PanelArchetype::RackHorizontal,
        ControlCalibration::SevenThirtyClockwise270,
        "1176LN",
        "plugins/greg_1176_ln/panel.png",
        0.5,
        true,
        315.0,
    ),
    // 2. LA-2A
    PluginHardwareManifest::new(
        PanelArchetype::RackHorizontal,
        ControlCalibration::TwelveOClockClockwise270,
        "LA-2A",
        "plugins/greg_la_2a/panel.png",
        0.5,
        true,
        0.0,
    ),
    // 3. Fairchild 670
    PluginHardwareManifest::new(
        PanelArchetype::RackHorizontal,
        ControlCalibration::SevenThirtyClockwise270,
        "Fairchild 670",
        "plugins/greg_fairchild_670/panel.png",
        0.5,
        true,
        315.0,
    ),
    // 4. SSL G-Bus
    PluginHardwareManifest::new(
        PanelArchetype::RackHorizontal,
        ControlCalibration::TwelveOClockClockwise270,
        "SSL G-Bus",
        "plugins/greg_ssl_gbus/panel.png",
        0.5,
        true,
        0.0,
    ),
    // 5. CL 1B
    PluginHardwareManifest::new(
        PanelArchetype::RackHorizontal,
        ControlCalibration::SevenThirtyClockwise270,
        "CL 1B",
        "plugins/greg_cl_1b/panel.png",
        0.5,
        true,
        315.0,
    ),
    // 6. Neve 33609
    PluginHardwareManifest::new(
        PanelArchetype::RackHorizontal,
        ControlCalibration::SevenThirtyClockwise270,
        "Neve 33609",
        "plugins/greg_neve_33609/panel.png",
        0.5,
        true,
        315.0,
    ),
    // 7. Neve 1073
    PluginHardwareManifest::new(
        PanelArchetype::RackHorizontal,
        ControlCalibration::SevenThirtyClockwise270,
        "Neve 1073",
        "plugins/greg_neve_1073/panel.png",
        0.5,
        true,
        315.0,
    ),
    // 8. Neve 1081
    PluginHardwareManifest::new(
        PanelArchetype::RackHorizontal,
        ControlCalibration::SevenThirtyClockwise270,
        "Neve 1081",
        "plugins/greg_neve_1081/panel.png",
        0.5,
        true,
        315.0,
    ),
    // 9. Pultec
    PluginHardwareManifest::new(
        PanelArchetype::RackHorizontal,
        ControlCalibration::TwelveOClockClockwise270,
        "Pultec",
        "plugins/greg_pultec/panel.png",
        0.5,
        true,
        0.0,
    ),
    // 11. Manley
    PluginHardwareManifest::new(
        PanelArchetype::RackHorizontal,
        ControlCalibration::TwelveOClockClockwise270,
        "Manley",
        "plugins/greg_manley/panel.png",
        0.5,
        true,
        0.0,
    ),
    // 12. UA 610
    PluginHardwareManifest::new(
        PanelArchetype::RackHorizontal,
        ControlCalibration::SevenThirtyClockwise270,
        "UA 610",
        "plugins/greg_ua_610/panel.png",
        0.5,
        true,
        315.0,
    ),
    // 13. Studer/Ampex Tape
    PluginHardwareManifest::new(
        PanelArchetype::RackHorizontal,
        ControlCalibration::SevenThirtyClockwise270,
        "Studer Ampex Tape",
        "plugins/greg_studer_ampex_tape/panel.png",
        0.5,
        true,
        315.0,
    ),
    // 14. Console 32
    PluginHardwareManifest::new(
        PanelArchetype::MultiChannelMixer,
        ControlCalibration::TwelveOClockClockwise270,
        "Console 32",
        "plugins/greg_console_32/panel.png",
        0.5,
        true,
        0.0,
    ),
    // 15. Pad Sampler 4x4 MPC
    PluginHardwareManifest::new(
        PanelArchetype::VerticalModule,
        ControlCalibration::SevenThirtyClockwise270,
        "Pad Sampler 4x4 MPC",
        "plugins/greg_pad_sampler_4x4_mpc/panel.png",
        0.5,
        true,
        315.0,
    ),
    // 16. Drum Machine 808
    PluginHardwareManifest::new(
        PanelArchetype::VerticalModule,
        ControlCalibration::SevenThirtyClockwise270,
        "Drum Machine 808",
        "plugins/greg_drum_machine_808/panel.png",
        0.5,
        true,
        315.0,
    ),
    // 17. Drum Machine 909
    PluginHardwareManifest::new(
        PanelArchetype::VerticalModule,
        ControlCalibration::SevenThirtyClockwise270,
        "Drum Machine 909",
        "plugins/greg_drum_machine_909/panel.png",
        0.5,
        true,
        315.0,
    ),
    // 18. Poly-Synth
    PluginHardwareManifest::new(
        PanelArchetype::VerticalModule,
        ControlCalibration::TwelveOClockClockwise270,
        "Poly-Synth",
        "plugins/greg_poly_synth/panel.png",
        0.5,
        true,
        0.0,
    ),
    // 19. Modular
    PluginHardwareManifest::new(
        PanelArchetype::VerticalModule,
        ControlCalibration::SevenThirtyClockwise270,
        "Modular",
        "plugins/greg_modular/panel.png",
        0.5,
        true,
        315.0,
    ),
    // 20. Surgical/Dynamic EQ
    PluginHardwareManifest::new(
        PanelArchetype::RackHorizontal,
        ControlCalibration::SevenThirtyClockwise270,
        "Surgical Dynamic EQ",
        "plugins/greg_surgical_dynamic_eq/panel.png",
        0.5,
        true,
        315.0,
    ),
    // 21. Spatial 3D Radar
    PluginHardwareManifest::new(
        PanelArchetype::RackHorizontal,
        ControlCalibration::TwelveOClockClockwise270,
        "Spatial 3D Radar",
        "plugins/greg_spatial_3d_radar/panel.png",
        0.5,
        true,
        0.0,
    ),
    // 22. Mastering Desk
    PluginHardwareManifest::new(
        PanelArchetype::RackHorizontal,
        ControlCalibration::SevenThirtyClockwise270,
        "Mastering Desk",
        "plugins/greg_mastering_desk/panel.png",
        0.5,
        true,
        315.0,
    ),
    // 23. Stompbox Space Echo
    PluginHardwareManifest::new(
        PanelArchetype::RackHorizontal,
        ControlCalibration::TwelveOClockClockwise270,
        "Stompbox Space Echo",
        "plugins/greg_stompbox_space_echo/panel.png",
        0.5,
        true,
        0.0,
    ),
    // 24. Drawbar Organ
    PluginHardwareManifest::new(
        PanelArchetype::VerticalModule,
        ControlCalibration::SevenThirtyClockwise270,
        "Drawbar Organ",
        "plugins/greg_drawbar_organ/panel.png",
        0.5,
        true,
        315.0,
    ),
    // 25. AI-Native DAW
    PluginHardwareManifest::new(
        PanelArchetype::RackHorizontal,
        ControlCalibration::SevenThirtyClockwise270,
        "AI-Native DAW",
        "plugins/greg_ai_native_dawn/panel.png",
        0.5,
        true,
        315.0,
    ),
    // 26. Exciter
    PluginHardwareManifest::new(
        PanelArchetype::RackHorizontal,
        ControlCalibration::TwelveOClockClockwise270,
        "Exciter",
        "plugins/greg_exciter/panel.png",
        0.5,
        true,
        0.0,
    ),
    // 27. Low-End Enhancer
    PluginHardwareManifest::new(
        PanelArchetype::RackHorizontal,
        ControlCalibration::SevenThirtyClockwise270,
        "Low-End Enhancer",
        "plugins/greg_low_enhancer/panel.png",
        0.5,
        true,
        315.0,
    ),
    // 28. Creative FX
    PluginHardwareManifest::new(
        PanelArchetype::RackHorizontal,
        ControlCalibration::TwelveOClockClockwise270,
        "Creative FX",
        "plugins/greg_creative_fx/panel.png",
        0.5,
        true,
        0.0,
    ),
    // 29. Routing & Crossover
    PluginHardwareManifest::new(
        PanelArchetype::MultiChannelMixer,
        ControlCalibration::TwelveOClockClockwise270,
        "Routing & Crossover",
        "plugins/greg_routing_xover/panel.png",
        0.5,
        true,
        0.0,
    ),
    // 30. Console Channel Strip
    PluginHardwareManifest::new(
        PanelArchetype::MultiChannelMixer,
        ControlCalibration::TwelveOClockClockwise270,
        "Console Channel Strip",
        "plugins/greg_console_strip/panel.png",
        0.5,
        true,
        0.0,
    ),
    // 31. Limiter/Gate
    PluginHardwareManifest::new(
        PanelArchetype::RackHorizontal,
        ControlCalibration::TwelveOClockClockwise270,
        "Limiter/Gate",
        "plugins/greg_limiter_gate/panel.png",
        0.5,
        true,
        315.0,
    ),
    // 32. Restauro Audio
    PluginHardwareManifest::new(
        PanelArchetype::RackHorizontal,
        ControlCalibration::SevenThirtyClockwise270,
        "Restauro Audio",
        "plugins/greg_audio_restoration/panel.png",
        0.5,
        true,
        315.0,
    ),
    // 33. Strumenti/Synth/Sampler
    PluginHardwareManifest::new(
        PanelArchetype::VerticalModule,
        ControlCalibration::SevenThirtyClockwise270,
        "Strumenti/Synth/Sampler",
        "plugins/greg_instruments_sampler/panel.png",
        0.5,
        true,
        315.0,
    ),
/// Connette `PluginHardwareManifest` a `GuiBuilderTeam` per la sottomissione automatica.
/// Costruisce un `GuiSubmissionPacket` usando le proporzioni dinamiche e i riferimenti
/// agli asset PNG reali specificati nel manifest.
pub fn submit_hardware_manifest_for_audit(
    manifest: &PluginHardwareManifest,
    panel_width_px: f32,
    panel_height_px: f32,
) -> GuiSubmissionPacket {
    let proportions = DynamicProportionsEngine::new(
        manifest.archetype,
        panel_width_px,
        panel_height_px,
        2.0f32,
    );
    let blueprint = LayoutBlueprint::new(panel_width_px, panel_height_px);

    GuiSubmissionPacket {
        blueprint,
        proportions,
        plugin_name: manifest.plugin_name.to_string(),
        render_png: Path::new(manifest.panel_png_path).to_path_buf(),
        proportions,
    }
}

/// Recupera il manifest hardware per un plugin dato il suo nome.
/// Restituisce `None` se il plugin non è nella lista predefinita.
pub fn get_hardware_manifest(plugin_name: &str) -> Option<&'static PluginHardwareManifest> {
    ALL_PLUGIN_HARDWARE_MANIFEST.iter().find(|m| m.plugin_name == plugin_name)
}

/// Esegue l'audit cieco del manifest hardware usando `GuiApproverTeam::review_blind`.
/// Restituisce `Approved` se tutte le verifiche geometriche passano, oppure `Rejected`
/// con un vettore di motivi di rifiuto.
pub fn review_hardware_manifest_blind(manifest: &PluginHardwareManifest) -> GuiGateVerdict {
    let packet = submit_hardware_manifest_for_audit(manifest, 860.0, 340.0);
    use crate::gate::approver_team::GuiApproverTeam;
    GuiApproverTeam::review_blind(&packet)
}

/// Aggiorna il manifest hardware con un nuovo percorso PNG per un plugin specifico.
/// Restituisce `true` se l'aggiornamento ha successo, `false` se il plugin non è stato trovato.
pub fn update_manifest_panel_png(plugin_name: &str, new_png_path: &str) -> bool {
    let manifest = ALL_PLUGIN_HARDWARE_MANIFEST.iter_mut().find(|m| m.plugin_name == plugin_name);
    if let Some(m) = manifest {
        m.panel_png_path = new_png_path;
        true
    } else {
        false
    }
}
];
    // 26. Exciter
    PluginHardwareManifest::new(
        PanelArchetype::RackHorizontal,
        ControlCalibration::TwelveOClockClockwise270,
        "Exciter",
        "plugins/greg_exciter/panel.png",
        0.5,
        true,
        0.0,
    ),
    // 27. Low-End Enhancer
    PluginHardwareManifest::new(
        PanelArchetype::RackHorizontal,
        ControlCalibration::SevenThirtyClockwise270,
        "Low-End Enhancer",
        "plugins/greg_low_enhancer/panel.png",
        0.5,
        true,
        315.0,
    ),
    // 28. Creative FX
    PluginHardwareManifest::new(
        PanelArchetype::RackHorizontal,
        ControlCalibration::TwelveOClockClockwise270,
        "Creative FX",
        "plugins/greg_creative_fx/panel.png",
        0.5,
        true,
        0.0,
    ),
    // 29. Routing & Crossover
    PluginHardwareManifest::new(
        PanelArchetype::MultiChannelMixer,
        ControlCalibration::TwelveOClockClockwise270,
        "Routing & Crossover",
        "plugins/greg_routing_xover/panel.png",
        0.5,
        true,
        0.0,
    ),
    // 30. Console Channel Strip
    PluginHardwareManifest::new(
        PanelArchetype::MultiChannelMixer,
        ControlCalibration::TwelveOClockClockwise270,
        "Console Channel Strip",
        "plugins/greg_console_strip/panel.png",
        0.5,
        true,
        0.0,
    ),
    // 31. Limiter/Gate
    PluginHardwareManifest::new(
        PanelArchetype::RackHorizontal,
        ControlCalibration::TwelveOClockClockwise270,
        "Limiter/Gate",
        "plugins/greg_limiter_gate/panel.png",
        0.5,
        true,
        315.0,
    ),
    // 32. Restauro Audio
    PluginHardwareManifest::new(
        PanelArchetype::RackHorizontal,
        ControlCalibration::SevenThirtyClockwise270,
        "Restauro Audio",
        "plugins/greg_audio_restoration/panel.png",
        0.5,
        true,
        315.0,
    ),
    // 33. Strumenti/Synth/Sampler
    PluginHardwareManifest::new(
        PanelArchetype::VerticalModule,
        ControlCalibration::SevenThirtyClockwise270,
        "Strumenti/Synth/Sampler",
        "plugins/greg_instruments_sampler/panel.png",
        0.5,
        true,
        315.0,
    ),