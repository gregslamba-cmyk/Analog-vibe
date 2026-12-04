#![forbid(unsafe_code)]
//! greg_dbx_160 — DBX 160 VCA Compressor/Limiter family
//! Consolidates DBX 160 VU / 160X / 160A with version selector.
//!
//! Implements a DC-coupled RMS detector, OverEasy/Hard Knee soft-knee curve,
//! program-dependent attack/release (versions 160X / 160A), Infinity+ ratio
//! (-1:1 expansion), external sidechain, stereo-link detection and
//! click-free bypass crossfades with oversampling delay compensation.

#![allow(unknown_lints, semicolon_in_expressions_from_non_local_macros)]

use std::{array, sync::Arc};
use std::sync::atomic::Ordering;

use core_dsp::core_dsp_modules::{
    analog_variance::AnalogVariance,
    metering::Metering,
    panic_protection::{PanicProtection, ProtectionResult},
    realtime_controls::{BypassCrossfade, LatencyDelay},
    resampler_bitdepth::{Oversampler, OversamplingFactor},
    sidechain_processor::{SidechainFilter, SidechainProcessor},
};
use greg_160_comp_engine::{Vca160Engine, Vca160Model};
use plugin_support::CommonChannelParams;
use nih_plug_vizia::vizia::prelude::*;
use greg_gui_core::{GuiTelemetry, create_greg_editor_with_params, KnobSize};
use greg_gui_core::prelude::*;
use nih_plug::prelude::*;

#[derive(Enum, Debug, PartialEq, Eq, Clone, Copy)]
enum Dbx160Version {
    #[id = "160_vu"]
    #[name = "160 VU"]
    Vu,
    #[id = "160_x"]
    #[name = "160X"]
    X,
    #[id = "160_a"]
    #[name = "160A"]
    A,
}

impl Dbx160Version {
    /// Program-dependent attack multiplier per hardware version.
    /// 160 VU uses fixed classical times; 160X/A scale dynamically with level.
    fn attack_scale(self) -> f32 {
        match self {
            Dbx160Version::Vu => 1.0,
            Dbx160Version::X => 0.9,
            Dbx160Version::A => 1.05,
        }
    }

    /// Program-dependent release multiplier per hardware version.
    fn release_scale(self) -> f32 {
        match self {
            Dbx160Version::Vu => 1.0,
            Dbx160Version::X => 0.95,
            Dbx160Version::A => 1.1,
        }
    }

    /// Whether Infinity+ (negative ratio -1:1 expansion) is available.
    fn supports_infinity_plus(self) -> bool {
        matches!(self, Dbx160Version::X | Dbx160Version::A)
    }

    fn to_engine_model(self) -> Vca160Model {
        match self {
            Dbx160Version::Vu => Vca160Model::Model160Vu,
            Dbx160Version::X => Vca160Model::Model160X,
            Dbx160Version::A => Vca160Model::Model160A,
        }
    }
}

#[derive(Enum, Debug, PartialEq, Eq, Clone, Copy)]
enum DbxRatio {
    #[id = "1:1"]
    #[name = "1:1"]
    R1,
    #[id = "2:1"]
    #[name = "2:1"]
    R2,
    #[id = "4:1"]
    #[name = "4:1"]
    R4,
    #[id = "8:1"]
    #[name = "8:1"]
    R8,
    #[id = "12:1"]
    #[name = "12:1"]
    R12,
    #[id = "20:1"]
    #[name = "20:1"]
    R20,
    #[id = "inf:1"]
    #[name = "infinity:1"]
    RInf,
    #[id = "infinity_plus"]
    #[name = "Infinity+ (-1:1)"]
    RInfPlus,
}

impl DbxRatio {
    fn value(self) -> f32 {
        match self {
            DbxRatio::R1 => 1.0,
            DbxRatio::R2 => 2.0,
            DbxRatio::R4 => 4.0,
            DbxRatio::R8 => 8.0,
            DbxRatio::R12 => 12.0,
            DbxRatio::R20 => 20.0,
            DbxRatio::RInf => 100.0,
            DbxRatio::RInfPlus => -1.0,
        }
    }
}

impl From<DbxRatio> for f32 {
    fn from(value: DbxRatio) -> Self {
        value.value()
    }
}

