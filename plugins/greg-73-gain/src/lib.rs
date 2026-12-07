//! # Greg 73 Gain
//!
//! Transformer-coupled discrete Class-A preamplifier with selectable revision.
//! Implements: Input Transformer -> Gain -> Valve (2nd harmonic) -> Output Transformer.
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
    metering::Metering,
    panic_protection::{PanicProtection, ProtectionResult},
    realtime_controls::{BypassCrossfade, LatencyDelay},
    resampler_bitdepth::{Oversampler, OversamplingFactor},
    routing_matrix::{RoutingMatrix, RoutingMode},
};
use greg_73_gain_engine::{PreampEngine, PreampRevision};
use greg_gui_core::{GuiTelemetry, create_greg_editor_with_params};
use greg_gui_core::prelude::*;
use nih_plug::prelude::*;
use plugin_support::{CommonChannelParams, SURROUND_IO_LAYOUTS, multichannel::ChannelSetup};

#[derive(Clone, Lens)]
struct EditorData {
    #[allow(dead_code)]
    params: Arc<GregNeveGainParams>,
}

impl Model for EditorData {}

#[derive(Enum, Debug, PartialEq, Eq, Clone, Copy, Default)]
enum PreampVersion {
    #[id = "v73"]
    #[name = "Rev 73"]
    #[default]
    V73,
    #[id = "v81"]
    #[name = "Rev 81"]
    V81,
}



#[derive(Params)]
struct GregNeveGainParams {
    #[id = "bypass"]
    bypass: BoolParam,
    #[id = "version"]
    version: EnumParam<PreampVersion>,
    #[id = "gain_db"]
    gain_db: FloatParam,
    #[id = "valve_drive"]
    valve_drive: FloatParam,
    #[id = "output_level_db"]
    output_level_db: FloatParam,
    #[id = "analog_drift"]
    analog_drift: FloatParam,
    #[id = "Oversampling"]
    oversampling: EnumParam<Oversampling>,
    #[id = "invert_left"]
    invert_left: BoolParam,
    #[id = "invert_right"]
    invert_right: BoolParam,
    #[nested]
    channel_setup: CommonChannelParams,
}

#[derive(Enum, Debug, PartialEq, Eq, Clone, Copy, Default)]
enum Oversampling {
    #[id = "1x"]
    #[name = "1x"]
    #[default]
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
            Oversampling::X1 => OversamplingFactor::X1,
            Oversampling::X2 => OversamplingFactor::X2,
            Oversampling::X4 => OversamplingFactor::X4,
            Oversampling::X8 => OversamplingFactor::X8,
        }
    }
}

impl Default for GregNeveGainParams {
    fn default() -> Self {
        Self {
            bypass: BoolParam::new("Bypass", false),
            version: EnumParam::new("Version", PreampVersion::V73),
            gain_db: FloatParam::new("Gain", 0.0, FloatRange::Linear { min: -24.0, max: 24.0 }).with_unit(" dB"),
            valve_drive: FloatParam::new("Valve Drive", 1.0, FloatRange::Linear { min: 1.0, max: 16.0 }),
            output_level_db: FloatParam::new("Output Level", 0.0, FloatRange::Linear { min: -12.0, max: 12.0 }).with_unit(" dB"),
            analog_drift: FloatParam::new("Analog Drift", 0.0, FloatRange::Linear { min: 0.0, max: 1.0 }),
            oversampling: EnumParam::new("Oversampling", Oversampling::X1),
            invert_left: BoolParam::new("Invert Left Polarity", false),
            invert_right: BoolParam::new("Invert Right Polarity", false),
            channel_setup: CommonChannelParams::default(),
        }
    }
}

struct GregNeveGain {
    params: Arc<GregNeveGainParams>,
    routing_matrix: RoutingMatrix,
    bypass_crossfades: [BypassCrossfade<f32>; 2],
    dry_delays: [LatencyDelay<f64, 32>; 2],
    oversamplers: [Oversampler<f64>; 2],
    preamp_l: PreampEngine,
    preamp_r: PreampEngine,
    last_bypassed: bool,
    last_oversampling: Oversampling,
    bypass_ramp_samples: u32,
    metering: Metering,
    panic_protection: PanicProtection,
    sample_rate: f64,
    telemetry: Arc<GuiTelemetry>,
}

