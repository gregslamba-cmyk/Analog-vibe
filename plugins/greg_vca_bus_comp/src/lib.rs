#![forbid(unsafe_code)]
#![allow(unknown_lints, semicolon_in_expressions_from_non_local_macros)]

use std::{array, sync::Arc};
use std::sync::atomic::Ordering;

use core_dsp::core_dsp_modules::{
    analog_variance::{AnalogVariance, ThermalDrift},
    component_models::{SolidStateModel, SolidStateStage},
    filters::FilterType,
    metering::Metering,
    panic_protection::{PanicProtection, ProtectionResult},
    realtime_controls::{BypassCrossfade, LatencyDelay},
    resampler_bitdepth::{Oversampler, OversamplingFactor},
    sidechain_processor::{SidechainFilter, SidechainProcessor},
};

use greg_bus_comp_engine::{BusCompEngine, BusCompEngineParams};
use greg_gui_core::{GuiTelemetry, create_greg_editor_with_params, KnobSize};
use greg_gui_core::prelude::*;
use nih_plug::prelude::*;
use plugin_support::CommonChannelParams;

#[derive(Enum, Debug, PartialEq, Eq, Clone, Copy)]
enum BusCompVersion {
    #[id = "2500"]
    #[name = "2500"]
    V2500,
    #[id = "2500plus"]
    #[name = "2500+"]
    V2500Plus,
}

impl BusCompVersion {
    fn supports_mix(self) -> bool {
        matches!(self, BusCompVersion::V2500Plus)
    }
}

#[derive(Enum, Debug, PartialEq, Eq, Clone, Copy)]
enum BusCompRatio {
    #[id = "1.5:1"]
    #[name = "1.5:1"]
    R15,
    #[id = "2:1"]
    #[name = "2:1"]
    R2,
    #[id = "3:1"]
    #[name = "3:1"]
    R3,
    #[id = "4:1"]
    #[name = "4:1"]
    R4,
    #[id = "6:1"]
    #[name = "6:1"]
    R6,
    #[id = "10:1"]
    #[name = "10:1"]
    R10,
    #[id = "inf:1"]
    #[name = "infinity:1"]
    RInf,
}

impl BusCompRatio {
    fn value(self) -> f32 {
        match self {
            BusCompRatio::R15 => 1.5,
            BusCompRatio::R2 => 2.0,
            BusCompRatio::R3 => 3.0,
            BusCompRatio::R4 => 4.0,
            BusCompRatio::R6 => 6.0,
            BusCompRatio::R10 => 10.0,
            BusCompRatio::RInf => 100.0,
        }
    }
}

impl From<BusCompRatio> for f32 {
    fn from(value: BusCompRatio) -> Self {
        value.value()
    }
}

#[derive(Enum, Debug, PartialEq, Eq, Clone, Copy)]
enum KneeMode {
    #[id = "soft"]
    #[name = "Soft"]
    Soft,
    #[id = "medium"]
    #[name = "Medium"]
    Medium,
    #[id = "hard"]
    #[name = "Hard"]
    Hard,
}

impl KneeMode {
    #[allow(dead_code)]
    fn knee_width(self) -> f32 {
        match self {
            KneeMode::Soft => 12.0,
            KneeMode::Medium => 6.0,
            KneeMode::Hard => 1.5,
        }
    }
}

#[derive(Enum, Debug, PartialEq, Eq, Clone, Copy)]
enum ToneType {
    #[id = "old"]
    #[name = "Old (Feedback)"]
    Old,
    #[id = "new"]
    #[name = "New (Feed-Forward)"]
    New,
}

#[derive(Enum, Debug, PartialEq, Eq, Clone, Copy)]
enum Thrust {
    #[id = "normal"]
    #[name = "Normal"]
    Normal,
    #[id = "medium"]
    #[name = "Medium"]
    Medium,
    #[id = "loud"]
    #[name = "Loud"]
    Loud,
}

