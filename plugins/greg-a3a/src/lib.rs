#![forbid(unsafe_code)]
#![allow(unknown_lints, semicolon_in_expressions_from_non_local_macros)]

use std::{array, sync::Arc};
use std::sync::atomic::Ordering;

use core_dsp::core_dsp_modules::{
    analog_variance::{AnalogVariance, ThermalDrift},
    component_models::{SolidStateModel, SolidStateStage},
    metering::Metering,
    nonlinear_stages::{
        AcCoupling, DynamicMirrorPreEmphasis, MillerRollOff, SlewRateLimiter,
    },
    opto_compressor::{OptoCell, OptoMode, target_solid_state_reduction_db},
    panic_protection::{PanicProtection, ProtectionResult},
    psu_sag::PsuSag,
    realtime_controls::{BypassCrossfade, LatencyDelay},
    resampler_bitdepth::{Oversampler, OversamplingFactor},
    routing_matrix::{ChannelFormat, TrackSpec},
    sidechain_processor::{SidechainFilter, SidechainProcessor},
    transformer_hysteresis::TransformerHysteresis,
};
use greg_a3a_engine::{A3aEngine, A3aEngineParams, RevMode};
use greg_gui_core::{GuiTelemetry, create_greg_editor_with_params, KnobSize};
use greg_gui_core::prelude::*;
use nih_plug::prelude::*;
use plugin_support::DynamicsExtendedParams;

#[derive(Clone, Lens)]
struct EditorData {
    params: Arc<GregA3aParams>,
}

impl Model for EditorData {}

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

#[derive(Clone, Copy, PartialEq)]
struct SidechainSettings {
    filter: ScFilter,
    frequency: f32,
    q: f32,
    gain: f32,
}

#[derive(Params)]
struct GregA3aParams {
    #[id = "peak_reduction"]
    peak_reduction: FloatParam,
    #[id = "gain"]
    gain: FloatParam,
    #[id = "mode"]
    mode: EnumParam<Mode>,
    #[id = "output_drive"]
    output_drive: FloatParam,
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
    #[id = "stereo_link"]
    stereo_link: BoolParam,
    #[nested]
    dynamics: DynamicsExtendedParams,
}

impl Default for GregA3aParams {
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
            output_drive: FloatParam::new(
                "Output Drive",
                0.0,
                FloatRange::Linear {
                    min: 0.0,
                    max: 18.0,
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
            stereo_link: BoolParam::new("Stereo Link", false),
            dynamics: DynamicsExtendedParams::default(),
        }
    }
}

struct GregA3a {
    params: Arc<GregA3aParams>,
    routing_matrix: core_dsp::core_dsp_modules::routing_matrix::RoutingMatrix,
    engine: A3aEngine,
    optical_cells: [OptoCell<f32>; plugin_support::MAX_AUDIO_CHANNELS],
    sidechains: [SidechainProcessor<f32>; plugin_support::MAX_AUDIO_CHANNELS],
    last_sidechain_settings: SidechainSettings,
    oversamplers: [Oversampler<f32>; plugin_support::MAX_AUDIO_CHANNELS],
    bypass_crossfades: [BypassCrossfade<f32>; plugin_support::MAX_AUDIO_CHANNELS],
    dry_delays: [LatencyDelay<f32, 32>; plugin_support::MAX_AUDIO_CHANNELS],
    sample_rate: f32,
    last_oversampling: Oversampling,
    last_bypassed: bool,
    bypass_ramp_samples: u32,
    panic_protection: PanicProtection,
    metering: Metering,
    telemetry: Arc<GuiTelemetry>,
    transformers_in: [TransformerHysteresis; plugin_support::MAX_AUDIO_CHANNELS],
    transformers_out: [TransformerHysteresis; plugin_support::MAX_AUDIO_CHANNELS],
    ac_couplings: [AcCoupling; plugin_support::MAX_AUDIO_CHANNELS],
    slew_limiters: [SlewRateLimiter; plugin_support::MAX_AUDIO_CHANNELS],
    miller_rolloffs: [MillerRollOff; plugin_support::MAX_AUDIO_CHANNELS],
    pre_emphases: [DynamicMirrorPreEmphasis; plugin_support::MAX_AUDIO_CHANNELS],
    power_sags: [PsuSag<f32>; plugin_support::MAX_AUDIO_CHANNELS],
    output_stages: [SolidStateStage; plugin_support::MAX_AUDIO_CHANNELS],
    analog_variance: AnalogVariance,
    thermal_drift: ThermalDrift,
}