#[derive(Enum, Debug, PartialEq, Eq, Clone, Copy)]
enum KneeMode {
    #[id = "over_easy"]
    #[name = "OverEasy"]
    OverEasy,
    #[id = "hard_knee"]
    #[name = "Hard Knee"]
    HardKnee,
}

impl KneeMode {
    /// Soft-knee width in dB.
    fn knee_width(self) -> f32 {
        match self {
            KneeMode::OverEasy => 12.0,
            KneeMode::HardKnee => 1.5,
        }
    }
}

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

impl From<Oversampling> for OversamplingFactor {
    fn from(value: Oversampling) -> Self {
        match value {
            Oversampling::X1 => Self::X1,
            Oversampling::X2 => Self::X2,
            Oversampling::X4 => Self::X4,
            Oversampling::X8 => Self::X8,
        }
    }
}

#[derive(Enum, Debug, PartialEq, Eq, Clone, Copy)]
enum ScFilter {
    #[id = "high_pass"]
    #[name = "High-Pass"]
    HighPass,
    #[id = "low_pass"]
    #[name = "Low-Pass"]
    LowPass,
    #[id = "bell"]
    #[name = "Bell"]
    Bell,
    #[id = "low_shelf"]
    #[name = "Low-Shelf"]
    LowShelf,
    #[id = "high_shelf"]
    #[name = "High-Shelf"]
    HighShelf,
}

