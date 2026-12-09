//! `greg-ui-layout` — libreria dedicata di composizione visiva e conoscenza grafica.
//!
//! Crate totalmente separata da `core-dsp` e dal thread audio reale: zero
//! allocazioni, zero lock, `#![forbid(unsafe_code)]`, zero `.unwrap()` /
//! zero `.expect()`.
//!
//! Fornisisce:
//! - lo stack di livelli ordinati e Z-Order ([`LayerStack`], [`RenderLayer`], [`ZOrder`]);
//! - le grammatiche di design ([`DesignGrammar`]: [`AnalogIndustrial`],
//!   [`WaWabiSabi`], [`MinimalStudio`]);
//! - l'enciclopedia degli archetipi di pannello hardware/DAW ([`PanelArchetype`],
//!   zero marchi registrati);
//! - il calcolo della dimensione ottimale della finestra ([`auto_fit_width`],
//!   [`WindowSpec`]);
//! - il revisore automatico di composizione ([`DesignCritiqueAuditor`],
//!   eseguito su `#[test]`).

#![forbid(unsafe_code)]

pub mod blueprint;
pub mod color_and_craft_science;
pub mod design_critique;
pub mod design_grammar;
pub mod layer_stack;
pub mod panel_archetype;
pub mod window_sizing;

pub use design_critique::{CritiqueError, DesignCritiqueAuditor};
pub use blueprint::{LayoutBlueprint, LayoutBlueprintError};
pub use design_grammar::{
    AnalogIndustrial, DesignGrammar, GrammarError, GridSpec, KnobClass, MinimalStudio,
    TypoLevel, WaWabiSabi,
};
pub use layer_stack::{LayerError, LayerStack, Rect, RenderLayer, ZOrder};
pub use panel_archetype::PanelArchetype;
pub use window_sizing::{auto_fit_height, auto_fit_width, WindowSpec};