impl Default for GregA3a {
    fn default() -> Self {
        Self {
            params: Arc::new(GregA3aParams::default()),
            routing_matrix: core_dsp::core_dsp_modules::routing_matrix::RoutingMatrix::default(),
            engine: A3aEngine::new(48000.0, TrackSpec::new(ChannelFormat::Stereo, 0)),
            optical_cells: [OptoCell::default(); plugin_support::MAX_AUDIO_CHANNELS],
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
            last_oversampling: Oversampling::X4,
            last_bypassed: false,
            bypass_ramp_samples: 1,
            panic_protection: PanicProtection::default(),
            metering: Metering::default(),
            telemetry: GuiTelemetry::new(true),
            transformers_in: [TransformerHysteresis::default(); plugin_support::MAX_AUDIO_CHANNELS],
            transformers_out: [TransformerHysteresis::default(); plugin_support::MAX_AUDIO_CHANNELS],
            ac_couplings: [AcCoupling::default(); plugin_support::MAX_AUDIO_CHANNELS],
            slew_limiters: [SlewRateLimiter::default(); plugin_support::MAX_AUDIO_CHANNELS],
            miller_rolloffs: [MillerRollOff::default(); plugin_support::MAX_AUDIO_CHANNELS],
            pre_emphases: [DynamicMirrorPreEmphasis::default(); plugin_support::MAX_AUDIO_CHANNELS],
            power_sags: [PsuSag::default(); plugin_support::MAX_AUDIO_CHANNELS],
            output_stages: array::from_fn(|_| SolidStateStage::new(
                SolidStateModel::GregDiscreteOpAmpA,
                48_000.0,
            )),
            analog_variance: AnalogVariance::from_seed(0x41_33_41_33, 0.02, 0.001, 0.0),
            thermal_drift: ThermalDrift::new(),
        }
    }
}

impl GregA3a {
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

impl Plugin for GregA3a {
    const NAME: &'static str = "Greg 3A Opto";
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
        // Collega il motore MonoEngine greg_a3a_engine::A3aEngine:
        // fallisce initialize() se configure() restituisce errore.
        let engine_params = A3aEngineParams {
            peak_reduction_db: self.params.peak_reduction.value() as f64,
            threshold_db: 0.0,
            mode: match self.params.mode.value() {
                Mode::Compress => OptoMode::Compress,
                Mode::Limit => OptoMode::Limit,
            },
            sidechain_hpf_active: self.params.sidechain_filter_enabled.value(),
            sidechain_hpf_freq_hz: (self.params.sidechain_frequency.value() as f64).clamp(20.0, 500.0),
            rev_mode: RevMode::SolidState,
        };
        if self.engine.configure(engine_params).is_err() {
            return false;
        }
        if !self.engine.initialize(self.sample_rate as f64) {
            return false;
        }
        let initialized = self
            .optical_cells
            .iter_mut()
            .all(|cell| cell.initialize(self.sample_rate));
        let sidechains_initialized = self.configure_sidechains(self.sidechain_settings());
        let oversampling = self.params.oversampling.value();
        let latency_samples =
            Oversampler::<f32>::latency_samples(OversamplingFactor::from(oversampling));
        let delays_initialized = self
            .dry_delays
            .iter_mut()
            .all(|delay| delay.set_delay_samples(latency_samples as usize));
        if initialized && sidechains_initialized && delays_initialized {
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

        // Initialize analog stages
        self.thermal_drift.configure(self.sample_rate as f64);
        for sag in &mut self.power_sags {
            sag.initialize(self.sample_rate, 0.1, 0.3);
        }
        for stage in &mut self.output_stages {
            stage.configure(self.sample_rate as f64);
        }
        for t in &mut self.transformers_in {
            t.reset();
        }
        for t in &mut self.transformers_out {
            t.reset();
        }
        for ac in &mut self.ac_couplings {
            ac.reset();
        }
        for sl in &mut self.slew_limiters {
            sl.reset();
        }
        for m in &mut self.miller_rolloffs {
            m.reset();
            m.configure(self.sample_rate as f64);
        }
        for pe in &mut self.pre_emphases {
            pe.reset();
        }

        initialized && sidechains_initialized && delays_initialized
    }

