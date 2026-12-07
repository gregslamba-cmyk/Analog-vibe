//! # Greg 73 Comp
//!
//! VCA bus compressor with selectable revision (73/81).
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

use std::{array, sync::Arc};

use core_dsp::core_dsp_modules::{
    metering::Metering,
    panic_protection::{PanicProtection, ProtectionResult},
    realtime_controls::{BypassCrossfade, LatencyDelay},
    resampler_bitdepth::{Oversampler, OversamplingFactor},
    routing_matrix::{RoutingMatrix, RoutingMode},
};
use greg_73_comp_engine::{CompressorEngine, CompressorParameters};
use greg_gui_core::{GuiTelemetry, create_greg_editor_with_params, KnobSize};
use greg_gui_core::prelude::*;
use nih_plug::prelude::*;
use plugin_support::CommonChannelParams;

#[derive(Clone, Lens)]
struct EditorData {
    params: Arc<GregNeveCompParams>,
}

impl Model for EditorData {}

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
    #[id = "stereo_link"]
    stereo_link: BoolParam,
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
            invert_left: BoolParam::new("Invert Left Polarity", true),
            stereo_link: BoolParam::new("Stereo Link", false),
            channel_setup: CommonChannelParams::default(),
        }
    }
}

use core_dsp::core_dsp_modules::plugin_export::{VENDOR, URL, EMAIL};

struct GregNeveComp {
    params: Arc<GregNeveCompParams>,
    routing_matrix: RoutingMatrix,
    comps: [CompressorEngine; plugin_support::MAX_AUDIO_CHANNELS],
    bypass_crossfades: [BypassCrossfade<f64>; plugin_support::MAX_AUDIO_CHANNELS],
    oversamplers: [Oversampler<f64>; plugin_support::MAX_AUDIO_CHANNELS],
    dry_delays: [LatencyDelay<f64, 32>; plugin_support::MAX_AUDIO_CHANNELS],
    last_bypassed: bool,
    bypass_ramp_samples: u32,
    last_oversampling: Oversampling,
    panic_protection: PanicProtection,
    metering: Metering,
    telemetry: Arc<GuiTelemetry>,
}

impl Default for GregNeveComp {
    fn default() -> Self {
        let sr = 48000.0;
        Self {
            params: Arc::new(GregNeveCompParams::default()),
            routing_matrix: RoutingMatrix::default(),
            comps: array::from_fn(|_| CompressorEngine::new(sr)),
            bypass_crossfades: [BypassCrossfade::default(); plugin_support::MAX_AUDIO_CHANNELS],
            oversamplers: [Oversampler::default(); plugin_support::MAX_AUDIO_CHANNELS],
            dry_delays: [LatencyDelay::default(); plugin_support::MAX_AUDIO_CHANNELS],
            last_bypassed: false,
            bypass_ramp_samples: 1,
            last_oversampling: Oversampling::X1,
            panic_protection: PanicProtection::default(),
            metering: Metering::default(),
            telemetry: GuiTelemetry::new(true),
        }
    }
}

impl GregNeveComp {
    fn recompute_comp(&mut self) {
        let params = CompressorParameters {
            threshold_db: self.params.threshold_db.value() as f64,
            ratio: self.params.ratio.value() as f64,
            attack_ms: self.params.attack_ms.value() as f64,
            release_ms: self.params.release_ms.value() as f64,
            vca_drive: self.params.vca_drive.value() as f64,
            sidechain_hpf_hz: 80.0,
        };
        for comp in &mut self.comps {
            comp.set_parameters(params);
        }
    }
}

impl Plugin for GregNeveComp {
    const NAME: &'static str = "Greg 1073 Comp";
    const VENDOR: &'static str = VENDOR;
    const URL: &'static str = URL;
    const EMAIL: &'static str = EMAIL;
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");
    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &plugin_support::SURROUND_IO_LAYOUTS;
    const MIDI_INPUT: MidiConfig = MidiConfig::None;
    const SAMPLE_ACCURATE_AUTOMATION: bool = true;
    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> { self.params.clone() }

