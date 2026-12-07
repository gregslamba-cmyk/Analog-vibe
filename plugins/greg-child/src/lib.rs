#![forbid(unsafe_code)]
#![allow(unknown_lints, semicolon_in_expressions_from_non_local_macros)]

use std::{array, sync::Arc};
use std::sync::atomic::Ordering;

use core_dsp::core_dsp_modules::{
    analog_variance::{AnalogVariance, ThermalDrift},
    metering::Metering,
    nonlinear_stages::tube_saturate,
    panic_protection::{PanicProtection, ProtectionResult},
    realtime_controls::{BypassCrossfade, LatencyDelay},
    resampler_bitdepth::{Oversampler, OversamplingFactor},
    sidechain_processor::SidechainFilter,
    vari_mu::TimeConstant,
};

use greg_child_engine::ChildEngine;

use greg_gui_core::{GuiTelemetry, create_greg_editor_with_params, KnobSize};
use greg_gui_core::prelude::*;
use nih_plug::prelude::*;
use plugin_support::{DynamicsExtendedParams, MAX_AUDIO_CHANNELS};

#[derive(Clone, Lens)]
struct EditorData {
    params: Arc<GregChildParams>,
}

impl Model for EditorData {}

#[derive(Enum, Debug, PartialEq, Eq, Clone, Copy)]
#[allow(clippy::upper_case_acronyms)]
enum TimeConstantSelection {
    #[id = "i"]
    #[name = "I"]
    I,
    #[id = "ii"]
    #[name = "II"]
    II,
    #[id = "iii"]
    #[name = "III"]
    III,
    #[id = "iv"]
    #[name = "IV"]
    IV,
    #[id = "v"]
    #[name = "V"]
    V,
    #[id = "vi"]
    #[name = "VI"]
    VI,
}

impl From<TimeConstantSelection> for TimeConstant {
    fn from(value: TimeConstantSelection) -> Self {
        match value {
            TimeConstantSelection::I => Self::I,
            TimeConstantSelection::II => Self::II,
            TimeConstantSelection::III => Self::III,
            TimeConstantSelection::IV => Self::IV,
            TimeConstantSelection::V => Self::V,
            TimeConstantSelection::VI => Self::VI,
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

#[derive(Params)]
struct GregChildParams {
    #[id = "input"]
    input: FloatParam,
    #[id = "threshold"]
    threshold: FloatParam,
    #[id = "output"]
    output: FloatParam,
    #[id = "time_constant"]
    time_constant: EnumParam<TimeConstantSelection>,
    #[id = "stereo_link"]
    stereo_link: BoolParam,
    #[id = "oversampling"]
    oversampling: EnumParam<Oversampling>,
    #[id = "tube_drive"]
    tube_drive: FloatParam,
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
    #[id = "dc_threshold"]
    dc_threshold: FloatParam,
    #[nested]
    dynamics: DynamicsExtendedParams,
}

impl Default for GregChildParams {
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
                -18.0,
                FloatRange::Linear {
                    min: -36.0,
                    max: 0.0,
                },
            )
            .with_unit(" dB"),
            output: FloatParam::new(
                "Output",
                0.0,
                FloatRange::Linear {
                    min: -24.0,
                    max: 24.0,
                },
            )
            .with_unit(" dB"),
            time_constant: EnumParam::new("Time Constant", TimeConstantSelection::I),
            stereo_link: BoolParam::new("Stereo Link", false),
            oversampling: EnumParam::new("Oversampling", Oversampling::X1),
            tube_drive: FloatParam::new(
                "Output Drive",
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
            dc_threshold: FloatParam::new(
                "DC Thresh",
                -36.0,
                FloatRange::Linear { min: -60.0, max: 0.0 },
            )
            .with_unit(" dB"),
            dynamics: DynamicsExtendedParams::default(),
        }
    }
}

struct GregChild {
    params: Arc<GregChildParams>,
    routing_matrix: core_dsp::core_dsp_modules::routing_matrix::RoutingMatrix,
    engines: [ChildEngine; MAX_AUDIO_CHANNELS],
    oversamplers: [Oversampler<f32>; plugin_support::MAX_AUDIO_CHANNELS],
    bypass_crossfades: [BypassCrossfade<f32>; plugin_support::MAX_AUDIO_CHANNELS],
    dry_delays: [LatencyDelay<f32, 32>; plugin_support::MAX_AUDIO_CHANNELS],
    sample_rate: f32,
    last_time_constant: TimeConstantSelection,
    last_oversampling: Oversampling,
    last_bypassed: bool,
    bypass_ramp_samples: u32,
    panic_protection: PanicProtection,
    metering: Metering,
    telemetry: Arc<GuiTelemetry>,
    analog_variance: AnalogVariance,
    thermal_drift: ThermalDrift,
}

impl Default for GregChild {
    fn default() -> Self {
        Self {
            params: Arc::new(GregChildParams::default()),
            routing_matrix: core_dsp::core_dsp_modules::routing_matrix::RoutingMatrix::default(),
            engines: array::from_fn(|_| ChildEngine::new(48_000.0)),
            oversamplers: [Oversampler::default(); plugin_support::MAX_AUDIO_CHANNELS],
            bypass_crossfades: [BypassCrossfade::default(); plugin_support::MAX_AUDIO_CHANNELS],
            dry_delays: [LatencyDelay::default(); plugin_support::MAX_AUDIO_CHANNELS],
            sample_rate: 0.0,
            last_time_constant: TimeConstantSelection::I,
            last_oversampling: Oversampling::X1,
            last_bypassed: false,
            bypass_ramp_samples: 1,
            panic_protection: PanicProtection::default(),
            metering: Metering::default(),
            telemetry: GuiTelemetry::new(true),
            analog_variance: AnalogVariance::from_seed(0x43_48_49_4C, 0.02, 0.001, 0.0),
            thermal_drift: ThermalDrift::new(),
        }
    }
}


impl Plugin for GregChild {
    const NAME: &'static str = "Greg 670 Tube";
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

