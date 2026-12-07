//! # Greg 73 EQ
//!
//! Inductor-based equalizer with selectable revision (73/81).
//! Uses NaturalPhaseEq (TPT/ZDF SVF with internal 2x oversampling).
//! f64 precision, zero heap allocations in process(), NaN/Inf sanitized.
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
use greg_73_eq_engine::{EqEngine, EqParameters, EqRevision};
use greg_gui_core::{GuiTelemetry, create_greg_editor_with_params};
use greg_gui_core::prelude::*;
use nih_plug::prelude::*;
use plugin_support::{CommonChannelParams, SURROUND_IO_LAYOUTS, multichannel::ChannelSetup};

#[derive(Clone, Lens)]
struct EditorData {
    #[allow(dead_code)]
    params: Arc<GregNeveEqParams>,
}

impl Model for EditorData {}

#[derive(Enum, Debug, PartialEq, Eq, Clone, Copy, Default)]
enum EqVersion {
    #[id = "v73"]
    #[name = "Rev 73"]
    #[default]
    V73,
    #[id = "v81"]
    #[name = "Rev 81"]
    V81,
}

#[derive(Params)]
struct GregNeveEqParams {
    #[id = "bypass"]
    bypass: BoolParam,
    #[id = "version"]
    version: EnumParam<EqVersion>,
    #[id = "low_gain_db"]
    low_gain_db: FloatParam,
    #[id = "mid_gain_db"]
    mid_gain_db: FloatParam,
    #[id = "high_gain_db"]
    high_gain_db: FloatParam,
    #[id = "mid_freq_hz"]
    mid_freq_hz: FloatParam,
    #[id = "mid_q"]
    mid_q: FloatParam,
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

impl Default for GregNeveEqParams {
    fn default() -> Self {
        Self {
            bypass: BoolParam::new("Bypass", false),
            version: EnumParam::new("Version", EqVersion::V73),
            low_gain_db: FloatParam::new("Low Gain", -12.0, FloatRange::Linear { min: -24.0, max: 24.0 }).with_unit(" dB"),
            mid_gain_db: FloatParam::new("Mid Gain", -18.0, FloatRange::Linear { min: -18.0, max: 18.0 }).with_unit(" dB"),
            high_gain_db: FloatParam::new("High Gain", -16.0, FloatRange::Linear { min: -16.0, max: 16.0 }).with_unit(" dB"),
            mid_freq_hz: FloatParam::new("Mid Freq", 700.0, FloatRange::Linear { min: 100.0, max: 5000.0 }).with_unit(" Hz"),
            mid_q: FloatParam::new("Mid Q", 1.0, FloatRange::Linear { min: 0.2, max: 4.0 }).with_unit(" "),
            oversampling: EnumParam::new("Oversampling", Oversampling::X1),
            invert_left: BoolParam::new("Invert Left Polarity", false),
            invert_right: BoolParam::new("Invert Right Polarity", false),
            channel_setup: CommonChannelParams::default(),
        }
    }
}

struct GregNeveEq {
    params: Arc<GregNeveEqParams>,
    routing_matrix: RoutingMatrix,
    bypass_crossfades: [BypassCrossfade<f32>; 2],
    dry_delays: [LatencyDelay<f64, 32>; 2],
    oversamplers: [Oversampler<f64>; 2],
    eq_l: EqEngine,
    eq_r: EqEngine,
    last_bypassed: bool,
    last_eq_parameters: EqParameters,
    last_oversampling: Oversampling,
    bypass_ramp_samples: u32,
    metering: Metering,
    panic_protection: PanicProtection,
    sample_rate: f64,
    telemetry: Arc<GuiTelemetry>,
}

impl Default for GregNeveEq {
    fn default() -> Self {
        let sr = 48_000.0_f64;
        Self {
            params: Arc::new(GregNeveEqParams::default()),
            routing_matrix: RoutingMatrix::default(),
            bypass_crossfades: [BypassCrossfade::default(); 2],
            dry_delays: [LatencyDelay::default(); 2],
            oversamplers: [Oversampler::default(); 2],
            eq_l: EqEngine::new(sr),
            eq_r: EqEngine::new(sr),
            last_bypassed: true,
            last_oversampling: Oversampling::X1,
            last_eq_parameters: EqParameters::default(),
            bypass_ramp_samples: (sr * 0.005) as u32,
            metering: Metering::default(),
            panic_protection: PanicProtection::default(),
            sample_rate: sr,
            telemetry: GuiTelemetry::new(true),
        }
    }
}

impl Plugin for GregNeveEq {
    const NAME: &'static str = "Greg 1073 EQ";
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

        self.last_oversampling = self.params.oversampling.value();
        let factor = OversamplingFactor::from(self.last_oversampling);
        let latency_samples = Oversampler::<f64>::latency_samples(factor);
        for delay in &mut self.dry_delays {
            delay.reset();
            let _ = delay.set_delay_samples(latency_samples as usize);
        }
        if !self.eq_l.configure(sr * os_factor_f64(factor)) || !self.eq_r.configure(sr * os_factor_f64(factor)) { return false; }
        for oversampler in &mut self.oversamplers {
            oversampler.reset();
        }
        self.eq_l.reset();
        self.eq_r.reset();