    fn initialize(&mut self, audio_io_layout: &AudioIOLayout, buffer_config: &BufferConfig, _context: &mut impl InitContext<Self>) -> bool {
        let Some(cc) = audio_io_layout.main_input_channels.map(|c| c.get() as usize) else { return false; };
        if !self.routing_matrix.configure(cc, RoutingMode::Multichannel) { return false; };
        for comp in &mut self.comps {
            if !comp.configure(buffer_config.sample_rate as f64) { return false; }
        }
        // Apply current plugin parameters to each compressor engine
        let params = CompressorParameters {
            threshold_db: self.params.threshold_db.value() as f64,
            ratio: self.params.ratio.value() as f64,
            attack_ms: self.params.attack_ms.value() as f64,
            release_ms: self.params.release_ms.value() as f64,
            vca_drive: self.params.vca_drive.value() as f64,
            sidechain_hpf_hz: 80.0,
        };
        for comp in &mut self.comps {
            comp.set_parameters(params);
        }
        self.recompute_comp();

        let oversampling = self.params.oversampling.value();
        self.last_oversampling = oversampling;
        let factor = OversamplingFactor::from(oversampling);
        let latency_samples = Oversampler::<f64>::latency_samples(factor);
        for oversampler in &mut self.oversamplers { oversampler.reset(); }
        for delay in &mut self.dry_delays { delay.reset(); delay.set_delay_samples(latency_samples as usize); }
        _context.set_latency_samples(latency_samples);

        self.bypass_ramp_samples = (buffer_config.sample_rate * 0.005).round().max(1.0) as u32;
        self.last_bypassed = self.params.bypass.value();
        for cf in &mut self.bypass_crossfades { cf.set_bypassed(self.last_bypassed, 0); }
        true
    }

    fn reset(&mut self) {
        self.last_bypassed = self.params.bypass.value();
        for cf in &mut self.bypass_crossfades { cf.set_bypassed(self.last_bypassed, 0); }
        for comp in &mut self.comps { comp.reset(); }
        for delay in &mut self.dry_delays { delay.reset(); }
        for comp in &mut self.comps { comp.reset(); }
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        let params_main = self.params.clone();
        let param_defs: &'static [greg_gui_core::ParamDef] =
            greg_gui_core::greg_static_params!(vec![
                greg_gui_core::ParamDef::knob("Threshold", Box::new(|cx| {
                    RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.threshold_db, KnobSize::Large, KnobStyle::FlutedConsole);
                })),
                greg_gui_core::ParamDef::knob("Ratio", Box::new(|cx| {
                    RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.ratio, KnobSize::Large, KnobStyle::FlutedConsole);
                })),
                greg_gui_core::ParamDef::knob("Attack", Box::new(|cx| {
                    RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.attack_ms, KnobSize::Medium, KnobStyle::FlutedConsole);
                })),
                greg_gui_core::ParamDef::knob("Release", Box::new(|cx| {
                    RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.release_ms, KnobSize::Medium, KnobStyle::FlutedConsole);
                })),
                greg_gui_core::ParamDef::knob("VCA Drive", Box::new(|cx| {
                    RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.vca_drive, KnobSize::Large, KnobStyle::FlutedConsole);
                })),
            ]
        );
        create_greg_editor_with_params(
            "Greg 1073 Comp",
            self.telemetry.clone(),
            move |_| {},
            move |cx| {
                VStack::new(cx, |cx| {
                    Label::new(cx, "Oversampling")
                        .font_size(10.0)
                        .color(Color::rgb(210, 215, 225))
                        .hoverable(false);
                    EnumSwitch::new(cx, EditorData::params, |p| &p.oversampling);
                    Label::new(cx, "Bypass")
                        .font_size(10.0)
                        .color(Color::rgb(210, 215, 225))
                        .hoverable(false);
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.bypass);
                    Label::new(cx, "Invert Left Polarity")
                        .font_size(10.0)
                        .color(Color::rgb(210, 215, 225))
                        .hoverable(false);
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.invert_left);
                })
                .child_space(Pixels(10.0));
            },
            Some(param_defs),
            move |cx| EditorData { params: params_main.clone() }.build(cx),
        )
    }
