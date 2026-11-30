//! # Greg Neve 73 Comp
//!
//! Neve-style VCA bus compressor with selectable revision (73/81).
//! f64 precision, zero heap allocations in process(), NaN/Inf sanitized.
//! No registered trademarks; descriptive naming only.
//!
//! Copyright (c) 2026 Alberto Gregorio Ferraris. All rights reserved.

#![forbid(unsafe_code)]
#![allow(
    unknown_lints,
    semicolon_in_expressions_from_non_local_macros,
    clippy::too_many_arguments
)]

use std::{sync::Arc, sync::atomic::Ordering};

use core_dsp::core_dsp_modules::{
    bus_comp::VcaBusComp,
    metering::Metering,
    panic_protection::{PanicProtection, ProtectionResult},
    realtime_controls::{BypassCrossfade, LatencyDelay},
    resampler_bitdepth::{Oversampler, OversamplingFactor},
    routing_matrix::{RoutingMatrix, RoutingMode},
};
use greg_gui_core::{GuiTelemetry, create_greg_editor_with_params};
use greg_gui_core::prelude::*;
use nih_plug::prelude::*;
use plugin_support::{CommonChannelParams, SURROUND_IO_LAYOUTS, multichannel::ChannelSetup};

#[derive(Clone, Lens)]
struct EditorData {
    params: Arc<GregNeveCompParams>,
}

impl Model for EditorData {}

#[derive(Enum, Debug, PartialEq, Eq, Clone, Copy)]
enum Oversampling {
    #[id = "1x"]
    #[name = "1x"]
    X1,
    #[id = "2x"]
    #[name = "2x"]
    X2,
    #[id = "4x"]
    #[name = "4x"]
    X4,
    #[id = "8x"]
    #[name = "8x"]
    X8,
}

impl Default for Oversampling { fn default() -> Self { Oversampling::X1 } }

impl From<Oversampling> for OversamplingFactor {
    fn from(value: Oversampling) -> Self {
        match value {
            Oversampling::X1 => OversamplingFactor::X1,
            Oversampling::X2 => OversamplingFactor::X2,
            Oversampling::X4 => OversamplingFactor::X4,
            Oversampling::X8 => OversamplingFactor::X8,
        }
    }
}

#[derive(Params)]
struct GregNeveCompParams {
    #[id = "bypass"]
    bypass: BoolParam,
    #[id = "threshold_db"]
    threshold_db: FloatParam,
    #[id = "ratio"]
    ratio: FloatParam,
    #[id = "attack_ms"]
    attack_ms: FloatParam,
    #[id = "release_ms"]
    release_ms: FloatParam,
    #[id = "vca_drive"]
    vca_drive: FloatParam,
    #[id = "Oversampling"]
    oversampling: EnumParam<Oversampling>,
    #[id = "invert_left"]
    invert_left: BoolParam,
    #[nested]
    channel_setup: CommonChannelParams,
}

impl Default for GregNeveCompParams {
    fn default() -> Self {
        Self {
            bypass: BoolParam::new("Bypass", false),
            threshold_db: FloatParam::new("Threshold", -20.0, FloatRange::Linear { min: -40.0, max: 0.0 }).with_unit(" dB"),
            ratio: FloatParam::new("Ratio", 4.0, FloatRange::Linear { min: 1.0, max: 20.0 }).with_unit(" :"),
            attack_ms: FloatParam::new("Attack", 5.0, FloatRange::Linear { min: 0.1, max: 100.0 }).with_unit(" ms"),
            release_ms: FloatParam::new("Release", 100.0, FloatRange::Linear { min: 10.0, max: 2000.0 }).with_unit(" ms"),
            vca_drive: FloatParam::new("VCA Drive", 1.0, FloatRange::Linear { min: 0.0, max: 1.0 }),
            oversampling: EnumParam::new("Oversampling", Oversampling::X1),
            invert_left: BoolParam::new("Invert Left Polarity", false),
            channel_setup: CommonChannelParams::default(),
        }
    }
}
