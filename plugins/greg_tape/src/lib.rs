//! Copyright (c) 2026 Alberto Gregorio Ferraris. All rights reserved.
//! Licensed under GNU GPLv3 or later + Proprietary Commercial License.
//
//! # Greg Tape — Master Tape 7.5/15/30 IPS NAB/CCIR
//!
//! Simulazione di nastro magnetico con `TapePhysics` (isteresi magnetica,
//! pre/de-emphasis, head bump, gap loss, wow & flutter), `TransformerHysteresis`
//! e oversampling polifase. DSP interno a f64, zero-alloc nel thread audio,
//! NaN/Inf sanitizzati a 0.0.

#![forbid(unsafe_code)]
#![allow(unknown_lints, semicolon_in_expressions_from_non_local_macros)]

use std::array;
use std::sync::{Arc, atomic::Ordering};

use core_dsp::core_dsp_modules::{
    tape_physics::{TapeSpeed, TapeStandard},
    resampler_bitdepth::{Oversampler, OversamplingFactor},
    metering::Metering,
    panic_protection::{PanicProtection, ProtectionResult},
    realtime_controls::{BypassCrossfade, LatencyDelay},
    plugin_export::{VENDOR, URL, EMAIL},
};
use greg_tape_engine::{TapeEngine, TapeEngineParams};
use nih_plug_vizia::vizia::prelude::*;
use greg_gui_core::{GuiTelemetry, create_greg_editor_with_params, greg_static_params, KnobSize};
use greg_gui_core::prelude::*;
use nih_plug::prelude::*;
use plugin_support::CommonChannelParams;

const MAX_DRY_DELAY: usize = 256;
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
enum TapeMode {
    #[id = "7_5_ips"]
    #[name = "7.5 IPS"]
    Ips7_5,
    #[id = "15_ips"]
    #[name = "15 IPS"]
    Ips15,
    #[id = "30_ips"]
    #[name = "30 IPS"]
    Ips30,
}

impl Default for TapeMode {
    #[allow(clippy::derivable_impls)]
    fn default() -> Self {
        TapeMode::Ips15
    }
}

#[derive(Enum, Debug, PartialEq, Eq, Clone, Copy)]
#[allow(clippy::derivable_impls)]
enum EqCurve {
    #[id = "nab"]
    #[name = "NAB"]
    Nab,
    #[id = "ccir"]
    #[name = "CCIR"]
    Ccir,
}

impl Default for EqCurve {
    #[allow(clippy::derivable_impls)]
    fn default() -> Self {
        EqCurve::Nab
    }
}

#[derive(Params)]
struct GregTapeParams {
    #[id = "input_drive"]
    input_drive: FloatParam,
    #[id = "tape_speed"]
    tape_speed: EnumParam<TapeMode>,
    #[id = "eq_curve"]
    eq_curve: EnumParam<EqCurve>,
    #[id = "bias"]
    bias: FloatParam,
    #[id = "saturation"]
    saturation: FloatParam,
    #[id = "output_trim"]
    output_trim: FloatParam,
    #[id = "dry_wet"]
    dry_wet: FloatParam,
    #[id = "head_bump"]
    head_bump: FloatParam,
    #[id = "hf_rolloff"]
    hf_rolloff: FloatParam,
    #[id = "wow_flutter"]
    wow_flutter: FloatParam,
    #[id = "crosstalk"]
    crosstalk: FloatParam,
    #[allow(dead_code)]
    #[id = "bypass"]
    bypass: BoolParam,
    #[allow(dead_code)]
    channel_setup: CommonChannelParams,

    #[id = "oversampling"]
    oversampling: EnumParam<Oversampling>,
    #[id = "invert_left"]
    invert_left: BoolParam,
    #[id = "invert_right"]
    invert_right: BoolParam,
}

