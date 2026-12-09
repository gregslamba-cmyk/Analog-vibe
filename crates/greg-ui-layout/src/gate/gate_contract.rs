//! `gate_contract.rs` — Contratto double-black-box inter-team per l'audit GUI.
//! Definisce il pacchetto di sottomissione e il verdetto dell'audit.
//!#![forbid(unsafe_code)]

use crate::dynamic_proportions::DynamicProportionsEngine;
use crate::layer_stack::Rect;
use std::path::Path;

/// Rejettaioni possibili dall'audit black-box dell'approver.
#[derive(Debug, Clone, PartialEq)]
pub enum GuiRejection {
    /// BasePanel copre meno del 95% dell'area centrale.
    PanelCoverageError,
    /// Deformazione aspect ratio PNG > 10%.
    AspectRatioDistortionError,
    /// Collisione tra testo e immagini dei controlli.
    TextImageCollisionError,
    /// Aloni bianchi non scontornati fuori dai quadranti VU/testo.
    UntrimmedWhitespaceError,
    /// Contrasto < 4.5:1 tra testo e sfondo.
    ContrastError,
    /// Ago VU fuori dai bounds del quadrante.
    NeedleOutOfBoundsError,
    /// Manopole non a Ore 12 al valore neutro.
    KnobNotAtNoonError,
}

/// Packet di sottomissione GUI dal builder team all'approver team.
#[derive(Debug, Clone)]
pub struct GuiSubmissionPacket {
    /// Blueprint geometrico del layout.
    pub blueprint: crate::blueprint::LayoutBlueprint,
    /// Render composito PNG generato dal builder.
    pub render_png: std::path::PathBuf,
    /// Elementi del layout con le loro proporzioni dinamiche.
    pub proportions: DynamicProportionsEngine,
    /// Nome del plugin sottoposto a audit.
    pub plugin_name: String,
}

/// Verdetto dell'audit black-box.
#[derive(Debug, Clone, PartialEq)]
pub enum GuiGateVerdict {
    /// Audit passato - tutte le verifiche superate.
    Approved,
    /// Audit fallito - liste di ragioni di rejection.
    Rejected(Vec<GuiRejection>),
}

impl GuiGateVerdict {
    /// Converte un vettore di rifiuti nel verdict appropriato.
    pub fn from_rejections(rejections: Vec<GuiRejection>) -> Self {
        if rejections.is_empty() {
            GuiGateVerdict::Approved
        } else {
            GuiGateVerdict::Rejected(rejections)
        }
    }
}