        let time_constant = TimeConstant::from(self.params.time_constant.value());
        let oversampling = self.params.oversampling.value();
        let latency = Oversampler::<f32>::latency_samples(OversamplingFactor::from(oversampling));
        let delays_initialized = self
            .dry_delays
            .iter_mut()
            .all(|delay| delay.set_delay_samples(latency as usize));

        // Configure and initialize each per-channel engine; fail explicitly on error/false.
        let channel_count = audio_io_layout
            .main_input_channels
            .map(|channels| channels.get() as usize)
            .unwrap_or(1);
        let mut engines_initialized = true;
        for engine in &mut self.engines[..channel_count] {
            let params = greg_child_engine::ChildEngineParams {
                threshold_db: self.params.threshold.value() as f64,
                dc_threshold_db: self.params.dc_threshold.value() as f64,
                input_gain_db: 0.0,
                output_gain_db: 0.0,
                time_constant,
                sc_hpf_freq_hz: self.params.sidechain_frequency.value() as f64,
                tube_drive_db: 0.0,
                makeup_db: 0.0,
            };
            if engine.configure(params).is_err() {
                engines_initialized = false;
            }
            if !engine.initialize(self.sample_rate as f64) {
                engines_initialized = false;
            }
        }

        let initialized = engines_initialized && delays_initialized;
        if initialized {
            self.last_time_constant = self.params.time_constant.value();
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

            self.thermal_drift.configure(self.sample_rate as f64);
        }
        initialized
    }