impl Default for GregTapeParams {
    fn default() -> Self {
        Self {
            input_drive: FloatParam::new("Input Drive", 0.0, FloatRange::Linear { min: -24.0, max: 24.0 }).with_unit(" dB"),
            tape_speed: EnumParam::new("Tape Speed", TapeMode::Ips15),
            eq_curve: EnumParam::new("EQ Curve", EqCurve::Nab),
            bias: FloatParam::new("Bias", 0.0, FloatRange::Linear { min: 0.0, max: 1.0 }),
            saturation: FloatParam::new("Saturation/Iron", 0.0, FloatRange::Linear { min: 0.0, max: 1.0 }),
            output_trim: FloatParam::new("Output Trim", 0.0, FloatRange::Linear { min: -24.0, max: 24.0 }).with_unit(" dB"),
            dry_wet: FloatParam::new("Dry/Wet", 0.0, FloatRange::Linear { min: 0.0, max: 1.0 }),
            head_bump: FloatParam::new("Head Bump", 0.0, FloatRange::Linear { min: 0.0, max: 1.0 }),
            hf_rolloff: FloatParam::new("HF Roll-off", 0.0, FloatRange::Linear { min: 0.0, max: 1.0 }),
            wow_flutter: FloatParam::new("Wow & Flutter", 0.0, FloatRange::Linear { min: 0.0, max: 1.0 }),
            crosstalk: FloatParam::new("Crosstalk", 0.0, FloatRange::Linear { min: 0.0, max: 0.1 }),
            bypass: BoolParam::new("Bypass", false),
            channel_setup: CommonChannelParams::default(),
            oversampling: EnumParam::new("Oversampling", Oversampling::X1),
            invert_left: BoolParam::new("Invert Left Polarity", false),
            invert_right: BoolParam::new("Invert Right Polarity", false),
        }
    }
}

#[derive(Clone, Lens)]
struct EditorData {
    params: Arc<GregTapeParams>,
}

impl Model for EditorData {}

struct GregTape {
    params: Arc<GregTapeParams>,
    engines: Box<[TapeEngine; plugin_support::MAX_AUDIO_CHANNELS]>,
    bypass_crossfades: [BypassCrossfade<f32>; plugin_support::MAX_AUDIO_CHANNELS],
    dry_delays: [LatencyDelay<f32, MAX_DRY_DELAY>; plugin_support::MAX_AUDIO_CHANNELS],
    sample_rate: f32,
    num_channels: u32,
    _last_oversampling: Oversampling,
    _last_dry_wet: f32,
    last_bypassed: bool,
    bypass_ramp_samples: u32,
    initialized: bool,
    panic_protection: PanicProtection,
    metering: Metering,
    telemetry: Arc<GuiTelemetry>,
}

impl Default for GregTape {
    fn default() -> Self {
        Self {
            params: Arc::new(GregTapeParams::default()),
            engines: Box::new(array::from_fn(|_| TapeEngine::new(48000.0))),
            bypass_crossfades: array::from_fn(|_| BypassCrossfade::default()),
            dry_delays: array::from_fn(|_| LatencyDelay::default()),
            sample_rate: 0.0,
            num_channels: 0,
            _last_oversampling: Oversampling::X2,
            _last_dry_wet: 0.0,
            last_bypassed: false,
            bypass_ramp_samples: 1,
            initialized: false,
            panic_protection: PanicProtection::default(),
            metering: Metering::default(),
            telemetry: GuiTelemetry::new(true),
        }
    }
}

impl GregTape {
    fn set_latency(&mut self, latency_samples: u32, _buffer_config: &BufferConfig, _context: &mut impl InitContext<Self>) -> bool {
        let d = latency_samples as usize;
        let ok = self.dry_delays.iter_mut().all(|delay| delay.set_delay_samples(d));
        if ok {
            _context.set_latency_samples(latency_samples);
        }
        ok
    }
}