    fn reset(&mut self) {
        for cell in &mut self.optical_cells {
            cell.reset();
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
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        let params_main = self.params.clone();
        let tel = self.telemetry.clone();
        create_greg_editor_with_params(
            "Greg 3A Opto",
            self.telemetry.clone(),
            move |cx| {
                // MAIN — hardware LA-3A layout: large GAIN, large PEAK REDUCTION,
                // Compress/Limit lever, central AnalogVuMeter + TubeGlowWindow.
                let tel_main = tel.clone();
                VStack::new(cx, move |cx| {
                    HStack::new(cx, move |cx| {
                        // Gain (grande, a sinistra)
                        VStack::new(cx, move |cx| {
                            Label::new(cx, "GAIN").font_size(10.0).color(Color::rgb(210, 215, 225));
                            RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.gain, KnobSize::Large, KnobStyle::BakeliteSkirted);
                        }).width(Pixels(120.0)).child_space(Pixels(4.0));
                        // Peak Reduction (grande)
                        VStack::new(cx, move |cx| {
                            Label::new(cx, "PEAK REDUCTION").font_size(10.0).color(Color::rgb(210, 215, 225));
                            RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.peak_reduction, KnobSize::Large, KnobStyle::BakeliteSkirted);
                        }).width(Pixels(120.0)).child_space(Pixels(4.0));
                        // Mode lever (Compress/Limit)
                        VStack::new(cx, move |cx| {
                            Label::new(cx, "MODE").font_size(10.0).color(Color::rgb(210, 215, 225));
                            EnumSwitch::new(cx, EditorData::params, |p| &p.mode);
                        }).width(Pixels(100.0)).child_space(Pixels(4.0));
                        // Central meter stack: AnalogVuMeter + TubeGlowWindow
                        VStack::new(cx, move |cx| {
                            AnalogVuMeter { telemetry: tel_main.clone(), is_output: false }.build(cx, |_| {}).width(Pixels(80.0)).height(Stretch(1.0));
                            TubeGlowWindow { telemetry: tel_main.clone() }.build(cx, |_| {}).width(Pixels(80.0)).height(Pixels(80.0));
                        }).width(Pixels(90.0)).child_space(Pixels(6.0)).height(Stretch(1.0));
                    }).height(Pixels(260.0)).child_space(Pixels(10.0)).width(Stretch(1.0)).background_color(Color::rgb(32, 35, 42)).child_space(Pixels(8.0));
                }).width(Stretch(1.0)).height(Stretch(1.0)).child_space(Pixels(8.0));
            },
            move |cx| {
                VStack::new(cx, |cx| {
                    Label::new(cx, "Advanced Parameters").font_size(12.0).color(Color::rgb(210, 215, 225)).bottom(Pixels(6.0));
                    RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.output_drive, KnobSize::Medium, KnobStyle::BakeliteSkirted).width(Pixels(115.0)).height(Pixels(24.0));
                    EnumSwitch::new(cx, EditorData::params, |p| &p.oversampling).width(Pixels(115.0)).height(Pixels(24.0));
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.bypass).width(Pixels(115.0)).height(Pixels(24.0));
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.invert_left).width(Pixels(115.0)).height(Pixels(24.0));
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.invert_right).width(Pixels(115.0)).height(Pixels(24.0));
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.external_sidechain).width(Pixels(115.0)).height(Pixels(24.0));
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.sidechain_filter_enabled).width(Pixels(115.0)).height(Pixels(24.0));
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.sidechain_listen).width(Pixels(115.0)).height(Pixels(24.0));
                    EnumSwitch::new(cx, EditorData::params, |p| &p.sidechain_filter).width(Pixels(115.0)).height(Pixels(24.0));
                    RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.sidechain_frequency, KnobSize::Large, KnobStyle::BakeliteSkirted).width(Pixels(115.0)).height(Pixels(24.0));
                    RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.sidechain_q, KnobSize::Small, KnobStyle::BakeliteSkirted).width(Pixels(115.0)).height(Pixels(24.0));
                    RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.sidechain_gain, KnobSize::Small, KnobStyle::BakeliteSkirted).width(Pixels(115.0)).height(Pixels(24.0));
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
            let latency_samples =
                Oversampler::<f32>::latency_samples(OversamplingFactor::from(oversampling));
            for oversampler in &mut self.oversamplers {
                oversampler.reset();
            }
            for delay in &mut self.dry_delays {
                delay.reset();
                if !delay.set_delay_samples(latency_samples as usize) {
                    return ProcessStatus::Error("A3A latency exceeds dry delay storage");
                }
            }
            self.last_oversampling = oversampling;
            context.set_latency_samples(latency_samples);
        }
        let settings = self.sidechain_settings();
        if settings != self.last_sidechain_settings && !self.configure_sidechains(settings) {
            return ProcessStatus::Error("invalid A3A sidechain filter configuration");
        }
        let bypassed = self.params.bypass.value();
        if bypassed != self.last_bypassed {
            for crossfade in &mut self.bypass_crossfades {
                crossfade.set_bypassed(bypassed, self.bypass_ramp_samples);
            }
            self.last_bypassed = bypassed;
        }
        for sidechain in &mut self.sidechains {
            sidechain.set_filter_enabled(self.params.sidechain_filter_enabled.value());
            sidechain.set_listen(self.params.sidechain_listen.value());
        }

        let mode = match self.params.mode.value() {
            Mode::Compress => OptoMode::Compress,
            Mode::Limit => OptoMode::Limit,
        };
        let factor = OversamplingFactor::from(oversampling);
        let use_external = self.params.external_sidechain.value();
        let external_sidechain = aux
            .inputs
            .first_mut()
            .map(|sidechain| sidechain.as_slice_immutable());
        self.metering.begin_block();
        let protection_result = self.panic_protection.run(|| {
            let mut frame_index = 0;
            for mut channel_samples in buffer.iter_samples() {
                for (channel, sample) in channel_samples.iter_mut().enumerate() {
                    let input = finite(*sample);
                    let polarity = if (channel == 0 && self.params.invert_left.value())
                        || (channel == 1 && self.params.invert_right.value())
                    {
                        -1.0
                    } else {
                        1.0
                    };
                    let phase_input = input * polarity;
                    let dry = self.dry_delays[channel].process(phase_input);
                    let external_key = external_sidechain.as_ref().and_then(|channels| {
                        self.routing_matrix
                            .sidechain_channel(channel, channels.len())
                            .and_then(|sidechain_channel| channels.get(sidechain_channel))
                            .and_then(|samples| samples.get(frame_index))
                            .copied()
                            .filter(|value| value.is_finite())
                    });
                    let key = self.sidechains[channel].process_key(
                        phase_input,
                        external_key,
                        use_external,
                    );
                    if self.params.sidechain_listen.value() {
                        *sample = finite(key);
                        self.metering.record_sample(input, *sample, 0.0);
                        continue;
                    }
                    let level_db = 20.0 * key.max(1.0e-12).log10();
                    let target = target_solid_state_reduction_db(
                        level_db,
                        self.params.peak_reduction.value(),
                        mode,
                    );
                    let reduction = self.optical_cells[channel].process_solid_state(target);
                    let compressed =
                        phase_input * util::db_to_gain(self.params.gain.value() - reduction);
                    // Physical output stage (solid-state discrete op-amp with nonlinearity)
                    let stage_out = self.output_stages[channel].process_sample(compressed as f64, 0.0) as f32;
                    let drive = util::db_to_gain(self.params.output_drive.value());
                    let oversampler = &mut self.oversamplers[channel];
                    let wet = oversampler.process(finite(stage_out), factor, |value| {
                        core_dsp::core_dsp_modules::nonlinear_stages::soft_clip(value, drive)
                    });
                    // Analog variance drift per channel (±1% component tolerance, ±3% between L/R)
                    let drift = if channel == 0 {
                        self.analog_variance.left_gain
                    } else {
                        self.analog_variance.right_gain
                    };
                    *sample = finite(self.bypass_crossfades[channel].process(dry, wet * drift as f32));
                    self.metering.record_sample(input, *sample, reduction);
                    self.telemetry.push_in_peak(channel, input);
                    self.telemetry.push_out_peak(channel, *sample);
                }
                frame_index += 1;
            }
        });
        self.metering.publish_block();
        // Update GUI telemetry with per-block meter values
        self.telemetry.num_channels.store(self.routing_matrix.channel_count() as u32, Ordering::Relaxed);
        let snap = self.metering.snapshot();
        // Convert dBFS peak to linear sample value for telemetry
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
    GregA3a,
    "com.greg.audio.greg-a3a",
    "Fast, defined solid-state opto compressor with external sidechain filters",
    compressor
);
