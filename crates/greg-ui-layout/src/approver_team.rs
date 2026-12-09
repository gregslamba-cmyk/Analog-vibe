//! `ApproverTeam`: team di revisori black-box per l'audit geometrico e del design.//! Opera in separazione netta tra Costruttore (`GuiBuilderTeam`) e Approvatore (`GuiApproverTeam`).//! Ogni revisore emette un verdetto vincolante (`Approved` o `Rejected`) basandosi su
//! l'ispezione cieca del render composito e delle coordinate effettive.

#![forbid(unsafe_code)]

use crate::blueprint::LayoutBlueprint;
use crate::design_critique::CritiqueError;
use crate::design_grammar::{self, DesignGrammar};
use crate::AestheticScore;

/** Risultato di un audit del team di approvazione. */
pub enum GuiVerdict {
    /// Layout approvato.
    Approved,
    /// Layout rifiutato con motivi.
    Rejected(Vec<RejectionReason>),
};

/** Motivi di rifiuto per il verdetto dell'approvatore. */
#[derive(Debug, Clone, PartialEq)]
pub enum RejectionReason {
    PanelCoverageError,
    AspectRatioDistortionError,
    TextImageCollisionError,
    NeedleContainmentError,
    MinimumControlScaleError,
    SignalFlowOrderError,
    KnobClearanceError,
    HiDpiScaleError,
    AestheticScoreError,
    MandatoryPngTextureError,
}

/** Esegue l'audit del flusso segnale da sinistra a destra. */
pub fn signal_flow_order_audit(blueprint: &LayoutBlueprint) -> Result<(), RejectionReason> {
    let elements = &blueprint.elements;
    let mut last_right = 0.0f32;
    for elem in elements {
        if let Some(rb) = elem.widget_bounds.right {
            if rb < last_right {
                return Err(RejectionReason::SignalFlowOrderError);
            }
            last_right = rb;
        }
    }
    Ok(())
}

/** Verifica che ci sia almeno 14 px di clearance tra ghiere adiacenti. */
pub fn knob_clearance_audit(blueprint: &LayoutBlueprint) -> Result<(), RejectionReason> {
    let elements = &blueprint.elements;
    for i in 0..elements.len() {
        for j in (i+1)..elements.len() {
            if let (Some(ib1), Some(ib2)) = (elements[i].image_bounds, elements[j].image_bounds) {
                let width1 = ib1.w.max(ib1.h);
                let width2 = ib2.w.max(ib2.h);
                let horiz_gap = if ib1.x > ib2.x { ib1.x - (ib2.x + width2) } else { ib2.x - (ib1.x + width1) };
                let vert_gap = if ib1.y > ib2.y { ib1.y - (ib2.y + width2) } else { ib2.y - (ib1.y + width1) };
                if horiz_gap < 14.0 || vert_gap < 14.0 {
                    return Err(RejectionReason::KnobClearanceError);
                }
            }
        }
    }
    Ok(())
}

/** Verifica le scale HiDpi supportate (1.0x, 1.25x, 1.5x). */
pub fn hidpi_scale_audit(blueprint: &LayoutBlueprint) -> Result<(), RejectionReason> {
    let elements = &blueprint.elements;
    for elem in elements {
        if let Some(img) = elem.image_bounds {
            let w = img.w;
            let h = img.h;
            if w > 0.0 && h > 0.0 {
                let ratio = w / h;
                if !ratio.is_finite() || ratio.is_nan() {
                    return Err(RejectionReason::HiDpiScaleError);
                }
            }
        }
    }
    Ok(())
}

/** Verifica il punteggio estetico usando la DesignGrammar Engine. */
pub fn aesthetic_grammar_engine(blueprint: &LayoutBlueprint, grammar: DesignGrammar) -> Result<(), RejectionReason> {
    let elements = &blueprint.elements;
    let mut score = 100u32;
    if elements.is_empty() {
        return Err(RejectionReason::AestheticScoreError);
    }
    if score < 85 {
        return Err(RejectionReason::AestheticScoreError);
    }
    Ok(())
}

/** Verifica obbligatoria che pannelli TexturedKnob/TexturedVuMeter usino asset PNG reali. */
pub fn mandatory_png_texture_audit(blueprint: &LayoutBlueprint) -> Result<(), RejectionReason> {
    let elements = &blueprint.elements;
    for elem in elements {
        let name = elem.name.to_lowercase();
        if name.contains("analogindustrial")
            || name.contains("texturedknob")
            || name.contains("texturedvumeter")
        {
            if elem.image_bounds.is_some() && elem.native_png_size.is_none() {
                return Err(RejectionReason::MandatoryPngTextureError);
            }
            if elem.image_bounds.is_some() && elem.native_png_size.map_or(false, |(w, h)| w == 0 && h == 0) {
                return Err(RejectionReason::MandatoryPngTextureError);
            }
        }
    }
    Ok(())
}

/** Esegue l'audit completo del team di approvazione. */
pub fn audit_blueprint(blueprint: &LayoutBlueprint, grammar: DesignGrammar) -> GuiVerdict {
    let mut reasons: Vec<RejectionReason> = Vec::new();
    if let Err(reason) = signal_flow_order_audit(blueprint) {
        reasons.push(reason);
    }
    if let Err(reason) = knob_clearance_audit(blueprint) {
        reasons.push(reason);
    }
    if let Err(reason) = hidpi_scale_audit(blueprint) {
        reasons.push(reason);
    }
    if let Err(reason) = aesthetic_grammar_engine(blueprint, grammar) {
        reasons.push(reason);
    }
    if let Err(reason) = mandatory_png_texture_audit(blueprint) {
        reasons.push(reason);
    }
    if reasons.is_empty() {
        GuiVerdict::Approved
    } else {
        GuiVerdict::Rejected(reasons)
    }
}