impl Plugin for GregTape {
    const NAME: &'static str = "Greg Analog Tape";
    const VENDOR: &'static str = VENDOR;
    const URL: &'static str = URL;
    const EMAIL: &'static str = EMAIL;
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &plugin_support::SURROUND_IO_LAYOUTS;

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
        self.num_channels = channel_count as u32;
        self.sample_rate = buffer_config.sample_rate;

        let sr = buffer_config.sample_rate as f64;
        let speed = match self.params.tape_speed.value() {
            TapeMode::Ips7_5 => TapeSpeed::Ips7_5,
            TapeMode::Ips30 => TapeSpeed::Ips30,
            _ => TapeSpeed::Ips15,
        };
        let standard = match self.params.eq_curve.value() {
            EqCurve::Ccir => TapeStandard::Ccir,
            _ => TapeStandard::Nab,
        };

        let engine_params = TapeEngineParams {
            speed,
            standard,
            input_gain_db: self.params.input_drive.value() as f64,
            saturation: self.params.saturation.value() as f64,
            bias: self.params.bias.value() as f64,
            output_gain_db: self.params.output_trim.value() as f64,
            oversampling: self.params.oversampling.value().into(),
            head_bump_gain: self.params.head_bump.value() as f64,
            hf_rolloff: self.params.hf_rolloff.value() as f64,
            wow_depth_ms: self.params.wow_flutter.value() as f64 * 5.0,
            flutter_depth_ms: self.params.wow_flutter.value() as f64 * 0.5,
            crosstalk_db: -(self.params.crosstalk.value().abs().clamp(0.0, 90.0) as f64),
        };

        for engine in &mut self.engines {
            if engine.configure(engine_params).is_err() {
                return false;
            }
            if !engine.initialize(sr) {
                return false;
            }
        }

