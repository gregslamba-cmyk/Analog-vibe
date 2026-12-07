#![forbid(unsafe_code)]
#![allow(unknown_lints, semicolon_in_expressions_from_non_local_macros)]

use std::{array, sync::Arc};
use std::sync::atomic::Ordering;

use core_dsp::core_dsp_modules::{
    analog_variance::AnalogVariance,
    component_models::{create_transformer, TubeModel, TubeStage, TransformerModel},
    metering::Metering,
    nonlinear_stages::{AcCoupling, DynamicMirrorPreEmphasis, tube_saturate},
    opto_compressor::{OptoMode},
    panic_protection::{PanicProtection, ProtectionResult},
    psu_sag::PsuSag,
    realtime_controls::{BypassCrossfade, LatencyDelay},
    resampler_bitdepth::{Oversampler, OversamplingFactor},
    routing_matrix::{ChannelFormat, TrackSpec},
    sidechain_processor::SidechainFilter,
    transformer_hysteresis::TransformerHysteresis,
};
use greg_a2a_engine::{A2aEngine, A2aEngineParams, RevMode};
use nih_plug_vizia::vizia::prelude::*;
use greg_gui_core::{GuiTelemetry, create_greg_editor_with_params, KnobSize};
use greg_gui_core::prelude::*;
use nih_plug::prelude::*;
use plugin_support::DynamicsExtendedParams;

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
    frequency: f64,
    q: f64,
    gain: f64,
}

#[derive(Enum, Debug, PartialEq, Eq, Clone, Copy)]
enum Mode {
    #[id = "compress"]
    #[name = "Compress"]
    Compress,
    #[id = "limit"]
    #[name = "Limit"]
    Limit,
}

#[derive(Enum, Debug, PartialEq, Eq, Clone, Copy)]
enum T4Cell {
    #[id = "silverface"]
    #[name = "Silverface"]
    Silverface,
    #[id = "vintage"]
    #[name = "Vintage"]
    Vintage,
}