impl Default for GregNeveGain {
    fn default() -> Self {
        let sr = 48_000.0_f64;
        Self {
            params: Arc::new(GregNeveGainParams::default()),
            routing_matrix: RoutingMatrix::default(),
            bypass_crossfades: [BypassCrossfade::default(); 2],
            dry_delays: [LatencyDelay::default(); 2],
            oversamplers: [Oversampler::default(); 2],
            preamp_l: PreampEngine::new(sr),
            preamp_r: PreampEngine::new(sr),
            last_bypassed: true,
            last_oversampling: Oversampling::X1,
            bypass_ramp_samples: (sr * 0.005) as u32,
            metering: Metering::default(),
            panic_protection: PanicProtection::default(),
            sample_rate: sr,
            telemetry: GuiTelemetry::new(true),
        }
    }
}

impl Plugin for GregNeveGain {
    const NAME: &'static str = "Greg 1073 Pre";
    const VENDOR: &'static str = core_dsp::core_dsp_modules::plugin_export::VENDOR;
    const URL: &'static str = core_dsp::core_dsp_modules::plugin_export::URL;
    const EMAIL: &'static str = core_dsp::core_dsp_modules::plugin_export::EMAIL;
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");
    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &SURROUND_IO_LAYOUTS;
    const MIDI_INPUT: MidiConfig = MidiConfig::None;
    const SAMPLE_ACCURATE_AUTOMATION: bool = true;
    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> { self.params.clone() }

    fn initialize(&mut self, _audio_io_layout: &AudioIOLayout, buffer_config: &BufferConfig, _context: &mut impl InitContext<Self>) -> bool {
        let sr = buffer_config.sample_rate as f64;
        if !sr.is_finite() || sr <= 0.0 { return false; }
        self.sample_rate = sr;
        self.bypass_ramp_samples = (sr * 0.005).round().max(1.0) as u32;
        self.last_bypassed = self.params.bypass.value();
        let stereo = self.params.channel_setup.channel_setup.value() == ChannelSetup::Stereo;
        self.routing_matrix.configure(2, if stereo { RoutingMode::Stereo } else { RoutingMode::Mono });
        let _ = self.preamp_l.configure(sr);
        let _ = self.preamp_r.configure(sr);
        
        // Oversampling setup
        self.last_oversampling = self.params.oversampling.value();
        let factor = OversamplingFactor::from(self.last_oversampling);
        let latency_samples = Oversampler::<f64>::latency_samples(factor);
        for delay in &mut self.dry_delays {
            delay.reset();
            let _ = delay.set_delay_samples(latency_samples as usize);
        }
        for oversampler in &mut self.oversamplers {
            oversampler.reset();
        }
        self.preamp_l.reset();
        self.preamp_r.reset();
        
        _context.set_latency_samples(latency_samples);
        true
    }

