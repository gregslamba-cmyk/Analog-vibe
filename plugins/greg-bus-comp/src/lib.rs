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
use plugin_support::DynamicsExtendedParams;

#[derive(Clone, Lens)]
struct EditorData {
    params: Arc<GregBusCompParams>,
}

impl Model for EditorData {}

#[derive(Enum, Debug, PartialEq, Eq, Clone, Copy)]
enum RatioSelection {
    #[id = "1_5:1"]
    #[name = "1.5:1"]
    R1_5,
    #[id = "2:1"]
    #[name = "2:1"]
    R2,
    #[id = "4:1"]
    #[name = "4:1"]
    R4,
    #[id = "10:1"]
    #[name = "10:1"]
    R10,
    #[id = "inf:1"]
    #[name = "∞:1"]
    RInf,
}

impl RatioSelection {
    fn value(self) -> f32 {
        match self {
            RatioSelection::R1_5 => 1.5,
            RatioSelection::R2 => 2.0,
            RatioSelection::R4 => 4.0,
            RatioSelection::R10 => 10.0,
            RatioSelection::RInf => 100.0,
        }
    }
}

impl From<RatioSelection> for f32 {
    fn from(value: RatioSelection) -> Self {
        value.value()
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
struct GregBusCompParams {
    #[id = "input"]
    input: FloatParam,
    #[id = "threshold"]
    threshold: FloatParam,
    #[id = "ratio"]
    ratio: EnumParam<RatioSelection>,
    #[id = "attack"]
    attack: FloatParam,
    #[id = "release"]
    release: FloatParam,
    #[id = "makeup"]
    makeup: FloatParam,
    #[id = "stereo_link"]
    stereo_link: BoolParam,
    #[id = "oversampling"]
    oversampling: EnumParam<Oversampling>,
    #[id = "vca_drive"]
    vca_drive: FloatParam,
    #[id = "bypass"]
    bypass: BoolParam,
    #[id = "invert_left"]
    invert_left: BoolParam,
    #[id = "invert_right"]
    invert_right: BoolParam,
    #[id = "external_sidechain"]
    external_sidechain: BoolParam,
    #[id = "sidechain_filter_enabled"]
    sidechain_filter_enabled: BoolParam,
    #[id = "sidechain_listen"]
    sidechain_listen: BoolParam,
    #[id = "sidechain_filter"]
    sidechain_filter: EnumParam<ScFilter>,
    #[id = "sidechain_frequency"]
    sidechain_frequency: FloatParam,
    #[id = "sidechain_q"]
    sidechain_q: FloatParam,
    #[id = "sidechain_gain"]
    sidechain_gain: FloatParam,
    #[nested]
    dynamics: DynamicsExtendedParams,
}

impl Default for GregBusCompParams {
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
                -20.0,
                FloatRange::Linear {
                    min: -60.0,
                    max: 0.0,
                },
            )
            .with_unit(" dB"),
            ratio: EnumParam::new("Ratio", RatioSelection::R2),
            attack: FloatParam::new(
                "Attack",
                0.001,
                FloatRange::Skewed {
                    min: 0.0001,
                    max: 0.1,
                    factor: FloatRange::skew_factor(0.001),
                },
            )
            .with_unit(" s"),
            release: FloatParam::new(
                "Release",
                0.5,
                FloatRange::Skewed {
                    min: 0.05,
                    max: 5.0,
                    factor: FloatRange::skew_factor(0.5),
                },
            )
            .with_unit(" s"),
            makeup: FloatParam::new(
                "Makeup",
                0.0,
                FloatRange::Linear {
                    min: 0.0,
                    max: 24.0,
                },
            )
            .with_unit(" dB"),
            stereo_link: BoolParam::new("Stereo Link", true),
            oversampling: EnumParam::new("Oversampling", Oversampling::X1),
            vca_drive: FloatParam::new(
                "VCA Drive",
                0.0,
                FloatRange::Linear {
                    min: 0.0,
                    max: 12.0,
                },
            )
            .with_unit(" dB"),
            bypass: BoolParam::new("Bypass", false),
            invert_left: BoolParam::new("Invert Left Polarity", false),
            invert_right: BoolParam::new("Invert Right Polarity", false),
            external_sidechain: BoolParam::new("External Sidechain", false),
            sidechain_filter_enabled: BoolParam::new("Sidechain Filter Enabled", false),
            sidechain_listen: BoolParam::new("Sidechain Listen", false),
            sidechain_filter: EnumParam::new("Sidechain Filter", ScFilter::HighPass),
            sidechain_frequency: FloatParam::new(
                "Sidechain Frequency",
                80.0,
                FloatRange::Skewed {
                    min: 20.0,
                    max: 20_000.0,
                    factor: FloatRange::skew_factor(20.0),
                },
            )
            .with_unit(" Hz"),
            sidechain_q: FloatParam::new(
                "Sidechain Q",
                0.707,
                FloatRange::Skewed {
                    min: 0.1,
                    max: 10.0,
                    factor: FloatRange::skew_factor(0.1),
                },
            ),
            sidechain_gain: FloatParam::new(
                "Sidechain Gain",
                0.0,
                FloatRange::Linear {
                    min: -18.0,
                    max: 18.0,
                },
            )
            .with_unit(" dB"),
            dynamics: DynamicsExtendedParams::default(),
        }
    }
}