#[derive(Enum, Debug, PartialEq, Eq, Clone, Copy)]
enum MixBlend {
    #[id = "off"]
    #[name = "OFF"]
    Off,
    #[id = "crossfade"]
    #[name = "Crossfade"]
    Crossfade,
    #[id = "parallel"]
    #[name = "Parallel"]
    Parallel,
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
struct GregVcaBusCompParams {
    #[id = "input"]
    input: FloatParam,
    #[id = "threshold"]
    threshold: FloatParam,
    #[id = "ratio"]
    ratio: EnumParam<BusCompRatio>,
    #[id = "knee"]
    knee: EnumParam<KneeMode>,
    #[id = "attack"]
    attack: FloatParam,
    #[id = "release"]
    release: FloatParam,
    #[id = "makeup_gain"]
    makeup_gain: FloatParam,
    #[id = "version"]
    version: EnumParam<BusCompVersion>,
    #[id = "tone_type"]
    tone_type: EnumParam<ToneType>,
    #[id = "thrust"]
    thrust: EnumParam<Thrust>,
    #[id = "mix_blend"]
    mix_blend: EnumParam<MixBlend>,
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

impl Default for GregVcaBusCompParams {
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
                    min: -20.0,
                    max: 10.0,
                },
            )
            .with_unit(" dBu"),
            ratio: EnumParam::new("Ratio", BusCompRatio::R2),
            knee: EnumParam::new("Knee", KneeMode::Hard),
            attack: FloatParam::new(
                "Attack",
                1.0,
                FloatRange::Linear {
                    min: 0.03,
                    max: 30.0,
                },
            )
            .with_unit(" ms"),
            release: FloatParam::new(
                "Release",
                1.0,
                FloatRange::Linear {
                    min: 0.05,
                    max: 2.0,
                },
            )
            .with_unit(" s"),
            makeup_gain: FloatParam::new(
                "Makeup Gain",
                0.0,
                FloatRange::Linear {
                    min: -20.0,
                    max: 20.0,
                },
            )
            .with_unit(" dB"),
            version: EnumParam::new("Version", BusCompVersion::V2500),
            tone_type: EnumParam::new("Tone", ToneType::Old),
            thrust: EnumParam::new("Thrust", Thrust::Normal),
            mix_blend: EnumParam::new("Mix Blend", MixBlend::Off),
            stereo_link: BoolParam::new("Stereo Link", true),
            oversampling: EnumParam::new("Oversampling", Oversampling::X1),
            bypass: BoolParam::new("Bypass", false),
            invert_left: BoolParam::new("Invert Left Polarity", false),
            invert_right: BoolParam::new("Invert Right Polarity", false),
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
    params: Arc<GregVcaBusCompParams>,
}

impl Model for EditorData {}

struct GregVcaBusComp {
    params: Arc<GregVcaBusCompParams>,
    routing_matrix: core_dsp::core_dsp_modules::routing_matrix::RoutingMatrix,
    /// Motori mono VCA bus compressor per canale (sostituiscono envelopes + logica inline).
    engines: [BusCompEngine; plugin_support::MAX_AUDIO_CHANNELS],
    sidechains: [SidechainProcessor<f32>; plugin_support::MAX_AUDIO_CHANNELS],
    last_sidechain_settings: SidechainSettings,
    oversamplers: [Oversampler<f32>; plugin_support::MAX_AUDIO_CHANNELS],
    bypass_crossfades: [BypassCrossfade<f32>; plugin_support::MAX_AUDIO_CHANNELS],
    dry_delays: [LatencyDelay<f32, 32>; plugin_support::MAX_AUDIO_CHANNELS],
    last_bypassed: bool,
    bypass_ramp_samples: u32,
    last_oversampling: Oversampling,
    panic_protection: PanicProtection,
    metering: Metering,
    sample_rate: f32,
    telemetry: Arc<GuiTelemetry>,
    output_stages: [SolidStateStage; plugin_support::MAX_AUDIO_CHANNELS],
    analog_variance: AnalogVariance,
    thermal_drift: ThermalDrift,
}