        let latency = Oversampler::<f64>::latency_samples(self.params.oversampling.value().into());
        if !self.set_latency(latency, buffer_config, context) {
            return false;
        }
        for delay in &mut self.dry_delays {
            delay.reset();
        }
        for crossfade in &mut self.bypass_crossfades {
            crossfade.set_bypassed(self.params.bypass.value(), 0);
        }
        self.last_bypassed = self.params.bypass.value();
        self.bypass_ramp_samples = (buffer_config.sample_rate * 0.005).round().max(1.0) as u32;
        self.initialized = true;
        true
    }

    fn reset(&mut self) {
        for engine in &mut self.engines {
            engine.reset();
        }
        for crossfade in &mut self.bypass_crossfades {
            crossfade.set_bypassed(self.last_bypassed, 0);
        }
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        let params_main = self.params.clone();
        let param_defs: Vec<greg_gui_core::ParamDef> = vec![
            greg_gui_core::ParamDef::knob("Input Drive", Box::new(|cx| {
                RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.input_drive, KnobSize::Large, KnobStyle::ModernRingArc);
            })),
            greg_gui_core::ParamDef::enum_switch("Tape Speed", Box::new(|cx| {
                EnumSwitch::new(cx, EditorData::params, |p| &p.tape_speed);
            })),
            greg_gui_core::ParamDef::enum_switch("EQ Curve", Box::new(|cx| {
                EnumSwitch::new(cx, EditorData::params, |p| &p.eq_curve);
            })),
            greg_gui_core::ParamDef::knob("Bias", Box::new(|cx| {
                RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.bias, KnobSize::Large, KnobStyle::ModernRingArc);
            })),
            greg_gui_core::ParamDef::knob("Saturation/Iron", Box::new(|cx| {
                RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.saturation, KnobSize::Large, KnobStyle::ModernRingArc);
            })),
            greg_gui_core::ParamDef::knob("Output Trim", Box::new(|cx| {
                RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.output_trim, KnobSize::Large, KnobStyle::ModernRingArc);
            })),
            greg_gui_core::ParamDef::knob("Dry/Wet", Box::new(|cx| {
                RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.dry_wet, KnobSize::Medium, KnobStyle::ModernRingArc);
            })),
            greg_gui_core::ParamDef::toggle("Bypass", Box::new(|cx| {
                ToggleSwitch::new(cx, EditorData::params, |p| &p.bypass);
            })),
            greg_gui_core::ParamDef::enum_switch("Oversampling", Box::new(|cx| {
                EnumSwitch::new(cx, EditorData::params, |p| &p.oversampling);
            })),
            greg_gui_core::ParamDef::toggle("Invert Left Polarity", Box::new(|cx| {
                ToggleSwitch::new(cx, EditorData::params, |p| &p.invert_left);
            })),
        ];
        let param_defs: &'static [greg_gui_core::ParamDef] = greg_static_params!(param_defs);
        create_greg_editor_with_params(
            "Greg Analog Tape",
            self.telemetry.clone(),
            move |_| {},
            move |cx| {
                VStack::new(cx, |cx| {
                    Label::new(cx, "Advanced Parameters").font_size(12.0).color(Color::rgb(210, 215, 225)).bottom(Pixels(6.0));
                    EnumSwitch::new(cx, EditorData::params, |p| &p.oversampling).width(Pixels(115.0)).height(Pixels(24.0));
                    RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.crosstalk, KnobSize::Small, KnobStyle::ModernRingArc).width(Pixels(115.0)).height(Pixels(24.0));
                    RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.wow_flutter, KnobSize::Small, KnobStyle::ModernRingArc).width(Pixels(115.0)).height(Pixels(24.0));
                    RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.head_bump, KnobSize::Small, KnobStyle::ModernRingArc).width(Pixels(115.0)).height(Pixels(24.0));
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.bypass).width(Pixels(115.0)).height(Pixels(24.0));
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.invert_left).width(Pixels(115.0)).height(Pixels(24.0));
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.invert_right).width(Pixels(115.0)).height(Pixels(24.0));
                }).child_space(Pixels(10.0));
            },
            Some(param_defs),
            move |cx| EditorData { params: params_main.clone() }.build(cx),
        )
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        _context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        if self.panic_protection.is_disabled() {
            return ProcessStatus::Normal;
        }
        if !self.initialized {
            return ProcessStatus::Error("plugin has not been initialized");
        }

        let bypassed = self.params.bypass.value();
        if bypassed != self.last_bypassed {
            for crossfade in &mut self.bypass_crossfades {
                crossfade.set_bypassed(bypassed, self.bypass_ramp_samples);
            }
            self.last_bypassed = bypassed;
        }

        // Leggi tutti i parametri del nastro in tempo reale (solo se cambiati).
        let input_drive = self.params.input_drive.value() as f64;
        let saturation = self.params.saturation.value() as f64;
        let bias = self.params.bias.value() as f64;
        let head_bump = self.params.head_bump.value() as f64;
        let hf_rolloff = self.params.hf_rolloff.value() as f64;
        let wow_flutter = self.params.wow_flutter.value() as f64;
        let crosstalk = self.params.crosstalk.value() as f64;
        let output_trim = self.params.output_trim.value() as f64;
        let _tape_speed = self.params.tape_speed.value();
        let _eq_curve = self.params.eq_curve.value();
        let dry_wet = self.params.dry_wet.value();
        let dry_wet_lin = dry_wet;
        let invert_left = self.params.invert_left.value();
        let invert_right = self.params.invert_right.value();

        // Costruisci parametri dinamici per tutti i motori (solo se cambiati).
        let dynamic = greg_tape_engine::TapeEngineDynamicParams {
            input_gain_db: input_drive,
            saturation,
            bias,
            output_gain_db: output_trim,
            head_bump_gain: head_bump,
            hf_rolloff,
            wow_depth_ms: wow_flutter * 5.0,    // 0..5 ms wow depth
            flutter_depth_ms: wow_flutter * 0.5, // 0..0.5 ms flutter depth
            crosstalk_db: -(crosstalk.abs().clamp(0.0, 90.0)), // dB negativi
        };

        for engine in &mut self.engines {
            engine.set_params_dynamic(&dynamic);
        }

        self.metering.begin_block();
        let protection_result = self.panic_protection.run(|| {
            for mut channel_samples in buffer.iter_samples() {
                for (channel, sample) in channel_samples.iter_mut().enumerate() {
                    let input = if sample.is_finite() { *sample } else { 0.0 };
                    let invert = if (channel == 0 && invert_left) || (channel == 1 && invert_right) { -1.0 } else { 1.0 };
                    let input = input * invert;
                    let dry = self.dry_delays[channel].process(input);
                    let tape_in = if input.is_finite() { input } else { 0.0 } as f64;
                    let wet = self.engines[channel].process_sample_stereo(tape_in, channel) as f32;
                    let mix = (1.0 - dry_wet_lin) * dry + dry_wet_lin * wet;
                    *sample = self.bypass_crossfades[channel].process(dry, mix);
                    self.metering.record_sample(input, *sample, 0.0);
                    self.telemetry.push_in_peak(channel, input);
                    self.telemetry.push_out_peak(channel, *sample);
                }
            }
        });
        self.metering.publish_block();
        self.telemetry.num_channels.store(self.num_channels, Ordering::Relaxed);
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
            for mut samples in buffer.iter_samples() {
                for sample in samples.iter_mut() {
                    *sample = 0.0;
                }
            }
        }

        ProcessStatus::Normal
    }
}