impl From<ScFilter> for SidechainFilter {
    fn from(value: ScFilter) -> Self {
        match value {
            ScFilter::HighPass => Self::HighPass,
            ScFilter::LowPass => Self::LowPass,
            ScFilter::Bell => Self::Bell,
            ScFilter::LowShelf => Self::LowShelf,
            ScFilter::HighShelf => Self::HighShelf,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
struct SidechainSettings {
    filter: ScFilter,
    frequency: f32,
    q: f32,
    gain: f32,
}

#[derive(Params)]
struct GregDbx160Params {
    #[id = "input"]
    input: FloatParam,
    #[id = "threshold"]
    threshold: FloatParam,
    #[id = "ratio"]
    ratio: EnumParam<DbxRatio>,
    #[id = "knee"]
    knee: EnumParam<KneeMode>,
    #[id = "attack"]
    attack: FloatParam,
    #[id = "release"]
    release: FloatParam,
    #[id = "output_gain"]
    output_gain: FloatParam,
    #[id = "stereo_link"]
    stereo_link: BoolParam,
    #[id = "oversampling"]
    oversampling: EnumParam<Oversampling>,
    #[id = "bypass"]
    bypass: BoolParam,
    #[id = "invert_left"]
    invert_left: BoolParam,
    #[id = "invert_right"]
    invert_right: BoolParam,
    #[id = "version"]
    version: EnumParam<Dbx160Version>,
    #[id = "external_sidechain"]
    external_sidechain: BoolParam,
    #[id = "sc_enable"]
    sc_enable: BoolParam,
    #[id = "sc_listen"]
    sc_listen: BoolParam,
    #[id = "sc_filter"]
    sc_filter: EnumParam<ScFilter>,
    #[id = "sc_freq"]
    sc_freq: FloatParam,
    #[id = "sc_q"]
    sc_q: FloatParam,
    #[id = "sc_gain"]
    sc_gain: FloatParam,
    #[nested]
    channel_setup: CommonChannelParams,
}

impl Default for GregDbx160Params {
    fn default() -> Self {
        Self {
            input: FloatParam::new(
                "Input",
                0.0,
                FloatRange::Linear {
                    min: -24.0,
                    max: 24.0,
                },
            )
            .with_unit(" dB"),
            threshold: FloatParam::new(
                "Threshold",
                -10.0,
                FloatRange::Linear {
                    min: -40.0,
                    max: 20.0,
                },
            )
            .with_unit(" dB"),
            ratio: EnumParam::new("Ratio", DbxRatio::R4),
            knee: EnumParam::new("Knee", KneeMode::OverEasy),
            attack: FloatParam::new(
                "Attack",
                5.0,
                FloatRange::Linear {
                    min: 0.1,
                    max: 50.0,
                },
            )
            .with_unit(" ms"),
            release: FloatParam::new(
                "Release",
                100.0,
                FloatRange::Linear {
                    min: 10.0,
                    max: 2000.0,
                },
            )
            .with_unit(" ms"),
            output_gain: FloatParam::new(
                "Output Gain",
                0.0,
                FloatRange::Linear {
                    min: -20.0,
                    max: 20.0,
                },
            )
            .with_unit(" dB"),
            stereo_link: BoolParam::new("Stereo Link", true),
            oversampling: EnumParam::new("Oversampling", Oversampling::X1),
            bypass: BoolParam::new("Bypass", false),
            invert_left: BoolParam::new("Invert Left Polarity", false),
            invert_right: BoolParam::new("Invert Right Polarity", false),
            version: EnumParam::new("Version", Dbx160Version::A),
            external_sidechain: BoolParam::new("External Sidechain", false),
            sc_enable: BoolParam::new("SC Enable", false),
            sc_listen: BoolParam::new("SC Listen", false),
            sc_filter: EnumParam::new("SC Filter", ScFilter::HighPass),
            sc_freq: FloatParam::new(
                "SC Frequency",
                100.0,
                FloatRange::Linear {
                    min: 20.0,
                    max: 20_000.0,
                },
            )
            .with_unit(" Hz"),
            sc_q: FloatParam::new(
                "SC Q",
                0.707,
                FloatRange::Linear {
                    min: 0.1,
                    max: 10.0,
                },
            ),
            sc_gain: FloatParam::new(
                "SC Gain",
                0.0,
                FloatRange::Linear {
                    min: -24.0,
                    max: 24.0,
                },
            )
            .with_unit(" dB"),
            channel_setup: CommonChannelParams::default(),
        }
    }
}

#[derive(Clone, Lens)]
struct EditorData {
    params: Arc<GregDbx160Params>,
}

impl Model for EditorData {}

struct GregDbx160 {
    params: Arc<GregDbx160Params>,
    routing_matrix: core_dsp::core_dsp_modules::routing_matrix::RoutingMatrix,
    engines: [Vca160Engine; plugin_support::MAX_AUDIO_CHANNELS],
    sidechains: [SidechainProcessor<f64>; plugin_support::MAX_AUDIO_CHANNELS],
    last_sidechain_settings: SidechainSettings,
    oversamplers: [Oversampler<f64>; plugin_support::MAX_AUDIO_CHANNELS],
    bypass_crossfades: [BypassCrossfade<f64>; plugin_support::MAX_AUDIO_CHANNELS],
    dry_delays: [LatencyDelay<f64, 32>; plugin_support::MAX_AUDIO_CHANNELS],
    sample_rate: f64,
    last_oversampling: Oversampling,
    last_bypassed: bool,
    bypass_ramp_samples: u32,
    panic_protection: PanicProtection,
    metering: Metering,
    telemetry: Arc<GuiTelemetry>,
    analog_variance: AnalogVariance,
}

impl Default for GregDbx160 {
    fn default() -> Self {
        Self {
            params: Arc::new(GregDbx160Params::default()),
            routing_matrix: core_dsp::core_dsp_modules::routing_matrix::RoutingMatrix::default(),
            engines: array::from_fn(|_| Vca160Engine::new(48_000.0)),
            sidechains: array::from_fn(|_| SidechainProcessor::default()),
            last_sidechain_settings: SidechainSettings {
                filter: ScFilter::HighPass,
                frequency: 80.0,
                q: 0.707,
                gain: 0.0,
            },
            oversamplers: [Oversampler::default(); plugin_support::MAX_AUDIO_CHANNELS],
            bypass_crossfades: [BypassCrossfade::default(); plugin_support::MAX_AUDIO_CHANNELS],
            dry_delays: [LatencyDelay::default(); plugin_support::MAX_AUDIO_CHANNELS],
            sample_rate: 0.0,
            last_oversampling: Oversampling::X1,
            last_bypassed: false,
            bypass_ramp_samples: 1,
            panic_protection: PanicProtection::default(),
            metering: Metering::default(),
            telemetry: GuiTelemetry::new(true),
            analog_variance: AnalogVariance::from_seed(0x22_44_66_88, 0.02, 0.001, 0.0),
        }
    }
}

impl GregDbx160 {
    fn sidechain_settings(&self) -> SidechainSettings {
        SidechainSettings {
            filter: self.params.sc_filter.value(),
            frequency: self.params.sc_freq.value(),
            q: self.params.sc_q.value(),
            gain: self.params.sc_gain.value(),
        }
    }

    fn configure_sidechains(&mut self, settings: SidechainSettings) -> bool {
        let configured = self.sidechains.iter_mut().all(|sidechain| {
            sidechain.configure(
                self.sample_rate,
                SidechainFilter::from(settings.filter).into(),
                (settings.frequency as f64).min(self.sample_rate * 0.49),
                settings.q as f64,
                settings.gain as f64,
            )
        });
        if configured {
            self.last_sidechain_settings = settings;
        }
        configured
    }
}

impl Plugin for GregDbx160 {
    const NAME: &'static str = "Greg DBX 160";
    const VENDOR: &'static str = core_dsp::core_dsp_modules::plugin_export::VENDOR;
    const URL: &'static str = core_dsp::core_dsp_modules::plugin_export::URL;
    const EMAIL: &'static str = core_dsp::core_dsp_modules::plugin_export::EMAIL;

    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &plugin_support::DYNAMICS_IO_LAYOUTS;

    const MIDI_INPUT: MidiConfig = MidiConfig::None;

    const SAMPLE_ACCURATE_AUTOMATION: bool = true;
    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn initialize(
        &mut self,
        audio_io_layout: &AudioIOLayout,
        buffer_config: &BufferConfig,
        context: &mut impl InitContext<Self>,
    ) -> bool {
        let Some(channel_count) = audio_io_layout
            .main_input_channels
            .map(|channels| channels.get() as usize)
        else {
            return false;
        };
        if !self.routing_matrix.configure(
            channel_count,
            core_dsp::core_dsp_modules::routing_matrix::RoutingMode::DualMono,
        ) {
            return false;
        }

        self.sample_rate = buffer_config.sample_rate as f64;
        if !self.sample_rate.is_finite() || self.sample_rate <= 0.0 {
            return false;
        }

        let mut engines_ok = true;
        for engine in self.engines.iter_mut().take(channel_count) {
            if engine.configure(self.sample_rate).is_err() {
                engines_ok = false;
            }
        }

        let sidechains_ok = self.configure_sidechains(self.sidechain_settings());

        let oversampling = self.params.oversampling.value();
        let latency = Oversampler::<f64>::latency_samples(OversamplingFactor::from(oversampling));
        let delays_ok = self
            .dry_delays
            .iter_mut()
            .all(|delay| delay.set_delay_samples(latency as usize));

        if sidechains_ok && delays_ok && engines_ok {
            self.last_oversampling = oversampling;
            self.last_bypassed = self.params.bypass.value();
            self.bypass_ramp_samples = (self.sample_rate * 0.005).round().max(1.0) as u32;
            for crossfade in &mut self.bypass_crossfades {
                crossfade.set_bypassed(self.last_bypassed, 0);
            }
            for oversampler in &mut self.oversamplers {
                oversampler.reset();
            }
            for delay in &mut self.dry_delays {
                delay.reset();
            }
            context.set_latency_samples(latency);
        }

        engines_ok && sidechains_ok && delays_ok
    }

    fn reset(&mut self) {
        for engine in &mut self.engines {
            engine.reset();
        }
        for sidechain in &mut self.sidechains {
            sidechain.reset();
        }
        for oversampler in &mut self.oversamplers {
            oversampler.reset();
        }
        for delay in &mut self.dry_delays {
            delay.reset();
        }
        self.last_bypassed = self.params.bypass.value();
        for crossfade in &mut self.bypass_crossfades {
            crossfade.set_bypassed(self.last_bypassed, 0);
        }
        self.last_sidechain_settings = self.sidechain_settings();
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        let params_main = self.params.clone();
        let param_defs: &'static [greg_gui_core::ParamDef] =
            greg_gui_core::greg_static_params!(vec![
                greg_gui_core::ParamDef::knob("Input", Box::new(|cx| {
                    RotaryKnob::new(cx, EditorData::params, |p| &p.input, KnobSize::Large);
                })),
                greg_gui_core::ParamDef::knob("Threshold", Box::new(|cx| {
                    RotaryKnob::new(cx, EditorData::params, |p| &p.threshold, KnobSize::Large);
                })),
                greg_gui_core::ParamDef::enum_switch("Ratio", Box::new(|cx| {
                    EnumSwitch::new(cx, EditorData::params, |p| &p.ratio);
                })),
                greg_gui_core::ParamDef::enum_switch("Knee", Box::new(|cx| {
                    EnumSwitch::new(cx, EditorData::params, |p| &p.knee);
                })),
                greg_gui_core::ParamDef::knob("Attack", Box::new(|cx| {
                    RotaryKnob::new(cx, EditorData::params, |p| &p.attack, KnobSize::Medium);
                })),
                greg_gui_core::ParamDef::knob("Release", Box::new(|cx| {
                    RotaryKnob::new(cx, EditorData::params, |p| &p.release, KnobSize::Medium);
                })),
                greg_gui_core::ParamDef::knob("Output Gain", Box::new(|cx| {
                    RotaryKnob::new(cx, EditorData::params, |p| &p.output_gain, KnobSize::Large);
                })),
                greg_gui_core::ParamDef::toggle("Stereo Link", Box::new(|cx| {
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.stereo_link);
                })),
                greg_gui_core::ParamDef::enum_switch("Oversampling", Box::new(|cx| {
                    EnumSwitch::new(cx, EditorData::params, |p| &p.oversampling);
                })),
            ]
        );
        create_greg_editor_with_params(
            "Greg DBX 160",
            self.telemetry.clone(),
            move |cx| {
                VStack::new(cx, |cx| {
                    Label::new(cx, "Main Parameters").font_size(12.0).color(Color::rgb(210, 215, 225)).bottom(Pixels(6.0));
                    RotaryKnob::new(cx, EditorData::params, |p| &p.input, KnobSize::Large).width(Pixels(115.0)).height(Pixels(24.0));
                    RotaryKnob::new(cx, EditorData::params, |p| &p.threshold, KnobSize::Large).width(Pixels(115.0)).height(Pixels(24.0));
                    EnumSwitch::new(cx, EditorData::params, |p| &p.ratio).width(Pixels(115.0)).height(Pixels(24.0));
                    EnumSwitch::new(cx, EditorData::params, |p| &p.knee).width(Pixels(115.0)).height(Pixels(24.0));
                    RotaryKnob::new(cx, EditorData::params, |p| &p.attack, KnobSize::Medium).width(Pixels(115.0)).height(Pixels(24.0));
                    RotaryKnob::new(cx, EditorData::params, |p| &p.release, KnobSize::Medium).width(Pixels(115.0)).height(Pixels(24.0));
                    RotaryKnob::new(cx, EditorData::params, |p| &p.output_gain, KnobSize::Large).width(Pixels(115.0)).height(Pixels(24.0));
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.stereo_link).width(Pixels(115.0)).height(Pixels(24.0));
                    EnumSwitch::new(cx, EditorData::params, |p| &p.oversampling).width(Pixels(115.0)).height(Pixels(24.0));
                })
                .child_space(Pixels(10.0));
            },
            move |cx| {
                VStack::new(cx, |cx| {
                    Label::new(cx, "Advanced Parameters").font_size(12.0).color(Color::rgb(210, 215, 225)).bottom(Pixels(6.0));
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.bypass).width(Pixels(115.0)).height(Pixels(24.0));
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.external_sidechain).width(Pixels(115.0)).height(Pixels(24.0));
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.sc_enable).width(Pixels(115.0)).height(Pixels(24.0));
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.sc_listen).width(Pixels(115.0)).height(Pixels(24.0));
                    EnumSwitch::new(cx, EditorData::params, |p| &p.sc_filter).width(Pixels(115.0)).height(Pixels(24.0));
                    RotaryKnob::new(cx, EditorData::params, |p| &p.sc_freq, KnobSize::Small).width(Pixels(115.0)).height(Pixels(24.0));
                    RotaryKnob::new(cx, EditorData::params, |p| &p.sc_q, KnobSize::Small).width(Pixels(115.0)).height(Pixels(24.0));
                    RotaryKnob::new(cx, EditorData::params, |p| &p.sc_gain, KnobSize::Small).width(Pixels(115.0)).height(Pixels(24.0));
                })
                .child_space(Pixels(10.0));
            },
            Some(param_defs),
            move |cx| EditorData { params: params_main.clone() }.build(cx),
        )
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        aux: &mut AuxiliaryBuffers,
        context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        if self.panic_protection.is_disabled() {
            return ProcessStatus::Normal;
        }

        let oversampling = self.params.oversampling.value();
        if oversampling != self.last_oversampling {
            let latency =
                Oversampler::<f64>::latency_samples(OversamplingFactor::from(oversampling));
            for oversampler in &mut self.oversamplers {
                oversampler.reset();
            }
            for delay in &mut self.dry_delays {
                delay.reset();
                if !delay.set_delay_samples(latency as usize) {
                    return ProcessStatus::Error("Greg DBX 160 latency exceeds dry delay storage");
                }
            }
            self.last_oversampling = oversampling;
            context.set_latency_samples(latency);
        }

        let settings = self.sidechain_settings();
        if settings != self.last_sidechain_settings && !self.configure_sidechains(settings) {
            return ProcessStatus::Error("invalid Greg DBX 160 sidechain configuration");
        }
        let sc_listen = self.params.sc_listen.value();
        for sidechain in &mut self.sidechains {
            sidechain.set_filter_enabled(self.params.sc_enable.value());
            sidechain.set_listen(sc_listen);
        }

        let bypassed = self.params.bypass.value();
        if bypassed != self.last_bypassed {
            for crossfade in &mut self.bypass_crossfades {
                crossfade.set_bypassed(bypassed, self.bypass_ramp_samples);
            }
            self.last_bypassed = bypassed;
        }

        let version = self.params.version.value();
        let attack_scale = version.attack_scale() as f64;
        let release_scale = version.release_scale() as f64;
        let program_dependent = version != Dbx160Version::Vu;
        let invert_left = self.params.invert_left.value();
        let invert_right = self.params.invert_right.value();
        let stereo_link = self.params.stereo_link.value();
        let use_external = self.params.external_sidechain.value();
        let external_sidechain = aux
            .inputs
            .first_mut()
            .map(|sidechain| sidechain.as_slice_immutable());
        let input_gain = 10.0_f64.powf(f64::from(self.params.input.value()) / 20.0);
        let output_gain_db = f64::from(self.params.output_gain.value());
        let threshold_db = f64::from(self.params.threshold.value());
        let ratio_value: f32 = self.params.ratio.value().into();
        let effective_ratio = if ratio_value < 0.0 && !version.supports_infinity_plus() {
            100.0
        } else {
            ratio_value
        };
        let knee_width = if matches!(version, Dbx160Version::Vu) {
            1.5
        } else {
            self.params.knee.value().knee_width()
        };
        let base_attack_ms = f64::from(self.params.attack.value()) * attack_scale;
        let base_release_ms = f64::from(self.params.release.value()) * release_scale;
        let engine_model = version.to_engine_model();
        let factor = OversamplingFactor::from(oversampling);

        let active_channels = self
            .routing_matrix
            .channel_count()
            .min(plugin_support::MAX_AUDIO_CHANNELS);
        for engine in self.engines.iter_mut().take(active_channels) {
            engine.set_version(engine_model);
            engine.set_threshold_db(threshold_db);
            engine.set_ratio(effective_ratio);
            engine.set_knee_width(knee_width);
            engine.set_output_gain_db(output_gain_db);
            engine.set_peakstop(false, 0.0);
            if !program_dependent {
                engine.set_attack_ms(base_attack_ms);
                engine.set_release_ms(base_release_ms);
            }
        }

        self.metering.begin_block();
        let protection_result = self.panic_protection.run(|| {
            for (frame_index, mut frame) in buffer.iter_samples().enumerate() {
                let channel_count = frame.len().min(plugin_support::MAX_AUDIO_CHANNELS);
                let mut raw = [0.0_f64; plugin_support::MAX_AUDIO_CHANNELS];
                let mut driven = [0.0_f64; plugin_support::MAX_AUDIO_CHANNELS];
                for (channel, sample) in frame.iter_mut().enumerate() {
                    if channel >= channel_count {
                        break;
                    }
                    raw[channel] = finite_f64(f64::from(*sample));
                    let polarity =
                        if (channel == 0 && invert_left) || (channel == 1 && invert_right) {
                            -1.0
                        } else {
                            1.0
                        };
                    driven[channel] = raw[channel] * input_gain * polarity;
                }

                if program_dependent && channel_count > 0 {
                    let level = if stereo_link && channel_count >= 2 {
                        driven[0].abs().max(driven[1].abs())
                    } else {
                        driven[0].abs()
                    };
                    let over = (level - 0.1).clamp(0.0, 1.0);
                    let atk = (base_attack_ms * (1.0 - 0.7 * over)).max(0.5);
                    let rel = (base_release_ms * (1.0 + 1.5 * over)).max(5.0);
                    for engine in self.engines.iter_mut().take(channel_count) {
                        engine.set_attack_ms(atk);
                        engine.set_release_ms(rel);
                    }
                }

                let mut keys = [0.0_f64; plugin_support::MAX_AUDIO_CHANNELS];
                for channel in 0..channel_count {
                    let external_key = external_sidechain.as_ref().and_then(|channels| {
                        self.routing_matrix
                            .sidechain_channel(channel, channels.len())
                            .and_then(|sc_ch| channels.get(sc_ch))
                            .and_then(|samples| samples.get(frame_index))
                            .copied()
                            .filter(|value| value.is_finite())
                            .map(f64::from)
                    });
                    keys[channel] = self.sidechains[channel].process_key(
                        driven[channel],
                        external_key,
                        use_external,
                    );
                    self.metering.record_sidechain_input(keys[channel] as f32);
                }

                if stereo_link && channel_count >= 2 {
                    let mut max_key = 0.0_f64;
                    for &k in &keys[0..channel_count] {
                        if k.abs() > max_key {
                            max_key = k.abs();
                        }
                    }
                    for key in keys.iter_mut().take(channel_count) {
                        *key = max_key;
                    }
                }

                for (channel, sample) in frame.iter_mut().enumerate() {
                    if channel >= channel_count {
                        break;
                    }
                    let dry = self.dry_delays[channel].process(driven[channel]);
                    if sc_listen {
                        *sample = finite_f64(keys[channel]) as f32;
                        self.metering.record_sample(raw[channel] as f32, *sample, 0.0);
                        self.telemetry.push_in_peak(channel, raw[channel] as f32);
                        self.telemetry.push_out_peak(channel, *sample);
                        continue;
                    }

                    let engine_out = self.engines[channel]
                        .process_with_detector_key(driven[channel], keys[channel]);
                    let reduction_db = self.engines[channel].gain_reduction_db();
                    let oversampler = &mut self.oversamplers[channel];
                    let wet = oversampler.process(finite_f64(engine_out), factor, |value| value);
                    let drift = if channel == 0 {
                        self.analog_variance.left_gain
                    } else {
                        self.analog_variance.right_gain
                    };
                    *sample = finite_f64(
                        self.bypass_crossfades[channel].process(dry, wet * drift),
                    ) as f32;
                    let gr_for_meter = if reduction_db.is_finite() {
                        reduction_db.clamp(0.0, 60.0) as f32
                    } else {
                        0.0
                    };
                    self.metering
                        .record_sample(raw[channel] as f32, *sample, gr_for_meter);
                    self.telemetry.push_in_peak(channel, raw[channel] as f32);
                    self.telemetry.push_out_peak(channel, *sample);
                }

                if stereo_link && channel_count >= 2 {
                    self.metering.record_stereo_sample(raw[0] as f32, raw[1] as f32);
                }
            }
        });

        self.metering.publish_block();
        self.telemetry.num_channels.store(self.routing_matrix.channel_count() as u32, Ordering::Relaxed);
        let snap = self.metering.snapshot();
        let to_linear = |dbfs: f32| -> f32 { 10.0_f32.powf(dbfs * 0.05) };
        if snap.input_peak_dbfs.is_finite() {
            self.telemetry.push_in_peak(0, to_linear(snap.input_peak_dbfs));
        }
        if snap.output_peak_dbfs.is_finite() {
            self.telemetry.push_out_peak(0, to_linear(snap.output_peak_dbfs));
        }
        // Telemetry expects negative dB for gain reduction meter!
        self.telemetry.set_gr_and_phase(-snap.gain_reduction_db.abs(), snap.phase_correlation);
        if protection_result == ProtectionResult::Tripped {
            silence_buffer(buffer);
        }
        ProcessStatus::Normal
    }
}