    fn reset(&mut self) {
        for engine in &mut self.engines {
            engine.reset();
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
            "Greg Child",
            self.telemetry.clone(),
            move |cx| {
                // MAIN — hardware 670: Input | Threshold | Time Constant | DC Thresh | AnalogVuMeter
                let tel_main = tel.clone();
                HStack::new(cx, move |cx| {
                    RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.input, KnobSize::Large, KnobStyle::ClassicChickenHead)
                        .width(Pixels(84.0)).height(Pixels(108.0));
                    RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.threshold, KnobSize::Large, KnobStyle::ClassicChickenHead)
                        .width(Pixels(84.0)).height(Pixels(108.0));
                    EnumSwitch::new(cx, EditorData::params, |p| &p.time_constant).width(Pixels(110.0)).height(Pixels(34.0));
                    RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.dc_threshold, KnobSize::Medium, KnobStyle::ClassicChickenHead)
                        .width(Pixels(64.0)).height(Pixels(88.0));
                    Label::new(cx, "").width(Stretch(1.0));
                    AnalogVuMeter { telemetry: tel_main.clone(), is_output: false }.build(cx, |_| {}).width(Pixels(116.0)).height(Pixels(52.0));
                }).height(Pixels(220.0)).child_space(Pixels(8.0)).width(Stretch(1.0)).background_color(Color::rgb(55, 65, 55)).child_space(Pixels(6.0));
            },
            move |cx| {
                ToggleSwitch::new(cx, EditorData::params, |p| &p.stereo_link);
                ToggleSwitch::new(cx, EditorData::params, |p| &p.invert_left);
                ToggleSwitch::new(cx, EditorData::params, |p| &p.invert_right);
                ToggleSwitch::new(cx, EditorData::params, |p| &p.external_sidechain);
                ToggleSwitch::new(cx, EditorData::params, |p| &p.sidechain_filter_enabled);
                ToggleSwitch::new(cx, EditorData::params, |p| &p.sidechain_listen);
                EnumSwitch::new(cx, EditorData::params, |p| &p.sidechain_filter);
                RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.sidechain_frequency, KnobSize::Large, KnobStyle::ClassicChickenHead);
                RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.sidechain_q, KnobSize::Small, KnobStyle::ClassicChickenHead);
                RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.sidechain_gain, KnobSize::Small, KnobStyle::ClassicChickenHead);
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
                    return ProcessStatus::Error("Greg Child latency exceeds dry delay storage");
                }
            }
            self.last_oversampling = oversampling;
            context.set_latency_samples(latency);
        }

        let bypassed = self.params.bypass.value();
        if bypassed != self.last_bypassed {
            for crossfade in &mut self.bypass_crossfades {
                crossfade.set_bypassed(bypassed, self.bypass_ramp_samples);
            }
            self.last_bypassed = bypassed;
        }

        let input_gain = util::db_to_gain(self.params.input.value());
        let output_gain = util::db_to_gain(self.params.output.value());
        let factor = OversamplingFactor::from(oversampling);
        let drive = 1.0 + 0.2 * (util::db_to_gain(self.params.tube_drive.value()) - 1.0);
        let _use_external = self.params.external_sidechain.value() || self.params.sidechain_listen.value();
        let _external_sidechain = aux
            .inputs
            .first_mut()
            .map(|sidechain| sidechain.as_slice_immutable());

        self.metering.begin_block();
        let protection_result = self.panic_protection.run(|| {
            let mut frame_index = 0;
            for mut frame in buffer.iter_samples() {
                let _channel_count = frame.len();

                // Compute detection keys per channel.
                // Use external sidechain if active (sidechain_listen or external_sidechain),
                // otherwise use main signal absolute level.
                let mut keys = [0.0_f32; MAX_AUDIO_CHANNELS];
                for (channel, sample) in frame.iter_mut().enumerate() {
                    let mut raw = finite(*sample);
                    if (channel == 0 && self.params.invert_left.value())
                        || (channel == 1 && self.params.invert_right.value())
                    {
                        raw = -raw;
                    }
                    let driven = raw * input_gain;

                    // Try external sidechain key first
                    let external_key = _external_sidechain.as_ref().and_then(|channels| {
                        self.routing_matrix
                            .sidechain_channel(channel, channels.len())
                            .and_then(|sc_ch| channels.get(sc_ch))
                            .and_then(|samples| samples.get(frame_index))
                            .copied()
                            .filter(|v| v.is_finite())
                    });

                    keys[channel] = external_key.unwrap_or_else(|| driven.abs());
                }

                // Link channels when stereo_link is enabled (>=2 channels): broadcast RMS key.
                if self.params.stereo_link.value() && _channel_count > 1 {
                    let n = _channel_count as f32;
                    let sum_sq: f32 = keys[0.._channel_count].iter().map(|k| k * k).sum();
                    let rms_key = (sum_sq / n).sqrt();
                    for key in keys.iter_mut().take(_channel_count) {
                        *key = rms_key;
                    }
                }

                for (channel, sample) in frame.iter_mut().enumerate() {
                    let mut raw = finite(*sample);
                    if (channel == 0 && self.params.invert_left.value())
                        || (channel == 1 && self.params.invert_right.value())
                    {
                        raw = -raw;
                    }
                    let driven = raw * input_gain;

                    // Delegate compression / Vari-Mu / transformer / PSU sag to the per-channel ChildEngine.
                    let engine = &mut self.engines[channel];
                    let compressed = engine.process_with_key(
                        driven as f64,
                        keys[channel] as f64,
                    ) as f32;
                    let gr_db = engine.gain_reduction_db();

                    if self.params.sidechain_listen.value() {
                        *sample = keys[channel];
                        self.metering.record_sample(raw, *sample, 0.0);
                        continue;
                    }

                    // Output gain + oversampled tube saturation.
                    let wet = compressed * output_gain;
                    let oversampler = &mut self.oversamplers[channel];
                    let wet = oversampler.process(wet, factor, |value| tube_saturate(value, drive));

                    // Dry delay compensation + bypass crossfade + analog variance drift.
                    let dry = self.dry_delays[channel].process(driven);
                    let drift = if channel == 0 {
                        self.analog_variance.left_gain
                    } else {
                        self.analog_variance.right_gain
                    };
                    *sample = finite(self.bypass_crossfades[channel].process(dry, wet * drift as f32));

                    // Telemetria: registra il GR effettivo (con envelope) per il canale.
                    let gr_for_meter = if gr_db.is_finite() { gr_db.clamp(0.0, 60.0) as f32 } else { 0.0 };
                    self.metering.record_sample(raw, *sample, gr_for_meter);
                    self.telemetry.push_in_peak(channel, raw);
                    self.telemetry.push_out_peak(channel, *sample);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_constructors() {
        let plugin = GregChild::default();
        drop(plugin);
    }

    #[test]
    fn test_zero_silence_at_rest() {
        // Verify engine silence: 0.0 in -> 0.0 out.
        let mut engine = ChildEngine::new(48000.0);
        let params = greg_child_engine::ChildEngineParams::default();
        engine.configure(params).expect("configure should succeed");
        assert!(engine.initialize(48000.0), "initialize should succeed");
        let mut result;
        for _ in 0..64 {
            result = engine.process(0.0, None, false);
            assert_eq!(result, 0.0, "silence must map to silence");
        }
    }
}

core_dsp::export_greg_plugin!(
    GregChild,
    "com.greg.audio.greg-child",
    "Variable-mu tube compressor with six time constants and stereo-link or dual-mono detection",
    compressor
);