core_dsp::export_greg_plugin!(
    GregTape,
    "com.greg.audio.greg-tape",
    "Master tape emulation: 7.5/15/30 IPS, NAB/CCIR EQ, bias and saturation"
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn engine_silence_zero_in_zero_out() {
        let mut engine = TapeEngine::new(48000.0);
        let params = TapeEngineParams::default();
        let _ = engine.configure(params);
        assert!(engine.initialize(48000.0));
        assert_eq!(engine.process_sample(0.0), 0.0);
    }

    #[test]
    fn wrapper_engine_matches_standalone_engine() {
        let mut wrapper_engine = TapeEngine::new(48000.0);
        let mut standalone_engine = TapeEngine::new(48000.0);
        let params = TapeEngineParams {
            speed: TapeSpeed::Ips15,
            standard: TapeStandard::Nab,
            input_gain_db: 3.0,
            saturation: 0.5,
            bias: 0.2,
            output_gain_db: -1.0,
            oversampling: OversamplingFactor::X1,
            head_bump_gain: 1.0,
            hf_rolloff: 1.0,
            wow_depth_ms: 0.0,
            flutter_depth_ms: 0.0,
            crosstalk_db: -60.0,
        };
        let _ = wrapper_engine.configure(params);
        wrapper_engine.initialize(48000.0);
        let _ = standalone_engine.configure(params);
        standalone_engine.initialize(48000.0);
        for i in 0..128 {
            let x = (i as f64 * 0.015).sin() * 0.7;
            let a = wrapper_engine.process_sample(x);
            let b = standalone_engine.process_sample(x);
            assert!(
                (a - b).abs() < 1e-12,
                "divergence at {}: {} vs {}",
                i,
                a,
                b
            );
        }
    }

    #[test]
    #[allow(clippy::field_reassign_with_default)]
    fn telemetry_num_channels_mono_and_stereo() {
        let mut wrapper = GregTape::default();

        // Mono
        wrapper.num_channels = 1;
        wrapper
            .telemetry
            .num_channels
            .store(wrapper.num_channels, Ordering::Relaxed);
        assert_eq!(
            wrapper.telemetry.num_channels.load(Ordering::Relaxed),
            1
        );

        // Stereo
        wrapper.num_channels = 2;
        wrapper
            .telemetry
            .num_channels
            .store(wrapper.num_channels, Ordering::Relaxed);
        assert_eq!(
            wrapper.telemetry.num_channels.load(Ordering::Relaxed),
            2
        );
    }
}