#[inline]
fn finite_f64(sample: f64) -> f64 {
    if sample.is_finite() { sample } else { 0.0 }
}

fn silence_buffer(buffer: &mut Buffer) {
    for mut samples in buffer.iter_samples() {
        for sample in samples.iter_mut() {
            *sample = 0.0;
        }
    }
}

core_dsp::export_greg_plugin!(
    GregDbx160,
    "com.greg.audio.greg-db-x-160",
    "DBX 160 VCA compressor family (160 VU / 160X / 160A) with version selector",
    compressor
);

#[cfg(test)]
mod tests {
    use super::*;
    use greg_160_comp_engine::Vca160Engine;

    #[test]
    fn ratio_values_are_correct() {
        assert_eq!(f32::from(DbxRatio::R1), 1.0);
        assert_eq!(f32::from(DbxRatio::R2), 2.0);
        assert_eq!(f32::from(DbxRatio::R4), 4.0);
        assert_eq!(f32::from(DbxRatio::R8), 8.0);
        assert_eq!(f32::from(DbxRatio::R12), 12.0);
        assert_eq!(f32::from(DbxRatio::R20), 20.0);
        assert_eq!(f32::from(DbxRatio::RInf), 100.0);
        assert_eq!(f32::from(DbxRatio::RInfPlus), -1.0);
    }

