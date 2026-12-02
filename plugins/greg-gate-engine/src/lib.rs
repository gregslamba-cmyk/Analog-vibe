//! # greg-gate-engine — MonoEngine rlib per noise gate `greg-gate`.
//!
//! Estratto e pulito da `plugins/greg-gate` per la condivisione multipiattaforma.
//! Garantisce elaborazione `f64`, zero allocazioni nel thread audio (`process`),
//! silenzio esatto `0.0 -> 0.0`, e `initialize()` che fallisce se `configure()`
//! restituisce `Err`.
//!
//! Il motore incapsula lo stato mono completo del noise gate: `Threshold`,
//! `Range/Floor`, `Attack`, `Hold`, `Release`, `Hysteresis`, sidechain HPF/LPF,
//! `Lookahead` e l'uscita MIDI configurabile (5 modalità di trigger, `Pulse Length`,
//! `MIDI Note`, `MIDI Channel`, `Velocity Mode`).
//!
//! Licenza Dual: GNU GPLv3 or later + Proprietary Commercial License.
//!
//! Copyright (c) 2026 Alberto Gregorio Ferraris. All rights reserved.
//! Dual License: GNU GPLv3 or later + Proprietary Commercial License.

#![forbid(unsafe_code)]
#![allow(clippy::collapsible_if)]

pub mod gate;
pub mod midi;

pub use gate::{GateEngine, GateEngineParams};
pub use midi::{GateMidiEvent, MidiTriggerMode, MidiVelocityMode};