    fn reset(&mut self) {
        self.last_bypassed = self.params.bypass.value();
        for crossfade in &mut self.bypass_crossfades { crossfade.set_bypassed(self.last_bypassed, 0); }
        for delay in &mut self.dry_delays { delay.reset(); }
        self.preamp_l.reset();
        self.preamp_r.reset();
        for oversampler in &mut self.oversamplers { oversampler.reset(); }
        self.last_oversampling = Oversampling::X1;
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        let params_main = self.params.clone();
        create_greg_editor_with_params(
            "Greg 1073 Pre",
            self.telemetry.clone(),
            move |cx| {
                VStack::new(cx, |cx| {
                    Label::new(cx, "Version").font_size(10.0).color(Color::rgb(210, 215, 225)).hoverable(false);
                    EnumSwitch::new(cx, EditorData::params, |p| &p.version);
                    Label::new(cx, "Bypass").font_size(10.0).color(Color::rgb(210, 215, 225)).hoverable(false);
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.bypass);
                    RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.gain_db, KnobSize::Large, KnobStyle::FlutedConsole);
                    RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.valve_drive, KnobSize::Large, KnobStyle::FlutedConsole);
                    RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.output_level_db, KnobSize::Large, KnobStyle::FlutedConsole);
                    RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.analog_drift, KnobSize::Medium, KnobStyle::FlutedConsole);
                    EnumSwitch::new(cx, EditorData::params, |p| &p.oversampling);
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.invert_left);
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.invert_right);
                })
                .child_space(Pixels(8.0));
            },
            move |cx| {
                VStack::new(cx, |cx| {
                    Label::new(cx, "Advanced Parameters").font_size(12.0).color(Color::rgb(210, 215, 225)).bottom(Pixels(6.0));
                    EnumSwitch::new(cx, EditorData::params, |p| &p.oversampling).width(Pixels(115.0)).height(Pixels(24.0));
                    RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.analog_drift, KnobSize::Medium, KnobStyle::FlutedConsole).width(Pixels(115.0)).height(Pixels(24.0));
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.bypass).width(Pixels(115.0)).height(Pixels(24.0));
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.invert_left).width(Pixels(115.0)).height(Pixels(24.0));
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.invert_right).width(Pixels(115.0)).height(Pixels(24.0));
                }).child_space(Pixels(10.0));
            },
            None,
            move |cx| EditorData { params: params_main.clone() }.build(cx),
        )
    }

    fn process(&mut self, buffer: &mut Buffer, _aux: &mut AuxiliaryBuffers, _context: &mut impl ProcessContext<Self>) -> ProcessStatus {
        if self.panic_protection.is_disabled() { return ProcessStatus::Normal; }
        let bypassed = self.params.bypass.value();
        if bypassed != self.last_bypassed {
            for crossfade in &mut self.bypass_crossfades { crossfade.set_bypassed(bypassed, self.bypass_ramp_samples); }
            self.last_bypassed = bypassed;
        }
        let oversampling = self.params.oversampling.value();
        if oversampling != self.last_oversampling {
            let factor = OversamplingFactor::from(oversampling);
            let latency_samples = Oversampler::<f64>::latency_samples(factor);
            for oversampler in &mut self.oversamplers { oversampler.reset(); }
            for delay in &mut self.dry_delays {
                delay.reset();
                let _ = delay.set_delay_samples(latency_samples as usize);
            }
            self.last_oversampling = oversampling;
            _context.set_latency_samples(latency_samples);
            // Riconfigura i motori preamp con il sample rate effettivo (sr * os_factor)
            // affinché frequenze e guadagni restino coerenti a 1x/2x/4x/8x.
            let os_factor = match factor {
                OversamplingFactor::X1 => 1.0_f64,
                OversamplingFactor::X2 => 2.0_f64,
                OversamplingFactor::X4 => 4.0_f64,
                OversamplingFactor::X8 => 8.0_f64,
            };
            let effective_sr = self.sample_rate * os_factor;
            let _ = self.preamp_l.configure(effective_sr);
            let _ = self.preamp_r.configure(effective_sr);
        }
        let gain_db = self.params.gain_db.value() as f64;
        let valve_drive = self.params.valve_drive.value() as f64;
        let output_level_db = self.params.output_level_db.value() as f64;
        let analog_drift = (self.params.analog_drift.value() as f64).clamp(0.0, 1.0);
        let version = self.params.version.value();
        let revision = match version { PreampVersion::V73 => PreampRevision::Rev73, PreampVersion::V81 => PreampRevision::Rev81 };
        self.preamp_l.set_revision(revision);
        self.preamp_r.set_revision(revision);
        let stereo = self.params.channel_setup.channel_setup.value() == ChannelSetup::Stereo;
        self.metering.begin_block();
        let protection_result = self.panic_protection.run(|| {
            for mut frame in buffer.iter_samples() {
                let mut inputs = [0.0_f32; 2];
                for (ch, sample) in frame.iter_mut().enumerate() { if ch < 2 { inputs[ch] = *sample; } }
                let x_l = inputs[0] as f64;
                let x_r = inputs[1] as f64;
                let invert_left = self.params.invert_left.value();
                let x_l_final = if invert_left { -x_l } else { x_l };
                let x_r_final = if self.params.invert_right.value() { -x_r } else { x_r };
                let mut wet_l = self.preamp_l.process(x_l_final, gain_db, valve_drive, output_level_db);
                let mut wet_r = if stereo {
                    let mid = (x_l_final + x_r_final) * 0.5;
                    let wet_mid = self.preamp_l.process(mid, gain_db, valve_drive, output_level_db);
                    (wet_mid + wet_mid) * 0.5
                } else { self.preamp_r.process(x_r_final, gain_db, valve_drive, output_level_db) };
                // Applica analog_drift come modulazione di gain (±1% max).
                let drift_mod = 1.0 + (analog_drift - 0.5) * 0.02;
                wet_l *= drift_mod;
                wet_r *= drift_mod;
                let dry_l = self.dry_delays[0].process(x_l_final);
                let dry_r = self.dry_delays[1].process(x_r_final);
                let out_l_raw = self.bypass_crossfades[0].process(dry_l as f32, wet_l as f32);
                let out_r_raw = self.bypass_crossfades[1].process(dry_r as f32, wet_r as f32);
                let out_l = if out_l_raw.is_finite() { out_l_raw } else { 0.0_f32 };
                let out_r = if out_r_raw.is_finite() { out_r_raw } else { 0.0_f32 };
                for (ch, sample) in frame.iter_mut().enumerate() { match ch { 0 => *sample = out_l, 1 => *sample = out_r, _ => {} } }
                self.metering.record_sample(inputs[0], out_l, 0.0);
                self.metering.record_stereo_sample(out_l, out_r);
            }
        });
        self.metering.publish_block();
        self.telemetry.num_channels.store(self.routing_matrix.channel_count() as u32, Ordering::Relaxed);
        let snap = self.metering.snapshot();
        let to_linear = |dbfs: f32| -> f32 { 10.0_f32.powf(dbfs * 0.05) };
        if snap.input_peak_dbfs.is_finite() { self.telemetry.push_in_peak(0, to_linear(snap.input_peak_dbfs)); }
        if snap.output_peak_dbfs.is_finite() { self.telemetry.push_out_peak(0, to_linear(snap.output_peak_dbfs)); }
        self.telemetry.set_gr_and_phase(snap.gain_reduction_db, snap.phase_correlation);
        if matches!(protection_result, ProtectionResult::Tripped) { silence_buffer(buffer); }
        ProcessStatus::Normal
    }
}