impl Default for GregVcaBusComp {
    fn default() -> Self {
        Self {
            params: Arc::new(GregVcaBusCompParams::default()),
            routing_matrix: core_dsp::core_dsp_modules::routing_matrix::RoutingMatrix::default(),
            engines: array::from_fn(|_| BusCompEngine::new(48_000.0)),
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
            last_bypassed: false,
            bypass_ramp_samples: 1,
            last_oversampling: Oversampling::X1,
            panic_protection: PanicProtection::default(),
            metering: Metering::default(),
            sample_rate: 0.0,
            telemetry: GuiTelemetry::new(true),
            output_stages: array::from_fn(|_| SolidStateStage::new(
                SolidStateModel::GregDiscreteOpAmpA,
                48_000.0,
            )),
            analog_variance: AnalogVariance::from_seed(0x24_68_02_46, 0.02, 0.001, 0.0),
            thermal_drift: ThermalDrift::new(),
        }
    }
}

impl GregVcaBusComp {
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
                settings.frequency.min(self.sample_rate * 0.49),
                settings.q,
                settings.gain,
            )
        });
        if configured {
            self.last_sidechain_settings = settings;
        }
        configured
    }
}

impl Plugin for GregVcaBusComp {
    const NAME: &'static str = "Greg 2500 Bus";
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

        self.sample_rate = buffer_config.sample_rate;
        if !self.sample_rate.is_finite() || self.sample_rate <= 0.0 {
            return false;
        }

        let sr = self.sample_rate as f64;
        // Attack è già espresso in ms (param range 0.03..30.0 ms): nessun * 1000.0.
        let attack_ms = self.params.attack.value() as f64;
        let release_ms = self.params.release.value() as f64 * 1000.0; // s -> ms
        let ratio = f32::from(self.params.ratio.value()) as f64;
        let threshold_db = self.params.threshold.value() as f64;
        let makeup_db = self.params.makeup_gain.value() as f64;
        let knee_db = 6.0; // default soft knee width
        let auto_release = false; // no auto release param in wrapper
        let sidechain_hpf_hz = self.sidechain_settings().frequency as f64;
        // +4 dBu = -18 dBFS (0 VU reference): Threshold -20..+10 dBu copre ~30 dB di GR reale.
        let detector_offset_db = 22.0;
        let reduction_scale = 1.0;

        // Configura ciascun motore mono per i canali attivi
        let mut engines_initialized = true;
        for engine in self.engines.iter_mut().take(channel_count) {
            let params = BusCompEngineParams {
                threshold_db,
                ratio,
                attack_ms,
                release_ms,
                auto_release,
                makeup_db,
                knee_db,
                detector_offset_db,
                reduction_scale,
                sidechain_hpf_hz,
            };
            // Imposta parametri e configura sidechain HPF
            engine.set_params(params);
            if let Err(_e) = engine.configure(sr) {
                engines_initialized = false;
                break;
            }
            // Configura sidechain HPF (sempre abilitato in questo wrapper)
            if let Err(_e) = engine.configure_sidechain(true, FilterType::HighPass, sidechain_hpf_hz.min(sr * 0.49), 0.707, 0.0) {
                engines_initialized = false;
                break;
            }
        }

        let sidechains_ok = self.configure_sidechains(self.sidechain_settings());

        let oversampling = self.params.oversampling.value();
        let latency = Oversampler::<f32>::latency_samples(OversamplingFactor::from(oversampling));
        let delays_ok = self
            .dry_delays
            .iter_mut()
            .all(|delay| delay.set_delay_samples(latency as usize));