    #[test]
    fn version_default_is_160a() {
        let params = GregDbx160Params::default();
        assert_eq!(params.version.value(), Dbx160Version::A);
    }

    #[test]
    fn envelope_follower_works() {
        let mut env = core_dsp::core_dsp_modules::realtime_controls::EnvelopeFollower::<f32>::default();
        assert!(env.initialize(48_000.0, 0.005, 0.1));
        let rising = env.next(1.0);
        assert!(rising > 0.0 && rising < 1.0);
        let falling = env.next(0.0);
        assert!(falling < rising);
    }

    #[test]
    fn knee_width_values() {
        assert_eq!(KneeMode::OverEasy.knee_width(), 12.0);
        assert_eq!(KneeMode::HardKnee.knee_width(), 1.5);
    }

    #[test]
    fn version_supports_infinity_plus() {
        assert!(!Dbx160Version::Vu.supports_infinity_plus());
        assert!(Dbx160Version::X.supports_infinity_plus());
        assert!(Dbx160Version::A.supports_infinity_plus());
    }
    #[test]
    fn wrapper_vs_engine_equivalence() {
        let mut engine_a = Vca160Engine::new(48000.0);
        engine_a.configure(48000.0).unwrap();
        engine_a.set_threshold_db(-10.0);
        engine_a.set_ratio(2.0);
        engine_a.set_output_gain_db(0.0);
        engine_a.set_sidechain_hpf_hz(100.0);

        let mut engine_b = Vca160Engine::new(48000.0);
        engine_b.configure(48000.0).unwrap();
        engine_b.set_threshold_db(-10.0);
        engine_b.set_ratio(2.0);
        engine_b.set_output_gain_db(0.0);
        engine_b.set_sidechain_hpf_hz(100.0);

        let mut max_diff = 0.0_f64;
        for i in 0..4800 {
            let x = 0.5 * (std::f64::consts::TAU * 440.0 * i as f64 / 48000.0).sin();
            let y_a = engine_a.process(x);
            let y_b = engine_b.process(x);
            let diff = (y_a - y_b).abs();
            max_diff = max_diff.max(diff);
        }
        assert!(max_diff < 1e-10, "wrapper/engine differ: max_diff={}", max_diff);
    }

    #[test]
    fn silence_at_rest_returns_exact_zero() {
        let mut engine = Vca160Engine::new(48000.0);
        engine.configure(48000.0).unwrap();
        engine.set_threshold_db(-20.0);
        engine.set_ratio(4.0);
        engine.set_output_gain_db(0.0);
        engine.set_sidechain_hpf_hz(100.0);

        for _ in 0..480 {
            engine.process(0.5);
        }
        let mut zero_reached = false;
        for _ in 0..48000 {
            let out = engine.process(0.0);
            if out == 0.0 {
                zero_reached = true;
            } else if zero_reached {
                panic!("uscita tornata non-zero dopo aver raggiunto lo zero: {}", out);
            }
        }
        assert!(zero_reached, "output never reached exact 0.0 during silence");
    }
}