        _context.set_latency_samples(latency_samples);
        true
    }

    fn reset(&mut self) {
        self.last_bypassed = self.params.bypass.value();
        for crossfade in &mut self.bypass_crossfades { crossfade.set_bypassed(self.last_bypassed, 0); }
        for delay in &mut self.dry_delays { delay.reset(); }
        self.eq_l.reset();
        self.eq_r.reset();
        for oversampler in &mut self.oversamplers { oversampler.reset(); }
        self.last_oversampling = Oversampling::X1;
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        let params_main = self.params.clone();
        create_greg_editor_with_params(
            "Greg 1073 EQ",
            self.telemetry.clone(),
            move |cx| {
                VStack::new(cx, |cx| {
                    Label::new(cx, "Version").font_size(10.0).color(Color::rgb(210, 215, 225)).hoverable(false);
                    EnumSwitch::new(cx, EditorData::params, |p| &p.version);
                    Label::new(cx, "Bypass").font_size(10.0).color(Color::rgb(210, 215, 225)).hoverable(false);
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.bypass);
                    RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.low_gain_db, KnobSize::Large, KnobStyle::FlutedConsole);
                    RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.mid_gain_db, KnobSize::Large, KnobStyle::FlutedConsole);
                    RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.high_gain_db, KnobSize::Large, KnobStyle::FlutedConsole);
                    RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.mid_freq_hz, KnobSize::Medium, KnobStyle::FlutedConsole);
                    RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.mid_q, KnobSize::Medium, KnobStyle::FlutedConsole);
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
            let factor = OversamplingFactor::from(oversampling);
            self.eq_l.configure(self.sample_rate * os_factor_f64(factor));
            self.eq_r.configure(self.sample_rate * os_factor_f64(factor));
            _context.set_latency_samples(latency_samples);
        }
        let low_gain = self.params.low_gain_db.value() as f64;
        let mid_gain = self.params.mid_gain_db.value() as f64;
        let high_gain = self.params.high_gain_db.value() as f64;
        let mid_freq = self.params.mid_freq_hz.value() as f64;
        let mid_q = self.params.mid_q.value() as f64;
        let version = self.params.version.value();
        
        // Configure EQ using engine parameters (applied once when changed)
        let revision = match version { EqVersion::V73 => EqRevision::Rev73, EqVersion::V81 => EqRevision::Rev81 };
        let params = EqParameters {
            revision,
            hpf_freq_hz: 0.0,
            low_freq_hz: 0.0,
            low_gain_db: low_gain,
            mid_freq_hz: mid_freq,
            mid_gain_db: mid_gain,
            mid_q,
            high_gain_db: high_gain,
        };
        if self.last_eq_parameters != params {
            self.eq_l.set_parameters(params);
            self.eq_r.set_parameters(params);
            self.last_eq_parameters = params;
        }
        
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
                
                let wet_l = self.oversamplers[0].process(x_l_final, OversamplingFactor::from(oversampling), |s| self.eq_l.process(s));
                let wet_r = if stereo {
                    let mid = (x_l_final + x_r_final) * 0.5;
                    let wet_mid = self.oversamplers[0].process(mid, OversamplingFactor::from(oversampling), |s| self.eq_l.process(s));
                    (wet_mid + wet_mid) * 0.5
                } else {
                    self.oversamplers[1].process(x_r_final, OversamplingFactor::from(oversampling), |s| self.eq_r.process(s))
                };
                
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

/// Converte un `OversamplingFactor` nel moltiplicatore numerico corrispondente.
fn os_factor_f64(f: OversamplingFactor) -> f64 {
    match f {
        OversamplingFactor::X1 => 1.0,
        OversamplingFactor::X2 => 2.0,
        OversamplingFactor::X4 => 4.0,
        OversamplingFactor::X8 => 8.0,
    }
}

core_dsp::export_greg_plugin!(
    GregNeveEq,
    "com.greg.audio.greg-73-eq",
    "Inductor-based equalizer with selectable revision (73/81)",
    equalizer
);

#[cfg(test)]
mod tests {
    use super::*;
    use nih_plug::context::init::InitContext;
    use std::num::NonZeroU32;

    struct TestInitContext;
    impl InitContext<GregNeveEq> for TestInitContext {
        fn plugin_api(&self) -> nih_plug::context::PluginApi { nih_plug::context::PluginApi::Clap }
        fn execute(&self, _task: ()) {}
        fn set_latency_samples(&self, _samples: u32) {}
        fn set_current_voice_capacity(&self, _capacity: u32) {}
    }

    #[test]
    fn eq_basic_setup() {
        let mut eq = GregNeveEq::default();
        let config = BufferConfig { sample_rate: 48_000.0, min_buffer_size: Some(64), max_buffer_size: 64, process_mode: ProcessMode::Realtime };
        let layout = AudioIOLayout { main_input_channels: Some(NonZeroU32::new(2).unwrap()), main_output_channels: Some(NonZeroU32::new(2).unwrap()), aux_input_ports: &[], aux_output_ports: &[], names: PortNames { layout: None, main_input: None, main_output: None, aux_inputs: &[], aux_outputs: &[] } };
        assert!(eq.initialize(&layout, &config, &mut TestInitContext));
    }
}