fn silence_buffer(buffer: &mut Buffer) {
    for mut samples in buffer.iter_samples() { for sample in samples.iter_mut() { *sample = 0.0; } }
}

core_dsp::export_greg_plugin!(
    GregNeveGain,
    "com.greg.audio.greg-73-gain",
    "Discrete transformer-coupled Class-A preamplifier with selectable revision",
    utility
);

#[cfg(test)]
mod tests {
    use super::*;
    use nih_plug::context::init::InitContext;
    use std::num::NonZeroU32;

    struct TestInitContext;
    impl InitContext<GregNeveGain> for TestInitContext {
        fn plugin_api(&self) -> nih_plug::context::PluginApi { nih_plug::context::PluginApi::Clap }
        fn execute(&self, _task: ()) {}
        fn set_latency_samples(&self, _samples: u32) {}
        fn set_current_voice_capacity(&self, _capacity: u32) {}
    }

    #[test]
    fn preamp_basic_setup() {
        let mut preamp = GregNeveGain::default();
        let config = BufferConfig { sample_rate: 48_000.0, min_buffer_size: Some(64), max_buffer_size: 64, process_mode: ProcessMode::Realtime };
        let layout = AudioIOLayout { main_input_channels: Some(NonZeroU32::new(2).unwrap()), main_output_channels: Some(NonZeroU32::new(2).unwrap()), aux_input_ports: &[], aux_output_ports: &[], names: PortNames { layout: None, main_input: None, main_output: None, aux_inputs: &[], aux_outputs: &[] } };
        assert!(preamp.initialize(&layout, &config, &mut TestInitContext));
    }
}