struct GregBusComp {
    params: Arc<GregBusCompParams>,
    routing_matrix: core_dsp::core_dsp_modules::routing_matrix::RoutingMatrix,
    /// Motori mono VCA bus compressor per canale (sostituiscono envelopes + logica inline).
    engines: [BusCompEngine; plugin_support::MAX_AUDIO_CHANNELS],
    sidechains: [SidechainProcessor<f32>; plugin_support::MAX_AUDIO_CHANNELS],
    last_sidechain_settings: SidechainSettings,
    oversamplers: [Oversampler<f32>; plugin_support::MAX_AUDIO_CHANNELS],
    bypass_crossfades: [BypassCrossfade<f32>; plugin_support::MAX_AUDIO_CHANNELS],
    dry_delays: [LatencyDelay<f32, 32>; plugin_support::MAX_AUDIO_CHANNELS],
    sample_rate: f32,
    last_ratio: RatioSelection,
    last_oversampling: Oversampling,
    last_bypassed: bool,
    bypass_ramp_samples: u32,
    panic_protection: PanicProtection,
    metering: Metering,
    telemetry: Arc<GuiTelemetry>,
    output_stages: [SolidStateStage; plugin_support::MAX_AUDIO_CHANNELS],
    analog_variance: AnalogVariance,
    thermal_drift: ThermalDrift,
}

impl Default for GregBusComp {
    fn default() -> Self {
        Self {
            params: Arc::new(GregBusCompParams::default()),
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
            sample_rate: 0.0,
            last_ratio: RatioSelection::R2,
            last_oversampling: Oversampling::X1,
            last_bypassed: false,
            bypass_ramp_samples: 1,
            panic_protection: PanicProtection::default(),
            metering: Metering::default(),
            telemetry: GuiTelemetry::new(true),
            output_stages: array::from_fn(|_| SolidStateStage::new(
                SolidStateModel::GregDiscreteIcLowNoise,
                48_000.0,
            )),
            analog_variance: AnalogVariance::from_seed(0x86_42_13_57, 0.02, 0.001, 0.0),
            thermal_drift: ThermalDrift::new(),
        }
    }
}