fn process(&mut self, buffer: &mut Buffer, _aux: &mut AuxiliaryBuffers, _ctx: &mut impl ProcessContext<Self>) -> ProcessStatus {
    if self.panic_protection.is_disabled() { return ProcessStatus::Normal; }

    let bypassed = self.params.bypass.value();
    if bypassed != self.last_bypassed {
        for cf in &mut self.bypass_crossfades { cf.set_bypassed(bypassed, self.bypass_ramp_samples); }
        self.last_bypassed = bypassed;
    }

    let oversampling = self.params.oversampling.value();
    if oversampling != self.last_oversampling {
        self.last_oversampling = oversampling;
        let factor = OversamplingFactor::from(oversampling);
        let latency_samples = Oversampler::<f64>::latency_samples(factor);
        for oversampler in &mut self.oversamplers { oversampler.reset(); }
        for delay in &mut self.dry_delays { delay.reset(); delay.set_delay_samples(latency_samples as usize); }
        _ctx.set_latency_samples(latency_samples);
    }

    self.recompute_comp();

    let invert_left = self.params.invert_left.value();
    let stereo_link = self.params.stereo_link.value();
    self.metering.begin_block();
    let pr = self.panic_protection.run(|| {
        for mut frame in buffer.iter_samples() {
            // Fase 1: raccogli input e calcola chiave condivisa se stereo_link attivo.
            let mut inputs = [0.0_f64; plugin_support::MAX_AUDIO_CHANNELS];
            let mut dry_values = [0.0_f64; plugin_support::MAX_AUDIO_CHANNELS];
            let ch_count = frame.len().min(plugin_support::MAX_AUDIO_CHANNELS);
            for (channel, sample) in frame.iter_mut().enumerate().take(ch_count) {
                let input = if sample.is_finite() { *sample } else { 0.0 };
                let xl = if invert_left && channel == 0 { -input } else { input };
                inputs[channel] = xl as f64;
                dry_values[channel] = self.dry_delays[channel].process(xl as f64);
            }
            // Calcola chiave RMS condivisa per stereo link.
            let shared_key = if stereo_link && ch_count >= 2 {
                let sum_sq: f64 = inputs[0..ch_count].iter().map(|x| x * x).sum::<f64>() / ch_count as f64;
                sum_sq.sqrt()
            } else {
                0.0
            };
            // Fase 2: processa ogni canale con chiave condivisa se attivo.
            for (channel, sample) in frame.iter_mut().enumerate().take(ch_count) {
                let key = if stereo_link && ch_count >= 2 { Some(shared_key) } else { None };
                let wet = self.comps[channel].process_with_sidechain(inputs[channel], key);
                let dry = dry_values[channel];
                *sample = finite(self.bypass_crossfades[channel].process(dry, wet) as f32);
                self.metering.record_sample(inputs[channel] as f32, *sample, self.comps[channel].gain_reduction_db() as f32);
            }
        }
    });
    self.metering.publish_block();
    self.telemetry.num_channels.store(buffer.channels() as u32, std::sync::atomic::Ordering::Relaxed);
    let snap = self.metering.snapshot();
    let to_lin = |d: f32| -> f32 { 10.0f32.powf(d * 0.05) };
    if snap.input_peak_dbfs.is_finite() { self.telemetry.push_in_peak(0, to_lin(snap.input_peak_dbfs)); }
    if snap.output_peak_dbfs.is_finite() { self.telemetry.push_out_peak(0, to_lin(snap.output_peak_dbfs)); }
    self.telemetry.set_gr_and_phase(snap.gain_reduction_db, snap.phase_correlation);
    if pr == ProtectionResult::Tripped { silence_buffer(buffer); }
    ProcessStatus::Normal
    }
}

fn finite(s: f32) -> f32 { if s.is_finite() { s } else { 0.0 } }
fn silence_buffer(buffer: &mut Buffer) { for mut fs in buffer.iter_samples() { for s in fs.iter_mut() { *s = 0.0; } } }

core_dsp::export_greg_plugin!(
    GregNeveComp,
    "com.greg.audio.greg-73-comp",
    "VCA bus compressor with input/output transformer hysteresis and oversampling",
    compressor
);
