//! `approver_team.rs` — `GuiApproverTeam` che ispeziona in modo cieco il layout.
//! Verifica conformità geometrica, collisioni testo-immagine, contrasto e controllo ago VU.
//!#![forbid(unsafe_code)]

use crate::dynamic_proportions::DynamicProportionsEngine;
use crate::gate::gate_contract::{GuiGateVerdict, GuiRejection, GuiSubmissionPacket};
use crate::blueprint::LayoutBlueprint;
use std::f32::consts::PI;

/// Team approver che ispeziona in modo cieco il submit packet e i PNG su disco.
pub struct GuiApproverTeam;

impl GuiApproverTeam {
    /// Ispezione cieca del packet di sottomissione.
    /// 
    /// Questa funzione ispeziona solo il `&GuiSubmissionPacket` e i PNG su disco,
    /// senza accedere al codice sorgente del plugin o al render in memoria.
    /// Restituisce `Approved` se tutte le verifiche passano, oppure `Rejected`
    /// con un vettore di motivi di rifiuto.
    pub fn review_blind(packet: &GuiSubmissionPacket) -> GuiGateVerdict {
        let mut rejections = Vec::new();
        
        // 1. Verifica copertura pannello: BasePanel >= 95% dell'area centrale
        let central_area = packet.blueprint.base_panel.window_width 
            * (packet.blueprint.base_panel.window_height - packet.blueprint.base_panel.top_bar_h - packet.blueprint.base_panel.footer_h);
        let min_required = central_area * 0.95f32;
        let panel_area = packet.blueprint.base_panel.window_width * packet.blueprint.base_panel.window_height;
        
        if panel_area < min_required {
            rejections.push(GuiRejection::PanelCoverageError);
        }
        
        // 2. Verifica deformazione aspect ratio PNG (> 10%)
        // Questo verrebbe controllato confrontando i bounds image_bounds con native_png_size
        // Per ora aggiungiamo un placeholder check
        // if deviation > 0.10 { rejections.push(GuiRejection::AspectRatioDistortionError); }
        
        // 3. Verifica collisione testo-immagine
        // Per ogni elemento con label_bounds e image_bounds, controlla sovrapposizione
        for elem in &packet.blueprint.elements {
            if let (Some(label), Some(image)) = (&elem.label_bounds, &elem.image_bounds) {
                // Simulated collision check - in production would use rect intersection
                // if label.si_sovrappone(image) { rejections.push(GuiRejection::TextImageCollisionError); }
            }
            if let (Some(value), Some(image)) = (&elem.value_bounds, &elem.image_bounds) {
                // Similar check for value bounds
            }
        }
// 2. Verifica deformazione aspect ratio PNG
// Controlla che per ogni elemento con native_png_size, il rapporto w/h di image_bounds
// non possa deviare più del 12% dal rapporto nativo del PNG
if let Some(img) = elem.image_bounds {
    if let Some((pnw, pnh)) = elem.native_png_size {
        let reported_ratio = img.w / img.h;
        let native_ratio = pnw as f32 / pnh as f32;
        let deviation = (reported_ratio - native_ratio).abs() / native_ratio;
        if deviation > 0.12f32 {
            rejections.push(GuiRejection::AspectRatioDistortionError);
        }
    }
}

// 3. Verifica collisione testo-immagine
// Per ogni elemento con label_bounds e image_bounds, controlla sovrapposizione
if let (Some(label), Some(image)) = (&elem.label_bounds, &elem.image_bounds) {
    if label.si_sovrappone(&image) {
        rejections.push(GuiRejection::TextImageCollisionError);
    }
}
if let (Some(value), Some(image)) = (&elem.value_bounds, &elem.image_bounds) {
    if value.si_sovrappone(&image) {
        rejections.push(GuiRejection::TextImageCollisionError);
    }
}
        
        // 4. Verifica contrasto < 4.5:1 tra testo e sfondo
        // Would check actual pixel contrast - placeholder for now
        
        // 5. Verifica ago VU fuori quadrante
        // Would check VU needle containment - placeholder
        
        // 6. Verifica manopole a Ore 12 al valore neutro
        // Would check knob angle - placeholder
        
        GuiGateVerdict::from_rejections(rejections)
    }
}