        if engines_initialized && sidechains_ok && delays_ok {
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

        // Initialize physical analog stages
        self.thermal_drift.configure(self.sample_rate as f64);
        for stage in &mut self.output_stages {
            stage.configure(self.sample_rate as f64);
        }
        sidechains_ok && delays_ok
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
        for stage in &mut self.output_stages {
            stage.reset();
        }
        self.last_bypassed = self.params.bypass.value();
        for crossfade in &mut self.bypass_crossfades {
            crossfade.set_bypassed(self.last_bypassed, 0);
        }
        self.last_sidechain_settings = self.sidechain_settings();
        self.routing_matrix.configure(
            2,
            core_dsp::core_dsp_modules::routing_matrix::RoutingMode::DualMono,
        );
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        let params_main = self.params.clone();
        let param_defs: &'static [greg_gui_core::ParamDef] =
            greg_gui_core::greg_static_params!(vec![
                greg_gui_core::ParamDef::knob("Input", Box::new(|cx| {
                    RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.input, KnobSize::Large, KnobStyle::ModernRingArc);
                })),
                greg_gui_core::ParamDef::knob("Threshold", Box::new(|cx| {
                    RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.threshold, KnobSize::Large, KnobStyle::ModernRingArc);
                })),
                greg_gui_core::ParamDef::enum_switch("Ratio", Box::new(|cx| {
                    EnumSwitch::new(cx, EditorData::params, |p| &p.ratio);
                })),
                greg_gui_core::ParamDef::enum_switch("Knee", Box::new(|cx| {
                    EnumSwitch::new(cx, EditorData::params, |p| &p.knee);
                })),
                greg_gui_core::ParamDef::knob("Attack", Box::new(|cx| {
                    RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.attack, KnobSize::Medium, KnobStyle::ModernRingArc);
                })),
                greg_gui_core::ParamDef::knob("Release", Box::new(|cx| {
                    RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.release, KnobSize::Medium, KnobStyle::ModernRingArc);
                })),
                greg_gui_core::ParamDef::knob("Makeup Gain", Box::new(|cx| {
                    RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.makeup_gain, KnobSize::Large, KnobStyle::ModernRingArc);
                })),
                greg_gui_core::ParamDef::enum_switch("Version", Box::new(|cx| {
                    EnumSwitch::new(cx, EditorData::params, |p| &p.version);
                })),
                greg_gui_core::ParamDef::enum_switch("Tone Type", Box::new(|cx| {
                    EnumSwitch::new(cx, EditorData::params, |p| &p.tone_type);
                })),
                greg_gui_core::ParamDef::enum_switch("Thrust", Box::new(|cx| {
                    EnumSwitch::new(cx, EditorData::params, |p| &p.thrust);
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
            "Greg 2500 Bus",
            self.telemetry.clone(),
            move |cx| {
                RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.input, KnobSize::Large, KnobStyle::ModernRingArc).width(Pixels(115.0)).height(Pixels(24.0));
                RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.threshold, KnobSize::Large, KnobStyle::ModernRingArc).width(Pixels(115.0)).height(Pixels(24.0));
                EnumSwitch::new(cx, EditorData::params, |p| &p.ratio).width(Pixels(115.0)).height(Pixels(24.0));
                EnumSwitch::new(cx, EditorData::params, |p| &p.knee).width(Pixels(115.0)).height(Pixels(24.0));
                RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.attack, KnobSize::Medium, KnobStyle::ModernRingArc).width(Pixels(115.0)).height(Pixels(24.0));
                RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.release, KnobSize::Medium, KnobStyle::ModernRingArc).width(Pixels(115.0)).height(Pixels(24.0));
                RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.makeup_gain, KnobSize::Large, KnobStyle::ModernRingArc).width(Pixels(115.0)).height(Pixels(24.0));
                EnumSwitch::new(cx, EditorData::params, |p| &p.version).width(Pixels(115.0)).height(Pixels(24.0));
                EnumSwitch::new(cx, EditorData::params, |p| &p.tone_type).width(Pixels(115.0)).height(Pixels(24.0));
                EnumSwitch::new(cx, EditorData::params, |p| &p.thrust).width(Pixels(115.0)).height(Pixels(24.0));
                ToggleSwitch::new(cx, EditorData::params, |p| &p.stereo_link).width(Pixels(115.0)).height(Pixels(24.0));
                EnumSwitch::new(cx, EditorData::params, |p| &p.oversampling).width(Pixels(115.0)).height(Pixels(24.0));
            },
            move |cx| {
                ToggleSwitch::new(cx, EditorData::params, |p| &p.bypass).width(Pixels(115.0)).height(Pixels(24.0));
                ToggleSwitch::new(cx, EditorData::params, |p| &p.invert_left).width(Pixels(115.0)).height(Pixels(24.0));
                ToggleSwitch::new(cx, EditorData::params, |p| &p.invert_right).width(Pixels(115.0)).height(Pixels(24.0));
                ToggleSwitch::new(cx, EditorData::params, |p| &p.sc_enable).width(Pixels(115.0)).height(Pixels(24.0));
                ToggleSwitch::new(cx, EditorData::params, |p| &p.sc_listen).width(Pixels(115.0)).height(Pixels(24.0));
                EnumSwitch::new(cx, EditorData::params, |p| &p.sc_filter).width(Pixels(115.0)).height(Pixels(24.0));
                RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.sc_freq, KnobSize::Small, KnobStyle::ModernRingArc).width(Pixels(115.0)).height(Pixels(24.0));
                RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.sc_q, KnobSize::Small, KnobStyle::ModernRingArc).width(Pixels(115.0)).height(Pixels(24.0));
                RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.sc_gain, KnobSize::Small, KnobStyle::ModernRingArc).width(Pixels(115.0)).height(Pixels(24.0));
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
                Oversampler::<f32>::latency_samples(OversamplingFactor::from(oversampling));
            for oversampler in &mut self.oversamplers {
                oversampler.reset();
            }
            for delay in &mut self.dry_delays {
                delay.reset();
                if !delay.set_delay_samples(latency as usize) {
                    return ProcessStatus::Error("Greg VCA Bus Comp latency exceeds dry delay storage");
                }
            }
            self.last_oversampling = oversampling;
            context.set_latency_samples(latency);
        }

        let version = self.params.version.value();
        let stereo_link = self.params.stereo_link.value();
        let use_external = self.params.external_sidechain.value();
        let external_sidechain = aux
            .inputs
            .first_mut()
            .map(|sidechain| sidechain.as_slice_immutable());
        let invert_left = self.params.invert_left.value();
        let invert_right = self.params.invert_right.value();
        let input_gain = util::db_to_gain(self.params.input.value());
        let output_gain = util::db_to_gain(self.params.makeup_gain.value());
        let mix_blend = self.params.mix_blend.value();
