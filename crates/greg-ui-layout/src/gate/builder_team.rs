//! `builder_team.rs` — `GuiBuilderTeam` che costruisce il layout pixel-per-pixel.
//! Usa `DynamicProportionsEngine` + `LayoutBlueprint` per comporre il render
//! del plugin usando i PNG reali su disco.
//!#![forbid(unsafe_code)]

use crate::dynamic_proportions::DynamicProportionsEngine;
use crate::blueprint::LayoutBlueprint;

/// Team builder che compone il layout GUI usando proporzioni dinamiche.
pub struct GuiBuilderTeam;

impl GuiBuilderTeam {
    /// Crea un pacchetto di sottomissione per l'audit.
    pub fn submit_for_audit(
        plugin_name: String,
        archetype: crate::dynamic_proportions::PanelArchetype,
        panel_width_px: f32,
        panel_height_px: f32,
    ) -> GuiSubmissionPacket {
        let proportions = DynamicProportionsEngine::new(archetype, panel_width_px, panel_height_px, 2.0f32);
        let blueprint = LayoutBlueprint::new(panel_width_px, panel_height_px);
        
        GuiSubmissionPacket {
            blueprint,
            proportions,
            plugin_name,
        }
    }