impl From<T4Cell> for RevMode {
    fn from(value: T4Cell) -> Self {
        match value {
            T4Cell::Silverface => RevMode::Silverface,
            T4Cell::Vintage => RevMode::Vintage,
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

struct GregA2a {
    params: Arc<GregA2aParams>,
    routing_matrix: core_dsp::core_dsp_modules::routing_matrix::RoutingMatrix,
    engines: [A2aEngine; plugin_support::MAX_AUDIO_CHANNELS],
    input_transformers: [TransformerHysteresis; plugin_support::MAX_AUDIO_CHANNELS],
    tube_stages_ecc83: [Option<TubeStage>; plugin_support::MAX_AUDIO_CHANNELS],
    tube_stages_ecc81: [Option<TubeStage>; plugin_support::MAX_AUDIO_CHANNELS],
    output_transformers: [TransformerHysteresis; plugin_support::MAX_AUDIO_CHANNELS],
    oversamplers: [Oversampler<f64>; plugin_support::MAX_AUDIO_CHANNELS],
    bypass_crossfades: [BypassCrossfade<f64>; plugin_support::MAX_AUDIO_CHANNELS],
    dry_delays: [LatencyDelay<f64, 32>; plugin_support::MAX_AUDIO_CHANNELS],
    power_sags: [PsuSag<f64>; plugin_support::MAX_AUDIO_CHANNELS],
    transformers: [TransformerHysteresis; plugin_support::MAX_AUDIO_CHANNELS],
    ac_couplings: [AcCoupling; plugin_support::MAX_AUDIO_CHANNELS],
    pre_emphases: [DynamicMirrorPreEmphasis; plugin_support::MAX_AUDIO_CHANNELS],
    analog_variance: AnalogVariance,
    last_sidechain_settings: SidechainSettings,
    sample_rate: f64,
    last_oversampling: Oversampling,
    last_bypassed: bool,
    bypass_ramp_samples: u32,
    panic_protection: PanicProtection,
    metering: Metering,
    telemetry: Arc<GuiTelemetry>,
}

#[derive(Params)]
struct GregA2aParams {
    #[id = "peak_reduction"]
    peak_reduction: FloatParam,
    #[id = "threshold_db"]
    threshold_db: FloatParam,
    #[id = "gain"]
    gain: FloatParam,
    #[id = "mode"]
    mode: EnumParam<Mode>,
    #[id = "t4_cell"]
    t4_cell: EnumParam<T4Cell>,
    #[id = "tube_drive"]
    tube_drive: FloatParam,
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
    #[id = "analog_drift"]
    analog_drift: FloatParam,
    #[id = "stereo_link"]
    stereo_link: BoolParam,
    #[nested]
    dynamics: DynamicsExtendedParams,
}

impl Default for GregA2aParams {
    fn default() -> Self {
        Self {
            peak_reduction: FloatParam::new(
                "Peak Reduction",
                0.0,
                FloatRange::Linear {
                    min: 0.0,
                    max: 40.0,
                },
            )
            .with_unit(" dB"),
            threshold_db: FloatParam::new("Threshold", -20.0, FloatRange::Linear { min: -40.0, max: 0.0 }).with_unit(" dB"),
            gain: FloatParam::new(
                "Gain",
                0.0,
                FloatRange::Linear {
                    min: -24.0,
                    max: 24.0,
                },
            )
            .with_unit(" dB"),
            mode: EnumParam::new("Mode", Mode::Compress),
            t4_cell: EnumParam::new("T4 Cell", T4Cell::Vintage),
            tube_drive: FloatParam::new(
                "Tube Drive",
                0.0,
                FloatRange::Linear {
                    min: 0.0,
                    max: 12.0,
                },
            )
            .with_unit(" dB"),
            oversampling: EnumParam::new("Oversampling", Oversampling::X4),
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
            analog_drift: FloatParam::new(
                "Analog Drift",
                0.2,
                FloatRange::Linear { min: 0.0, max: 1.0 },
            ),
            stereo_link: BoolParam::new("Stereo Link", false),
            dynamics: DynamicsExtendedParams::default(),
        }
    }
}

#[derive(Clone, Lens)]
struct EditorData {
    params: Arc<GregA2aParams>,
}

impl Model for EditorData {}

impl Default for GregA2a {
    fn default() -> Self {
        let sr = 48000.0;
        let spec = TrackSpec::new(ChannelFormat::Stereo, 0);
        Self {
            params: Arc::new(GregA2aParams::default()),
            routing_matrix: core_dsp::core_dsp_modules::routing_matrix::RoutingMatrix::default(),
            engines: array::from_fn(|_| A2aEngine::new(sr, spec)),
            input_transformers: [TransformerHysteresis::default(); plugin_support::MAX_AUDIO_CHANNELS],
            tube_stages_ecc83: [None; plugin_support::MAX_AUDIO_CHANNELS],
            tube_stages_ecc81: [None; plugin_support::MAX_AUDIO_CHANNELS],
            output_transformers: [TransformerHysteresis::default(); plugin_support::MAX_AUDIO_CHANNELS],
            oversamplers: [Oversampler::default(); plugin_support::MAX_AUDIO_CHANNELS],
            bypass_crossfades: [BypassCrossfade::default(); plugin_support::MAX_AUDIO_CHANNELS],
            dry_delays: [LatencyDelay::default(); plugin_support::MAX_AUDIO_CHANNELS],
            power_sags: [PsuSag::default(); plugin_support::MAX_AUDIO_CHANNELS],
            transformers: [TransformerHysteresis::default(); plugin_support::MAX_AUDIO_CHANNELS],
            ac_couplings: [AcCoupling::default(); plugin_support::MAX_AUDIO_CHANNELS],
            pre_emphases: [DynamicMirrorPreEmphasis::default(); plugin_support::MAX_AUDIO_CHANNELS],
            analog_variance: AnalogVariance::from_seed(12345, 0.03, 0.01, 0.2),
            last_sidechain_settings: SidechainSettings {
                filter: ScFilter::HighPass,
                frequency: 80.0,
                q: 0.707,
                gain: 0.0,
            },
            sample_rate: 0.0,
            last_oversampling: Oversampling::X4,
            last_bypassed: false,
            bypass_ramp_samples: 1,
            panic_protection: PanicProtection::default(),
            metering: Metering::default(),
            telemetry: GuiTelemetry::new(true),
        }
    }
}

impl GregA2a {
    fn sidechain_settings(&self) -> SidechainSettings {
        SidechainSettings {
            filter: self.params.sidechain_filter.value(),
            frequency: self.params.sidechain_frequency.value() as f64,
            q: self.params.sidechain_q.value() as f64,
            gain: self.params.sidechain_gain.value() as f64,
        }
    }

    /// Sidechain configuration is handled per-engine via A2aEngine.
    fn configure_sidechains(&mut self, settings: SidechainSettings) -> bool {
        let freq = settings.frequency.clamp(20.0, self.sample_rate * 0.49);
        let configured = self.engines.iter_mut().all(|engine| {
            engine.sc_hpf_freq_hz = freq.clamp(20.0, 500.0);
            engine.sidechain.configure(
                self.sample_rate,
                SidechainFilter::from(settings.filter).into(),
                freq,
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

impl Plugin for GregA2a {
    const NAME: &'static str = "Greg 2A Opto";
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

        let rev_mode = RevMode::from(self.params.t4_cell.value());
        let mut all_engines_ok = true;
        for engine in &mut self.engines.iter_mut().take(channel_count) {
            let params = A2aEngineParams {
                peak_reduction_db: self.params.peak_reduction.value() as f64,
                threshold_db: self.params.threshold_db.value() as f64,
                mode: match self.params.mode.value() {
                    Mode::Compress => OptoMode::Compress,
                    Mode::Limit => OptoMode::Limit,
                },
                sidechain_hpf_active: self.params.sidechain_filter_enabled.value()
                    || self.params.dynamics.sc_hpf.value(),
                rev_mode,
            };
            // Fail explicitly if configure() returns error
            if engine.configure(params).is_err() {
                all_engines_ok = false;
                continue;
            }
            engine.sc_hpf_freq_hz = (self.params.sidechain_frequency.value() as f64).clamp(20.0, 500.0);
            if !engine.initialize(self.sample_rate) {
                all_engines_ok = false;
            }
        }
        let sidechains_initialized = self.configure_sidechains(self.sidechain_settings());
        let initialized = all_engines_ok;
        let oversampling = self.params.oversampling.value();
        let factor = OversamplingFactor::from(oversampling);
        let latency_samples = Oversampler::<f64>::latency_samples(factor);
        let delays_initialized = self
            .dry_delays
            .iter_mut()
            .all(|delay| delay.set_delay_samples(latency_samples as usize));

        let variance =
            AnalogVariance::from_seed(13579, 0.03, 0.01, self.params.analog_drift.value() as f64);
        self.analog_variance = variance;
        for sag in &mut self.power_sags {
            sag.initialize(self.sample_rate, 0.1, 0.15);
        }
        for stage in &mut self.tube_stages_ecc83 {
            *stage = Some(TubeStage::new(
                TubeModel::Ecc83_12ax7,
                self.sample_rate,
            ));
        }
        for stage in &mut self.tube_stages_ecc81 {
            *stage = Some(TubeStage::new(
                TubeModel::Ecc81_12at7,
                self.sample_rate,
            ));
        }
        for tx in &mut self.input_transformers {
            *tx = create_transformer(TransformerModel::GregDiscreteTfmBroadbandC, self.sample_rate);
        }
        for tx in &mut self.output_transformers {
            *tx = create_transformer(TransformerModel::GregDiscreteTfmBroadbandB, self.sample_rate);
        }
        for t in &mut self.transformers {
            t.reset();
        }
        let mut ac_ok = true;
        for ac in &mut self.ac_couplings {
            if !ac.configure(self.sample_rate, Some(7.0)) {
                ac_ok = false;
            }
        }
        for pe in &mut self.pre_emphases {
            pe.reset();
        }
        if initialized && delays_initialized && ac_ok {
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
            context.set_latency_samples(latency_samples);
        }
        initialized && sidechains_initialized && delays_initialized && ac_ok
    }

    fn reset(&mut self) {
        for engine in &mut self.engines {
            engine.reset();
        }
        for stage in &mut self.tube_stages_ecc83 {
            if let Some(s) = stage.as_mut() { s.reset(); }
        }
        for stage in &mut self.tube_stages_ecc81 {
            if let Some(s) = stage.as_mut() { s.reset(); }
        }
        for tx in &mut self.input_transformers {
            tx.reset();
        }
        for tx in &mut self.output_transformers {
            tx.reset();
        }
        for oversampler in &mut self.oversamplers {
            oversampler.reset();
        }
        for delay in &mut self.dry_delays {
            delay.reset();
        }
        for sag in &mut self.power_sags {
            sag.reset();
        }
        for t in &mut self.transformers {
            t.reset();
        }
        for ac in &mut self.ac_couplings {
            ac.reset();
        }
        for pe in &mut self.pre_emphases {
            pe.reset();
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
            "Greg 2A Opto",
            self.telemetry.clone(),
            move |cx| {
                // MAIN — hardware LA-2A Opto layout: large Gain / Peak Reduction knobs,
                // Compress/Limit lever, central AnalogVuMeter, TubeGlowWindow valve.
                let tel_main = tel.clone();
                VStack::new(cx, move |cx| {
                    HStack::new(cx, move |cx| {
                        // SINISTRA: Gain grande
                        VStack::new(cx, move |cx| {
                            Label::new(cx, "GAIN").font_size(10.0).color(Color::rgb(210, 215, 225));
                            RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.gain, KnobSize::Large, KnobStyle::BakeliteSkirted);
                        }).width(Pixels(120.0)).child_space(Pixels(4.0));
                        // CENTRO: Peak Reduction + Modalità
                        VStack::new(cx, move |cx| {
                            Label::new(cx, "PEAK REDUCTION").font_size(10.0).color(Color::rgb(210, 215, 225));
                            RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.peak_reduction, KnobSize::Large, KnobStyle::BakeliteSkirted);
                            EnumSwitch::new(cx, EditorData::params, |p| &p.mode);
                        }).width(Pixels(120.0)).child_space(Pixels(4.0));
                        // DESTRA: Meter + Valvola
                        VStack::new(cx, move |cx| {
                            Label::new(cx, "METER").font_size(10.0).color(Color::rgb(210, 215, 225));
                            ChannelMeterView { telemetry: tel_main.clone(), is_output: false }.build(cx, |_| {}).width(Pixels(60.0)).height(Stretch(1.0));
                            TubeGlowWindow { telemetry: tel_main.clone() }.build(cx, |_| {}).width(Pixels(80.0)).height(Pixels(60.0));
                        }).width(Pixels(120.0)).child_space(Pixels(4.0));
                    }).height(Pixels(260.0)).child_space(Pixels(12.0)).width(Stretch(1.0)).background_color(Color::rgb(32, 35, 42)).child_space(Pixels(8.0));
                }).width(Stretch(1.0)).height(Stretch(1.0)).child_space(Pixels(6.0));
            },
            move |cx| {
                VStack::new(cx, |cx| {
                    Label::new(cx, "Advanced Parameters").font_size(12.0).color(Color::rgb(210, 215, 225)).bottom(Pixels(6.0));
                    RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.tube_drive, KnobSize::Medium, KnobStyle::BakeliteSkirted).width(Pixels(115.0)).height(Pixels(24.0));
                    EnumSwitch::new(cx, EditorData::params, |p| &p.t4_cell).width(Pixels(115.0)).height(Pixels(24.0));
                    RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.sidechain_frequency, KnobSize::Small, KnobStyle::BakeliteSkirted).width(Pixels(115.0)).height(Pixels(24.0));
                    EnumSwitch::new(cx, EditorData::params, |p| &p.sidechain_filter).width(Pixels(115.0)).height(Pixels(24.0));
                    RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.sidechain_q, KnobSize::Small, KnobStyle::BakeliteSkirted).width(Pixels(115.0)).height(Pixels(24.0));
                    RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.sidechain_gain, KnobSize::Small, KnobStyle::BakeliteSkirted).width(Pixels(115.0)).height(Pixels(24.0));
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.sidechain_filter_enabled).width(Pixels(115.0)).height(Pixels(24.0));
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.sidechain_listen).width(Pixels(115.0)).height(Pixels(24.0));
                    RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.analog_drift, KnobSize::Small, KnobStyle::BakeliteSkirted).width(Pixels(115.0)).height(Pixels(24.0));
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.bypass).width(Pixels(115.0)).height(Pixels(24.0));
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.invert_left).width(Pixels(115.0)).height(Pixels(24.0));
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.invert_right).width(Pixels(115.0)).height(Pixels(24.0));
                    EnumSwitch::new(cx, EditorData::params, |p| &p.dynamics.channel_mode).width(Pixels(115.0)).height(Pixels(24.0));
                    EnumSwitch::new(cx, EditorData::params, |p| &p.dynamics.channel_setup).width(Pixels(115.0)).height(Pixels(24.0));
                    EnumSwitch::new(cx, EditorData::params, |p| &p.dynamics.sc_source).width(Pixels(115.0)).height(Pixels(24.0));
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
            let factor = OversamplingFactor::from(oversampling);
            let latency_samples = Oversampler::<f64>::latency_samples(factor);
            for oversampler in &mut self.oversamplers {
                oversampler.reset();
            }
            for delay in &mut self.dry_delays {
                delay.reset();
                if !delay.set_delay_samples(latency_samples as usize) {
                    return ProcessStatus::Error("A2A latency exceeds dry delay storage");
                }
            }
            self.last_oversampling = oversampling;
            context.set_latency_samples(latency_samples);
        }
        let sidechain_settings = self.sidechain_settings();
        if sidechain_settings != self.last_sidechain_settings
            && !self.configure_sidechains(sidechain_settings)
        {
            return ProcessStatus::Error("invalid A2A sidechain filter configuration");
        }
        let sc_hpf_enabled =
            self.params.sidechain_filter_enabled.value() || self.params.dynamics.sc_hpf.value();
        let sc_listen = self.params.sidechain_listen.value() || self.params.dynamics.sc_listen.value();
        for engine in &mut self.engines {
            engine.sidechain.set_filter_enabled(sc_hpf_enabled);
            engine.sidechain.set_listen(sc_listen);
        }

        let bypassed = self.params.bypass.value();
        if bypassed != self.last_bypassed {
            for crossfade in &mut self.bypass_crossfades {
                crossfade.set_bypassed(bypassed, self.bypass_ramp_samples);
            }
            self.last_bypassed = bypassed;
        }

        let factor = OversamplingFactor::from(oversampling);
        let use_external_sidechain = self.params.external_sidechain.value()
            || self.params.dynamics.sc_source.value() == plugin_support::SidechainSource::External;
        let external_sidechain = aux
            .inputs
            .first_mut()
            .map(|sidechain| sidechain.as_slice_immutable());
        let mode = match self.params.mode.value() {
            Mode::Compress => OptoMode::Compress,
            Mode::Limit => OptoMode::Limit,
        };
        let rev_mode = RevMode::from(self.params.t4_cell.value());
        let peak_reduction_db = self.params.peak_reduction.value() as f64;
        let makeup_gain = gain_from_db64(self.params.gain.value() as f64);
        let drive_db = self.params.tube_drive.value() as f64;
        let tube_drive = 1.0 + 0.25 * (gain_from_db64(drive_db) - 1.0);
        let drift_amount = (self.params.analog_drift.value() as f64).clamp(0.0, 1.0);
        let link_mode = self.params.dynamics.channel_mode.value();
        let invert_left = self.params.invert_left.value();
        let invert_right = self.params.invert_right.value();

        self.metering.begin_block();
        let protection_result = self.panic_protection.run(|| {
            let mut frame_index = 0;
            for mut channel_samples in buffer.iter_samples() {
                let ch_count = channel_samples.len().min(plugin_support::MAX_AUDIO_CHANNELS);
                let mut raw = [0.0_f64; plugin_support::MAX_AUDIO_CHANNELS];
                let mut phase_inputs = [0.0_f64; plugin_support::MAX_AUDIO_CHANNELS];
                let mut drys = [0.0_f64; plugin_support::MAX_AUDIO_CHANNELS];
                let mut keys = [0.0_f64; plugin_support::MAX_AUDIO_CHANNELS];

                for (channel, sample) in channel_samples.iter_mut().enumerate() {
                    if channel >= ch_count {
                        break;
                    }
                    let input = finite_f64(*sample as f64);
                    raw[channel] = input;
                    let invert = if (channel == 0 && invert_left) || (channel == 1 && invert_right) {
                        -1.0
                    } else {
                        1.0
                    };
                    let phase_input = input * invert;
                    phase_inputs[channel] = phase_input;
                    drys[channel] = self.dry_delays[channel].process(phase_input);

                    let external_key = external_sidechain.as_ref().and_then(|channels| {
                        self.routing_matrix
                            .sidechain_channel(channel, channels.len())
                            .and_then(|sidechain_channel| channels.get(sidechain_channel))
                            .and_then(|samples| samples.get(frame_index))
                            .copied()
                            .filter(|value| value.is_finite())
                            .map(|value| value as f64)
                    });
                    keys[channel] = self.engines[channel].sidechain.process_key(
                        phase_input,
                        external_key,
                        use_external_sidechain,
                    );
                }

                // Multi-channel detector link (with LFE ch 3 isolated in SurroundStemLink)
                if ch_count >= 2
                    && matches!(
                        link_mode,
                        plugin_support::MultiChannelLinkMode::AllLinked
                            | plugin_support::MultiChannelLinkMode::SurroundStemLink
                    )
                {
                    let isolate_lfe = matches!(
                        link_mode,
                        plugin_support::MultiChannelLinkMode::SurroundStemLink
                    ) && ch_count >= 6;
                    let mut sum_sq = 0.0_f64;
                    let mut linked_count = 0.0_f64;
                    for (ch, &k) in keys.iter().enumerate().take(ch_count) {
                        if isolate_lfe && ch == 3 {
                            continue;
                        }
                        sum_sq += k * k;
                        linked_count += 1.0;
                    }
                    let rms_key = if linked_count > 0.0 {
                        (sum_sq / linked_count).sqrt()
                    } else {
                        0.0
                    };
                    for (ch, k) in keys.iter_mut().enumerate().take(ch_count) {
                        if isolate_lfe && ch == 3 {
                            continue;
                        }
                        *k = rms_key;
                    }
                }

                for (channel, sample) in channel_samples.iter_mut().enumerate() {
                    if channel >= ch_count {
                        break;
                    }
                    let input = raw[channel];
                    let phase_input = phase_inputs[channel];
                    let dry = drys[channel];
                    let key = keys[channel];

                    if sc_listen {
                        *sample = finite_f64(key) as f32;
                        self.metering.record_sample(input as f32, *sample, 0.0);
                        self.telemetry.push_in_peak(channel, input as f32);
                        self.telemetry.push_out_peak(channel, *sample);
                        continue;
                    }

                    // Smooth 2-pole RMS detector eliminates audio-frequency ripple on OptoCell
                    let rms = self.engines[channel].update_smooth_rms(key);
                    let level_db = 20.0 * rms.max(1.0e-12).log10();
                    let reduction_db = self.engines[channel].process_opto_cell(
                        level_db,
                        peak_reduction_db,
                        mode,
                        rev_mode,
                    );

                    // T4B passive shunt attenuation followed by tube/transformer stages calibrated at 0 VU = -18 dBFS (0.12589 linear). No artificial headroom pad — stages operate at the correct reference level.
                    let atten = gain_from_db64(-reduction_db);
                    let leveled = phase_input * atten * makeup_gain;
                    let drift_base = if channel == 0 {
                        self.analog_variance.left_gain
                    } else {
                        self.analog_variance.right_gain
                    };
                    let drift = 1.0 + (drift_base - 1.0) * drift_amount;
                    let sag_gain = self.power_sags[channel].gain(leveled);
                    let padded = leveled * drift * sag_gain;

                    let input_txfm_out = self.input_transformers[channel]
                        .process(padded, 0.75, 0.04, 0.15);
                    let tube_ecc83_out = self.tube_stages_ecc83[channel]
                        .as_mut()
                        .map(|s| s.process_sample(input_txfm_out, 0.0))
                        .unwrap_or(input_txfm_out);
                    let tube_ecc81_out = self.tube_stages_ecc81[channel]
                        .as_mut()
                        .map(|s| s.process_sample(tube_ecc83_out, 0.0))
                        .unwrap_or(tube_ecc83_out);

                    let oversampler = &mut self.oversamplers[channel];
                    let saturated = if drive_db > 0.0 {
                        let pre_emph = self.pre_emphases[channel].pre_emphasis(
                            tube_ecc81_out,
                            0.2,
                            channel,
                        );
                        let sat = oversampler.process(pre_emph, factor, |value| {
                            tube_saturate(value, tube_drive)
                        });
                        self.pre_emphases[channel].de_emphasis(sat, 0.2, channel)
                    } else {
                        oversampler.process(tube_ecc81_out, factor, |value| value)
                    };

                    let output_txfm_out = self.output_transformers[channel]
                        .process(saturated, 0.75, 0.04, 0.15);
                    let ac_coupled = self.ac_couplings[channel].process(output_txfm_out, channel);

                    *sample = finite_f64(
                        self.bypass_crossfades[channel].process(dry, ac_coupled),
                    ) as f32;
                    self.metering.record_sample(input as f32, *sample, reduction_db as f32);
                    self.telemetry.push_in_peak(channel, input as f32);
                    self.telemetry.push_out_peak(channel, *sample);
                }

                if ch_count >= 2 {
                    self.metering.record_stereo_sample(raw[0] as f32, raw[1] as f32);
                }
                frame_index += 1;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_params_expose_authentic_la2a_controls() {
        let params = GregA2aParams::default();
        assert_eq!(params.t4_cell.value(), T4Cell::Vintage);
        assert_eq!(params.mode.value(), Mode::Compress);
        assert_eq!(params.peak_reduction.value(), 0.0);
        assert_eq!(params.gain.value(), 0.0);
    }
}

/// Valore finiti sanitizzato in doppia precisione (`f64`).
#[inline]
fn finite_f64(x: f64) -> f64 {
    if x.is_finite() { x } else { 0.0 }
}

/// Converte un guadagno in dB (`f64`) in fattore lineare `f64`.
#[inline]
fn gain_from_db64(db: f64) -> f64 {
    if db.is_finite() { 10.0_f64.powf(db / 20.0) } else { 1.0 }
}

fn silence_buffer(buffer: &mut Buffer) {
    for mut samples in buffer.iter_samples() {
        for sample in samples.iter_mut() {
            *sample = 0.0;
        }
    }
}

core_dsp::export_greg_plugin!(
    GregA2a,
    "com.greg.audio.greg-a2a",
    "Program-dependent opto compressor with an asymmetric tube output stage",
    compressor
);