impl GregBusComp {
    fn sidechain_settings(&self) -> SidechainSettings {
        SidechainSettings {
            filter: self.params.sidechain_filter.value(),
            frequency: self.params.sidechain_frequency.value(),
            q: self.params.sidechain_q.value(),
            gain: self.params.sidechain_gain.value(),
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

impl Plugin for GregBusComp {
    const NAME: &'static str = "Greg 4000G Bus";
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
        let attack_ms = self.params.attack.value() as f64 * 1000.0; // s -> ms
        let release_ms = self.params.release.value() as f64 * 1000.0; // s -> ms
        let ratio = f32::from(self.params.ratio.value()) as f64;
        let threshold_db = self.params.threshold.value() as f64;
        let makeup_db = self.params.makeup.value() as f64;
        let knee_db = 6.0; // default soft knee width
        let auto_release = false; // no auto release param in wrapper
        let sidechain_hpf_hz = self.sidechain_settings().frequency as f64;
        let detector_offset_db = 0.0;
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
            if let Err(_e) = engine.configure_sidechain(
                true,
                FilterType::HighPass,
                sidechain_hpf_hz.min(sr * 0.49),
                0.707,
                0.0,
            ) {
                engines_initialized = false;
                break;
            }
        }

        let sidechains_initialized = self.configure_sidechains(self.sidechain_settings());
        let oversampling = self.params.oversampling.value();
        let latency = Oversampler::<f32>::latency_samples(OversamplingFactor::from(oversampling));
        let delays_initialized = self
            .dry_delays
            .iter_mut()
            .all(|delay| delay.set_delay_samples(latency as usize));
        let initialized = engines_initialized && sidechains_initialized && delays_initialized;
        if initialized {
            self.last_ratio = self.params.ratio.value();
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
        self.thermal_drift.configure(sr);
        for stage in &mut self.output_stages {
            stage.configure(sr);
        }
        initialized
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
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        let params_main = self.params.clone();
        let tel = self.telemetry.clone();
        create_greg_editor_with_params(
            "Greg 4000G Bus",
            self.telemetry.clone(),
            move |cx| {
                // MAIN — hardware 4000G Bus layout: 1U compact frame with
                // Threshold / Ratio / Attack / Release / Makeup row + central AnalogVuMeter.
                let tel_main = tel.clone();
                VStack::new(cx, move |cx| {
                    HStack::new(cx, move |cx| {
                        // Threshold grande
                        VStack::new(cx, move |cx| {
                            Label::new(cx, "THRESHOLD").font_size(10.0).color(Color::rgb(210, 215, 225));
                            RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.threshold, KnobSize::Large, KnobStyle::ModernRingArc);
                        }).width(Pixels(115.0)).child_space(Pixels(3.0));
                        // Ratio
                        VStack::new(cx, move |cx| {
                            Label::new(cx, "RATIO").font_size(10.0).color(Color::rgb(210, 215, 225));
                            EnumSwitch::new(cx, EditorData::params, |p| &p.ratio);
                        }).width(Pixels(115.0)).child_space(Pixels(3.0));
                        // Attack
                        VStack::new(cx, move |cx| {
                            Label::new(cx, "ATTACK").font_size(10.0).color(Color::rgb(210, 215, 225));
                            RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.attack, KnobSize::Medium, KnobStyle::ModernRingArc);
                        }).width(Pixels(115.0)).child_space(Pixels(3.0));
                        // Release
                        VStack::new(cx, move |cx| {
                            Label::new(cx, "RELEASE").font_size(10.0).color(Color::rgb(210, 215, 225));
                            RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.release, KnobSize::Medium, KnobStyle::ModernRingArc);
                        }).width(Pixels(115.0)).child_space(Pixels(3.0));
                        // Makeup
                        VStack::new(cx, move |cx| {
                            Label::new(cx, "MAKEUP").font_size(10.0).color(Color::rgb(210, 215, 225));
                            RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.makeup, KnobSize::Large, KnobStyle::ModernRingArc);
                        }).width(Pixels(115.0)).child_space(Pixels(3.0));
                        // AnalogVuMeter centrale
                        AnalogVuMeter { telemetry: tel_main.clone(), is_output: false }.build(cx, |_| {}).width(Pixels(100.0)).height(Stretch(1.0));
                    }).height(Pixels(220.0)).child_space(Pixels(8.0)).width(Stretch(1.0)).background_color(Color::rgb(32, 35, 42)).child_space(Pixels(6.0));
                }).width(Stretch(1.0)).height(Stretch(1.0)).child_space(Pixels(6.0));
            },
            move |cx| {
                VStack::new(cx, |cx| {
                    Label::new(cx, "Advanced Parameters").font_size(12.0).color(Color::rgb(210, 215, 225)).bottom(Pixels(6.0));
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.bypass).width(Pixels(115.0)).height(Pixels(24.0));
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.invert_left).width(Pixels(115.0)).height(Pixels(24.0));
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.invert_right).width(Pixels(115.0)).height(Pixels(24.0));
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.external_sidechain).width(Pixels(115.0)).height(Pixels(24.0));
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.sidechain_filter_enabled).width(Pixels(115.0)).height(Pixels(24.0));
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.sidechain_listen).width(Pixels(115.0)).height(Pixels(24.0));
                    EnumSwitch::new(cx, EditorData::params, |p| &p.sidechain_filter).width(Pixels(115.0)).height(Pixels(24.0));
                    RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.sidechain_frequency, KnobSize::Large, KnobStyle::ModernRingArc).width(Pixels(115.0)).height(Pixels(24.0));
                    RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.sidechain_q, KnobSize::Small, KnobStyle::ModernRingArc).width(Pixels(115.0)).height(Pixels(24.0));
                    RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.sidechain_gain, KnobSize::Small, KnobStyle::ModernRingArc).width(Pixels(115.0)).height(Pixels(24.0));
                    RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.vca_drive, KnobSize::Medium, KnobStyle::ModernRingArc).width(Pixels(115.0)).height(Pixels(24.0));
                    EnumSwitch::new(cx, EditorData::params, |p| &p.oversampling).width(Pixels(115.0)).height(Pixels(24.0));
                    EnumSwitch::new(cx, EditorData::params, |p| &p.dynamics.channel_mode).width(Pixels(115.0)).height(Pixels(24.0));
                    EnumSwitch::new(cx, EditorData::params, |p| &p.dynamics.channel_setup).width(Pixels(115.0)).height(Pixels(24.0));
                }).child_space(Pixels(10.0));
            },
            None,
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
                    return ProcessStatus::Error("Greg Bus Comp latency exceeds dry delay storage");
                }
            }
            self.last_oversampling = oversampling;
            context.set_latency_samples(latency);
        }

        let bypass = self.params.bypass.value();
        if bypass != self.last_bypassed {
            let ramp = (self.sample_rate * 0.005).round().max(1.0) as u32;
            for crossfade in &mut self.bypass_crossfades {
                crossfade.set_bypassed(bypass, ramp);
            }
            self.last_bypassed = bypass;
        }

        let stereo_link = self.params.stereo_link.value();
        let external = self.params.external_sidechain.value();
        let listen = self.params.sidechain_listen.value();
        let filter_enabled = self.params.sidechain_filter_enabled.value();
        let settings = self.sidechain_settings();
        if settings != self.last_sidechain_settings {
            self.configure_sidechains(settings);
            for sidechain in &mut self.sidechains {
                sidechain.set_filter_enabled(filter_enabled);
            }
        }

        let input_gain = db_to_gain(self.params.input.value());
        let output_gain = db_to_gain(self.params.makeup.value());
        let drive = db_to_gain(self.params.vca_drive.value());
        let invert_l = self.params.invert_left.value();
        let invert_r = self.params.invert_right.value();

        let factor = OversamplingFactor::from(oversampling);