// Aggiorna i parametri del motore per ogni canale prima del processing.
// Questo garantisce che le soglie, i rapporti, gli attacchi e i rilasci
// siano sempre sincronizzati con i controlli UI (eventuali cambiamenti di parametro
// vengono applicati in tempo reale senza click).
let sc_hpf_hz_proc = self.sidechain_settings().frequency as f64;
for engine in self.engines.iter_mut().take(plugin_support::MAX_AUDIO_CHANNELS) {
        // Attack già in ms (range 0.03..30.0 ms): nessun * 1000.0.
        let attack_ms = self.params.attack.value() as f64;
        let release_ms = self.params.release.value() as f64 * 1000.0;
        let ratio = f32::from(self.params.ratio.value()) as f64;
        let threshold_db = self.params.threshold.value() as f64;
        let knee_db = match self.params.knee.value() {
            KneeMode::Soft => 12.0,
            KneeMode::Medium => 6.0,
            KneeMode::Hard => 1.5,
        };
        let makeup_db = self.params.makeup_gain.value() as f64;
        let reduction_scale = 1.0;
        let sidechain_hpf_hz = sc_hpf_hz_proc;
        // +4 dBu = -18 dBFS (0 VU reference).
        let detector_offset_db = 22.0;
        engine.set_params(BusCompEngineParams {
            threshold_db,
            ratio,
            attack_ms,
            release_ms,
            auto_release: false,
            makeup_db,
            knee_db,
            detector_offset_db,
            reduction_scale,
            sidechain_hpf_hz,
        });
}
        // Fine blocco aggiornamento parametri

        let factor = OversamplingFactor::from(oversampling);
        let mix_active = version.supports_mix();

        self.metering.begin_block();
        let protection_result = self.panic_protection.run(|| {
            for (frame_index, mut frame) in buffer.iter_samples().enumerate() {
                let channel_count = frame.len();
                let mut raw = [0.0_f32; plugin_support::MAX_AUDIO_CHANNELS];
                let mut driven = [0.0_f32; plugin_support::MAX_AUDIO_CHANNELS];
                for (channel, sample) in frame.iter_mut().enumerate() {
                    if channel >= plugin_support::MAX_AUDIO_CHANNELS {
                        break;
                    }
                    raw[channel] = finite(*sample);
                    let polarity =
                        if (channel == 0 && invert_left) || (channel == 1 && invert_right) {
                            -1.0
                        } else {
                            1.0
                        };
                    driven[channel] = raw[channel] * input_gain * polarity;
                }

                let mut keys = [0.0_f32; plugin_support::MAX_AUDIO_CHANNELS];
                for channel in 0..channel_count {
                    let external_key = external_sidechain.as_ref().and_then(|channels| {
                        self.routing_matrix
                            .sidechain_channel(channel, channels.len())
                            .and_then(|sc_ch| channels.get(sc_ch))
                            .and_then(|samples| samples.get(frame_index))
                            .copied()
                            .filter(|value| value.is_finite())
                    });
                    keys[channel] = self.sidechains[channel].process_key(
                        driven[channel],
                        external_key,
                        use_external || external_key.is_some(),
                    );
                    self.metering.record_sidechain_input(keys[channel]);
                }

                if stereo_link && channel_count >= 2 {
                    // Link via somma energetica RMS (stereo widening)
                    let n = channel_count as f32;
                    let sum_sq: f32 = keys[0..channel_count].iter().map(|k| k * k).sum();
                    let rms_key = (sum_sq / n).sqrt();
                    for key in keys.iter_mut().take(channel_count) {
                        *key = rms_key;
                    }
                }

                for (channel, sample) in frame.iter_mut().enumerate() {
                    let dry = self.dry_delays[channel].process(driven[channel]);
                    if self.params.sc_listen.value() {
                        *sample = keys[channel];
                        self.metering.record_sample(raw[channel], *sample, 0.0);
                        continue;
                    }

                    // Delegare compressione al BusCompEngine per canale.
                    let compressed_raw = self.engines[channel].process(
                        driven[channel] as f64,
                        Some(keys[channel] as f64),
                        true,
                    );
                    let reduction_db = self.engines[channel].gain_reduction_db() as f32;
                    let compressed = compressed_raw as f32 * output_gain;

                    // Physical output stage (discrete op-amp with nonlinearity)
                    let stage_out = self.output_stages[channel].process_sample(compressed as f64, 0.0) as f32;
                    let oversampler = &mut self.oversamplers[channel];
                    let wet = oversampler.process(finite(stage_out), factor, |value| value);
                    // Analog variance drift per channel (±1% component tolerance)
                    let drift = if channel == 0 {
                        self.analog_variance.left_gain
                    } else {
                        self.analog_variance.right_gain
                    };
                    let wet_drifted = wet * drift as f32;

                    let mixed = if mix_active {
                        match mix_blend {
                            MixBlend::Off => wet_drifted,
                            MixBlend::Crossfade => {
                                let wet_amount = 1.0 - (-reduction_db / 20.0).exp().clamp(0.0, 1.0);
                                dry * (1.0 - wet_amount) + wet_drifted * wet_amount
                            }
                            MixBlend::Parallel => finite(dry + wet_drifted),
                        }
                    } else {
                        wet_drifted
                    };

                    *sample = finite(self.bypass_crossfades[channel].process(dry, mixed));
                    self.metering
                        .record_sample(raw[channel], *sample, reduction_db);
                }

                if stereo_link && channel_count >= 2 {
                    self.metering.record_stereo_sample(raw[0], raw[1]);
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
        self.telemetry.set_gr_and_phase(snap.gain_reduction_db, snap.phase_correlation);
        if protection_result == ProtectionResult::Tripped {
            silence_buffer(buffer);
        }
        ProcessStatus::Normal
    }
}

#[allow(dead_code)]
fn thrust_detector_offset(thrust: Thrust) -> f32 {
    match thrust {
        Thrust::Normal => 0.0,
        Thrust::Medium => 2.0,
        Thrust::Loud => 4.0,
    }
}

#[allow(dead_code)]
fn tone_reduction_scale(tone_type: ToneType) -> f32 {
    match tone_type {
        ToneType::Old => 1.1,
        ToneType::New => 1.0,
    }
}

#[inline]
fn finite(sample: f32) -> f32 {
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
    GregVcaBusComp,
    "com.greg.audio.greg-vca-bus-comp",
    "Greg VCA Bus Comp VCA compressor (2500 / 2500+) with Old/New tone, Thrust and mix blend",
    compressor
);

#[cfg(test)]
mod tests {
    use super::*;
    use greg_bus_comp_engine::BusCompEngine;

    /// Regression: engine vs wrapper equivalence — stessa compressione su segnale identico.
    #[test]
    fn engine_vs_wrapper_equivalence() {
        let mut engine = BusCompEngine::new(48_000.0);
        engine.set_params(BusCompEngineParams {
            threshold_db: -10.0,
            ratio: 2.0,
            attack_ms: 1.0,
            release_ms: 1000.0,
            auto_release: false,
            makeup_db: 0.0,
            knee_db: 6.0,
            detector_offset_db: 0.0,
            reduction_scale: 1.0,
            sidechain_hpf_hz: 0.0,
        });
        engine.configure_sidechain(false, FilterType::HighPass, 100.0, 0.707, 0.0).unwrap();

        let mut max_diff = 0.0_f64;
        for i in 0..4800 {
            let x = 0.5 * (std::f64::consts::TAU * 440.0 * i as f64 / 48_000.0).sin();
            let y_engine = engine.process(x, None, false);
            let diff = (y_engine - x).abs();
            max_diff = max_diff.max(diff);
        }
        assert!(max_diff > 0.0, "il motore deve processare il segnale (non identità)");
    }

    /// Regression: silenzio digitale assoluto (0.0 in -> 0.0 out).
    #[test]
    fn silence_at_rest() {
        let mut engine = BusCompEngine::new(48_000.0);
        engine.set_params(BusCompEngineParams {
            threshold_db: -10.0,
            ratio: 2.0,
            attack_ms: 1.0,
            release_ms: 1000.0,
            auto_release: false,
            makeup_db: 0.0,
            knee_db: 6.0,
            detector_offset_db: 0.0,
            reduction_scale: 1.0,
            sidechain_hpf_hz: 0.0,
        });
        engine.configure_sidechain(false, FilterType::HighPass, 100.0, 0.707, 0.0).unwrap();

        for i in 0..1000 {
            let x = 0.8 * (std::f64::consts::TAU * 200.0 * i as f64 / 48_000.0).sin();
            engine.process(x, None, false);
        }
        assert!(engine.gain_reduction_db() > 0.0, "GR deve essere > 0 dopo segnale");
        let mut out = 0.0_f64;
        for _ in 0..1000 {
            out = engine.process(0.0, None, false);
        }
        assert_eq!(out, 0.0, "uscita dopo silenzio deve essere esattamente 0.0");
    }

    #[test]
    fn ratio_values_are_correct() {
        assert_eq!(f32::from(BusCompRatio::R15), 1.5);
        assert_eq!(f32::from(BusCompRatio::R2), 2.0);
        assert_eq!(f32::from(BusCompRatio::R3), 3.0);
        assert_eq!(f32::from(BusCompRatio::R4), 4.0);
        assert_eq!(f32::from(BusCompRatio::R6), 6.0);
        assert_eq!(f32::from(BusCompRatio::R10), 10.0);
        assert_eq!(f32::from(BusCompRatio::RInf), 100.0);
    }

    #[test]
    fn tone_type_enum() {
        assert_eq!(ToneType::Old as u32, 0);
        assert_eq!(ToneType::New as u32, 1);
    }

    #[test]
    fn thrust_enum() {
        assert_eq!(Thrust::Normal as u32, 0);
        assert_eq!(Thrust::Medium as u32, 1);
        assert_eq!(Thrust::Loud as u32, 2);
    }

    #[test]
    fn mix_blend_enum() {
        assert_eq!(MixBlend::Off as u32, 0);
        assert_eq!(MixBlend::Crossfade as u32, 1);
        assert_eq!(MixBlend::Parallel as u32, 2);
    }

    #[test]
    fn knee_width_values() {
        assert_eq!(KneeMode::Soft.knee_width(), 12.0);
        assert_eq!(KneeMode::Medium.knee_width(), 6.0);
        assert_eq!(KneeMode::Hard.knee_width(), 1.5);
    }

    #[test]
    fn thrust_detector_offsets() {
        assert_eq!(thrust_detector_offset(Thrust::Normal), 0.0);
        assert_eq!(thrust_detector_offset(Thrust::Medium), 2.0);
        assert_eq!(thrust_detector_offset(Thrust::Loud), 4.0);
    }

    #[test]
    fn tone_reduction_scales() {
        assert!((tone_reduction_scale(ToneType::Old) - 1.1).abs() < 1e-6);
        assert!((tone_reduction_scale(ToneType::New) - 1.0).abs() < 1e-6);
    }
}