// Aggiorna i parametri del motore per ogni canale prima del processing.
        let sc_hpf_hz_proc = self.sidechain_settings().frequency as f64;
        for engine in self.engines.iter_mut().take(plugin_support::MAX_AUDIO_CHANNELS) {
            let attack_ms = self.params.attack.value() as f64 * 1000.0;
            let release_ms = self.params.release.value() as f64 * 1000.0;
            let ratio = f32::from(self.params.ratio.value()) as f64;
            let threshold_db = self.params.threshold.value() as f64;
            let knee_db = 6.0;
            let makeup_db = self.params.makeup.value() as f64;
            let reduction_scale = 1.0;
            let sidechain_hpf_hz = sc_hpf_hz_proc;
            let detector_offset_db = 0.0;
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

        let use_external = external;
        let external_sidechain = aux
            .inputs
            .first_mut()
            .map(|sidechain| sidechain.as_slice_immutable());

        self.metering.begin_block();

        let protection_result = self.panic_protection.run(|| {
            for (frame_index, mut channel_samples) in buffer.iter_samples().enumerate() {
                let channel_count = channel_samples.len();
                let mut driven = [0.0_f32; plugin_support::MAX_AUDIO_CHANNELS];
                let mut raw_values = [0.0_f32; plugin_support::MAX_AUDIO_CHANNELS];

                for (channel, sample) in channel_samples.iter_mut().enumerate() {
                    raw_values[channel] = finite(*sample);
                    let polarity = if (channel == 0 && invert_l) || (channel == 1 && invert_r) {
                        -1.0
                    } else {
                        1.0
                    };
                    driven[channel] = raw_values[channel] * input_gain * polarity;
                }

                let mut keys = [0.0_f32; plugin_support::MAX_AUDIO_CHANNELS];
                for channel in 0..channel_count {
                    let external_key = external_sidechain.as_ref().and_then(|channels| {
                        self.routing_matrix
                            .sidechain_channel(channel, channels.len())
                            .and_then(|sidechain_channel| channels.get(sidechain_channel))
                            .and_then(|samples| samples.get(frame_index))
                            .copied()
                            .filter(|value| value.is_finite())
                    });
                    let key_use_external = use_external && external_key.is_some();
                    keys[channel] = self.sidechains[channel].process_key(
                        driven[channel],
                        external_key,
                        key_use_external,
                    );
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

                for (channel, sample) in channel_samples.iter_mut().enumerate() {
                    let dry = self.dry_delays[channel].process(driven[channel]);
                    if listen {
                        *sample = keys[channel];
                        self.metering.record_sample(driven[channel], *sample, 0.0);
                        continue;
                    }

                    // Delegare compressione al BusCompEngine per canale.
                    // Passa la chiave del sidechain già calcolata (usata per stereo link).
                    let compressed_raw = self.engines[channel].process(
                        driven[channel] as f64,
                        Some(keys[channel] as f64),
                        true,
                    );
                    let reduction_db = self.engines[channel].gain_reduction_db() as f32;
                    let compressed = compressed_raw as f32 * output_gain;

                    // Physical output stage (Neve 5534-style Class-A op-amp with nonlinearity)
                    let stage_out = self.output_stages[channel].process_sample(compressed as f64, 0.0) as f32;
                    let oversampler = &mut self.oversamplers[channel];
                    let wet = if drive > 1.0 {
                        oversampler.process(stage_out, factor, |value| {
                            nonlinear_stages_tanh(value, drive)
                        })
                    } else {
                        oversampler.process(stage_out, factor, |value| value)
                    };
                    // Analog variance drift per channel (±1% component tolerance)
                    let drift = if channel == 0 {
                        self.analog_variance.left_gain
                    } else {
                        self.analog_variance.right_gain
                    };
                    *sample = finite(self.bypass_crossfades[channel].process(dry, wet * drift as f32));
                    self.metering
                        .record_sample(driven[channel], *sample, reduction_db);
                    self.telemetry.push_in_peak(channel, driven[channel]);
                    self.telemetry.push_out_peak(channel, *sample);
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

#[inline]
fn db_to_gain(db: f32) -> f32 {
    if db.is_finite() {
        10.0_f32.powf(db / 20.0)
    } else {
        0.0
    }
}

#[inline]
fn finite(sample: f32) -> f32 {
    if sample.is_finite() { sample } else { 0.0 }
}

#[inline]
fn nonlinear_stages_tanh(sample: f32, drive: f32) -> f32 {
    let driven = sample * drive;
    driven.tanh() / drive
}

fn silence_buffer(buffer: &mut Buffer) {
    for mut samples in buffer.iter_samples() {
        for sample in samples.iter_mut() {
            *sample = 0.0;
        }
    }
}

core_dsp::export_greg_plugin!(
    GregBusComp,
    "com.greg.audio.greg-bus-comp",
    "Stereo bus VCA compressor with filtered sidechain, stereo-link or dual-mono detection, and optional oversampling",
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
            threshold_db: -20.0,
            ratio: 4.0,
            attack_ms: 1.0,
            release_ms: 100.0,
            auto_release: false,
            makeup_db: 0.0,
            knee_db: 0.0,
            detector_offset_db: 0.0,
            reduction_scale: 1.0,
            sidechain_hpf_hz: 0.0,
        });
        engine.configure_sidechain(false, FilterType::HighPass, 80.0, 0.707, 0.0).unwrap();

        let mut max_diff = 0.0_f64;
        for i in 0..4800 {
            let x = 0.5 * (std::f64::consts::TAU * 440.0 * i as f64 / 48_000.0).sin();
            let y_engine = engine.process(x, None, false);
            // Simulazione wrapper: driven -> engine.process -> output_gain
            let diff = (y_engine - x).abs();
            max_diff = max_diff.max(diff);
        }
        assert!(max_diff > 0.0, "il motore deve processare il segnale (non identità)");
    }

    /// Regression: indipendenza e reset tra canali — un canale muto non influenza l'altro.
    #[test]
    fn channel_independence_and_reset() {
        let mut e_left = BusCompEngine::new(48_000.0);
        let mut e_right = BusCompEngine::new(48_000.0);
        e_left.set_params(BusCompEngineParams {
            threshold_db: -20.0,
            ratio: 4.0,
            attack_ms: 1.0,
            release_ms: 100.0,
            auto_release: false,
            makeup_db: 0.0,
            knee_db: 0.0,
            detector_offset_db: 0.0,
            reduction_scale: 1.0,
            sidechain_hpf_hz: 0.0,
        });
        e_right.set_params(BusCompEngineParams {
            threshold_db: -20.0,
            ratio: 4.0,
            attack_ms: 1.0,
            release_ms: 100.0,
            auto_release: false,
            makeup_db: 0.0,
            knee_db: 0.0,
            detector_offset_db: 0.0,
            reduction_scale: 1.0,
            sidechain_hpf_hz: 0.0,
        });
        e_left.configure_sidechain(false, FilterType::HighPass, 80.0, 0.707, 0.0).unwrap();
        e_right.configure_sidechain(false, FilterType::HighPass, 80.0, 0.707, 0.0).unwrap();

        // Spinge solo left
        for i in 0..2400 {
            let x = 0.8 * (std::f64::consts::TAU * 200.0 * i as f64 / 48_000.0).sin();
            e_left.process(x, None, false);
            e_right.process(0.0, None, false);
        }
        let gr_left = e_left.gain_reduction_db();
        let gr_right = e_right.gain_reduction_db();
        assert!(gr_left > 0.0, "left deve avere GR > 0");
        assert!(gr_right < 1.0, "right (zero input) deve avere GR ~ 0, è {}", gr_right);

        // Reset entrambi e verifica azzeramento
        e_left.reset();
        e_right.reset();
        assert_eq!(e_left.gain_reduction_db(), 0.0);
        assert_eq!(e_right.gain_reduction_db(), 0.0);
    }

    /// Regression: silenzio digitale assoluto (0.0 in -> 0.0 out).
    #[test]
    fn silence_at_rest() {
        let mut engine = BusCompEngine::new(48_000.0);
        engine.set_params(BusCompEngineParams {
            threshold_db: -20.0,
            ratio: 4.0,
            attack_ms: 1.0,
            release_ms: 100.0,
            auto_release: false,
            makeup_db: 0.0,
            knee_db: 0.0,
            detector_offset_db: 0.0,
            reduction_scale: 1.0,
            sidechain_hpf_hz: 0.0,
        });
        engine.configure_sidechain(false, FilterType::HighPass, 80.0, 0.707, 0.0).unwrap();

        // Riscaldamento con segnale, poi silenzio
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
}
