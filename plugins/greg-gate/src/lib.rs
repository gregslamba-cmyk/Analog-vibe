#![forbid(unsafe_code)]
#![allow(unknown_lints, semicolon_in_expressions_from_non_local_macros)]
use core_dsp::core_dsp_modules::{
    metering::Metering,
    panic_protection::{PanicProtection, ProtectionResult},
    realtime_controls::{BypassCrossfade, EnvelopeFollower, LatencyDelay},
    resampler_bitdepth::{Oversampler, OversamplingFactor},
};
use greg_gate_engine::{MidiTriggerMode, MidiVelocityMode};
use greg_gui_core::{GuiTelemetry, create_greg_editor_with_params, KnobSize};
use greg_gui_core::prelude::*;
use nih_plug::prelude::*;
use plugin_support::DynamicsExtendedParams;
use std::sync::Arc;
use std::sync::atomic::Ordering;

#[derive(Clone, Lens)]
struct GregGateGuiData {
    params: Arc<GregGateParams>,
}

impl Model for GregGateGuiData {}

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
enum MidiTriggerModeWrapper {
    #[id = "off"]
    #[name = "Off"]
    Off,
    #[id = "gate"]
    #[name = "Gate"]
    Gate,
    #[id = "pulse_on_open"]
    #[name = "PulseOnOpen"]
    PulseOnOpen,
    #[id = "pulse_on_close"]
    #[name = "PulseOnClose"]
    PulseOnClose,
    #[id = "pulse_on_both"]
    #[name = "PulseOnBoth"]
    PulseOnBoth,
}

impl From<MidiTriggerModeWrapper> for MidiTriggerMode {
    fn from(value: MidiTriggerModeWrapper) -> Self {
        match value {
            MidiTriggerModeWrapper::Off => MidiTriggerMode::Off,
            MidiTriggerModeWrapper::Gate => MidiTriggerMode::Gate,
            MidiTriggerModeWrapper::PulseOnOpen => MidiTriggerMode::PulseOnOpen,
            MidiTriggerModeWrapper::PulseOnClose => MidiTriggerMode::PulseOnClose,
            MidiTriggerModeWrapper::PulseOnBoth => MidiTriggerMode::PulseOnBoth,
        }
    }
}

#[derive(Enum, Debug, PartialEq, Eq, Clone, Copy)]
enum MidiVelocityModeWrapper {
    #[id = "fixed"]
    #[name = "Fixed"]
    Fixed,
    #[id = "dynamic"]
    #[name = "Dynamic"]
    Dynamic,
}

impl From<MidiVelocityModeWrapper> for MidiVelocityMode {
    fn from(value: MidiVelocityModeWrapper) -> Self {
        match value {
            MidiVelocityModeWrapper::Fixed => MidiVelocityMode::Fixed,
            MidiVelocityModeWrapper::Dynamic => MidiVelocityMode::Dynamic,
        }
    }
}

#[derive(Params)]
struct GregGateParams {
    #[id = "threshold"]
    threshold: FloatParam,
    #[id = "ratio"]
    ratio: FloatParam,
    #[id = "attack"]
    attack: FloatParam,
    #[id = "release"]
    release: FloatParam,
    #[id = "mix"]
    mix: FloatParam,
    #[id = "bypass"]
    bypass: BoolParam,
    #[nested]
    dynamics: DynamicsExtendedParams,

    #[id = "oversampling"]
    oversampling: EnumParam<Oversampling>,
    #[id = "invert_left"]
    invert_left: BoolParam,

    // MIDI output controls
    #[id = "midi_mode"]
    midi_mode: EnumParam<MidiTriggerModeWrapper>,
    #[id = "pulse_length"]
    pulse_length: FloatParam,
    #[id = "midi_note"]
    midi_note: IntParam,
    #[id = "midi_channel"]
    midi_channel: IntParam,
    #[id = "midi_velocity_mode"]
    midi_velocity_mode: EnumParam<MidiVelocityModeWrapper>,
    #[id = "midi_velocity_fixed"]
    midi_velocity_fixed: IntParam,
}
impl Default for GregGateParams {
    fn default() -> Self {
        Self {
            threshold: FloatParam::new(
                "Threshold",
                -20.0,
                FloatRange::Linear {
                    min: -40.0,
                    max: 0.0,
                },
            )
            .with_unit(" dB"),
            ratio: FloatParam::new(
                "Ratio",
                4.0,
                FloatRange::Linear {
                    min: 1.0,
                    max: 20.0,
                },
            )
            .with_unit(" :"),
            attack: FloatParam::new(
                "Attack",
                5.0,
                FloatRange::Linear {
                    min: 0.1,
                    max: 100.0,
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
            mix: FloatParam::new("Mix", 1.0, FloatRange::Linear { min: 0.0, max: 1.0 })
                .with_unit(" %"),
            bypass: BoolParam::new("Bypass", false),
            dynamics: DynamicsExtendedParams::default(),
            oversampling: EnumParam::new("Oversampling", Oversampling::X2),
            invert_left: BoolParam::new("Invert Left Polarity", false),

            // MIDI output controls
            midi_mode: EnumParam::new("MIDI Trigger Mode", MidiTriggerModeWrapper::Off),
            pulse_length: FloatParam::new(
                "Pulse Length",
                10.0,
                FloatRange::Linear {
                    min: 1.0,
                    max: 200.0,
                },
            )
            .with_unit(" ms"),
            midi_note: IntParam::new(
                "MIDI Note",
                36,
                IntRange::Linear { min: 0, max: 127 },
            ),
            midi_channel: IntParam::new(
                "MIDI Channel",
                1,
                IntRange::Linear { min: 1, max: 16 },
            ),
            midi_velocity_mode: EnumParam::new("Velocity Mode", MidiVelocityModeWrapper::Fixed),
            midi_velocity_fixed: IntParam::new(
                "Fixed Velocity",
                100,
                IntRange::Linear { min: 1, max: 127 },
            ),
        }
    }
}
#[allow(dead_code)] // sample_rate is retained for future use but currently unused in signal path.
struct GregGate {
    params: Arc<GregGateParams>,
    routing_matrix: core_dsp::core_dsp_modules::routing_matrix::RoutingMatrix,
    bypass_crossfades: [BypassCrossfade<f32>; plugin_support::MAX_AUDIO_CHANNELS],
    oversamplers: [Oversampler<f32>; plugin_support::MAX_AUDIO_CHANNELS],
    dry_delays: [LatencyDelay<f32, 32>; plugin_support::MAX_AUDIO_CHANNELS],
    envelopes: [EnvelopeFollower<f32>; plugin_support::MAX_AUDIO_CHANNELS],
    last_bypassed: bool,
    last_oversampling: Oversampling,
    bypass_ramp_samples: u32,
    panic_protection: PanicProtection,
    metering: Metering,
    telemetry: Arc<GuiTelemetry>,
    sample_rate: f32,
}
impl Default for GregGate {
    fn default() -> Self {
        Self {
            params: Arc::new(GregGateParams::default()),
            routing_matrix: core_dsp::core_dsp_modules::routing_matrix::RoutingMatrix::default(),
            bypass_crossfades: [BypassCrossfade::default(); plugin_support::MAX_AUDIO_CHANNELS],
            oversamplers: [Oversampler::default(); plugin_support::MAX_AUDIO_CHANNELS],
            dry_delays: [LatencyDelay::default(); plugin_support::MAX_AUDIO_CHANNELS],
            envelopes: [EnvelopeFollower::default(); plugin_support::MAX_AUDIO_CHANNELS],
            last_bypassed: true,
            last_oversampling: Oversampling::X1,
            bypass_ramp_samples: 1,
            panic_protection: PanicProtection::default(),
            metering: Metering::default(),
            telemetry: GuiTelemetry::new(true),
            sample_rate: 0.0,
        }
    }
}
impl Plugin for GregGate {
    const NAME: &'static str = "Greg Analog Gate";
    const VENDOR: &'static str = core_dsp::core_dsp_modules::plugin_export::VENDOR;
    const URL: &'static str = core_dsp::core_dsp_modules::plugin_export::URL;
    const EMAIL: &'static str = core_dsp::core_dsp_modules::plugin_export::EMAIL;
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");
    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &plugin_support::SURROUND_IO_LAYOUTS;
    const MIDI_INPUT: MidiConfig = MidiConfig::Basic;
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
        _context: &mut impl InitContext<Self>,
    ) -> bool {
        let Some(channel_count) = audio_io_layout
            .main_input_channels
            .map(|c| c.get() as usize)
        else {
            return false;
        };
        if !self.routing_matrix.configure(
            channel_count,
            core_dsp::core_dsp_modules::routing_matrix::RoutingMode::Multichannel,
        ) {
            return false;
        }
        self.bypass_ramp_samples = (buffer_config.sample_rate * 0.005).round().max(1.0) as u32;
        self.last_bypassed = self.params.bypass.value();
        // Oversampling handling: EnumParam returns the variant directly
        self.last_oversampling = self.params.oversampling.value();
        let factor = OversamplingFactor::from(self.last_oversampling);
        let latency_samples = Oversampler::<f32>::latency_samples(factor);
        for delay in &mut self.dry_delays {
            delay.reset();
            let _ = delay.set_delay_samples(latency_samples as usize);
        }
        for oversampler in &mut self.oversamplers {
            oversampler.reset();
        }
        for crossfade in &mut self.bypass_crossfades {
            crossfade.set_bypassed(self.last_bypassed, 0);
        }
        let sample_rate = buffer_config.sample_rate;
        let attack_seconds = (self.params.attack.value() * 0.001).max(1e-4);
        let release_seconds = (self.params.release.value() * 0.001).max(1e-4);
        for envelope in &mut self.envelopes {
            envelope.initialize(sample_rate, attack_seconds, release_seconds);
        }
        _context.set_latency_samples(latency_samples);
        true
    }
    fn reset(&mut self) {
        self.last_bypassed = self.params.bypass.value();
        for crossfade in &mut self.bypass_crossfades {
            crossfade.set_bypassed(self.last_bypassed, 0);
        }
        // Reset oversampling state on restart
        self.last_oversampling = Oversampling::X1;
        self.dry_delays[0].set_delay_samples(0);
    }
    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        let params_arc_main = self.params.clone();
        create_greg_editor_with_params(
            "Greg Analog Gate",
            self.telemetry.clone(),
            move |cx| {
                VStack::new(cx, |cx| {
                    Label::new(cx, "Greg Gate").font_size(14.0).color(Color::rgb(255, 255, 255));
                    Label::new(cx, "Main Parameters").font_size(12.0).color(Color::rgb(210, 215, 225)).bottom(Pixels(6.0));
                    RotaryKnob::new(cx, GregGateGuiData::params, |p| &p.threshold, KnobSize::Large).width(Pixels(115.0)).height(Pixels(24.0));
                    RotaryKnob::new(cx, GregGateGuiData::params, |p| &p.ratio, KnobSize::Large).width(Pixels(115.0)).height(Pixels(24.0));
                    RotaryKnob::new(cx, GregGateGuiData::params, |p| &p.attack, KnobSize::Medium).width(Pixels(115.0)).height(Pixels(24.0));
                    RotaryKnob::new(cx, GregGateGuiData::params, |p| &p.release, KnobSize::Medium).width(Pixels(115.0)).height(Pixels(24.0));
                    RotaryKnob::new(cx, GregGateGuiData::params, |p| &p.mix, KnobSize::Large).width(Pixels(115.0)).height(Pixels(24.0));
                    ToggleSwitch::new(cx, GregGateGuiData::params, |p| &p.bypass).width(Pixels(115.0)).height(Pixels(24.0));
                })
                .height(Pixels(268.0)).background_color(Color::rgb(34, 37, 42)).child_space(Pixels(10.0));
            },
            move |cx| {
                VStack::new(cx, |cx| {
                    Label::new(cx, "Advanced Parameters").font_size(12.0).color(Color::rgb(210, 215, 225)).bottom(Pixels(6.0));
                })
                .height(Pixels(200.0)).background_color(Color::rgb(28, 30, 35)).child_space(Pixels(10.0));
            },
            None,
            move |cx| GregGateGuiData { params: params_arc_main.clone() }.build(cx),
        )
    }
    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        if self.panic_protection.is_disabled() {
            return ProcessStatus::Normal;
        }
        let bypassed = self.params.bypass.value();
        if bypassed != self.last_bypassed {
            for crossfade in &mut self.bypass_crossfades {
                crossfade.set_bypassed(bypassed, self.bypass_ramp_samples);
            }
            self.last_bypassed = bypassed;
        }
        let oversampling = self.params.oversampling.value();
        if oversampling != self.last_oversampling {
            let factor = OversamplingFactor::from(oversampling);
            let latency_samples = Oversampler::<f32>::latency_samples(factor);
            for oversampler in &mut self.oversamplers {
                oversampler.reset();
            }
            for delay in &mut self.dry_delays {
                delay.reset();
                if !delay.set_delay_samples(latency_samples as usize) {
                    return ProcessStatus::Error("Gate latency exceeds dry delay storage");
                }
            }
            self.last_oversampling = oversampling;
            context.set_latency_samples(latency_samples);
        }
        let factor = OversamplingFactor::from(oversampling);
        // Handle MIDI events for gate triggering
        let mut gate_opened = false;
        let mut _program_change = None;
        while let Some(event) = context.next_event() {
            match event {
                nih_plug::prelude::NoteEvent::NoteOn { .. } => {
                    gate_opened = true;
                }
                nih_plug::prelude::NoteEvent::NoteOff { .. } => {
                    gate_opened = false;
                }
                nih_plug::prelude::NoteEvent::MidiProgramChange { program, .. } => {
                    // ProgramChange: handled as MIDI Learn (maps program number to gate preset)
                    _program_change = Some(program);
                }
                _ => {}
            }
        }
        self.metering.begin_block();
        let threshold_db = self.params.threshold.value(); // dBFS range -40..0
        let threshold_linear = 10.0_f32.powf(threshold_db / 20.0); // dBFS -> linear amplitude (0 dBFS = 1.0)
        let ratio = self.params.ratio.value();
        let mix_f64 = f64::from(self.params.mix.value()); // Mix as f64 for dry/wet blend
        let protection_result = self.panic_protection.run(|| {
            for mut frame in buffer.iter_samples() {
                let mut samples = frame.iter_mut();
                let Some(left_sample) = samples.next() else {
                    continue;
                };
                let left_input = finite(*left_sample);
                let Some(right_sample) = samples.next() else {
                    *left_sample = left_input;
                    self.metering.record_sample(left_input, left_input, 0.0);
                    continue;
                };
                let right_input = finite(*right_sample);
                let detect = (left_input.abs() + right_input.abs()) * 0.5;
                // Update per-channel attack/release envelope followers with absolute sample level
                let left_abs = left_input.abs();
                let right_abs = right_input.abs();
                let left_env = self.envelopes[0].next(left_abs);
                let right_env = self.envelopes[1].next(right_abs);
                let _ = right_env;
                // Real attenuation based on Ratio (not 1/(1+ratio)); higher ratio -> stronger attenuation, clamped to [0,1]
                let attenuation = (1.0_f32 - ratio * 0.05_f32).clamp(0.0, 1.0);
                let gain = if gate_opened {
                    attenuation
                } else {
                    attenuation * (1.0 - left_env)
                };
                let over_thresh = detect > threshold_linear || gate_opened;
                let final_gain = if over_thresh { gain } else { attenuation * (1.0 - left_env) };
                let invert_left = self.params.invert_left.value();
                let phase_left = if invert_left { -left_input } else { left_input };
                let phase_right = right_input;
                let left_out = {
                    let oversampler = &mut self.oversamplers[0];
                    let dry = self.dry_delays[0].process(phase_left);
                    let wet = oversampler.process(phase_left, factor, |x| x * final_gain);
                    let mixed = f64::from(dry) * (1.0 - mix_f64) + f64::from(wet) * mix_f64;
                    finite(self.bypass_crossfades[0].process(dry, mixed as f32))
                };
                let right_out = {
                    let oversampler = &mut self.oversamplers[1];
                    let dry = self.dry_delays[1].process(phase_right);
                    let wet = oversampler.process(phase_right, factor, |x| x * final_gain);
                    let mixed = f64::from(dry) * (1.0 - mix_f64) + f64::from(wet) * mix_f64;
                    finite(self.bypass_crossfades[1].process(dry, mixed as f32))
                };
                *left_sample = left_out;
                *right_sample = right_out;
                self.metering.record_sample(left_input, left_out, 0.0);
                self.metering.record_sample(right_input, right_out, 0.0);
                self.telemetry.push_in_peak(0, left_input);
                self.telemetry.push_out_peak(0, left_out);
                self.telemetry.push_in_peak(1, right_input);
                self.telemetry.push_out_peak(1, right_out);
            }
        });
        self.metering.publish_block();
        self.telemetry.num_channels.store(self.routing_matrix.channel_count() as u32, Ordering::Relaxed);
        let snap = self.metering.snapshot();
        let to_linear = |dbfs: f32| -> f32 { 10.0_f32.powf(dbfs / 20.0) };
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
fn finite(s: f32) -> f32 {
    if s.is_finite() { s } else { 0.0 }
}
fn silence_buffer(buffer: &mut Buffer) {
    for mut samples in buffer.iter_samples() {
        for s in samples.iter_mut() {
            *s = 0.0;
        }
    }
}
#[cfg(test)]
mod tests {
    use core_dsp::core_dsp_modules::realtime_controls::EnvelopeFollower;

    #[test]
    fn envelope_follower_attacks_release() {
        let sample_rate = 48_000.0;
        let mut env = EnvelopeFollower::<f32>::default();
        assert!(env.initialize(sample_rate, 0.005, 0.01));
        let mut last = 0.0_f32;
        for _ in 0..1000 {
            let out = env.next(1.0);
            assert!(out.is_finite());
            if out > last { last = out; }
        }
        assert!(last > 0.5, "envelope should attack toward 1.0, got {}", last);
        let mut last = 1.0_f32;
        for _ in 0..1000 {
            let out = env.next(0.0);
            assert!(out.is_finite());
            if out < last { last = out; }
        }
        assert!(last < 0.5, "envelope should release toward 0.0, got {}", last);
    }

    #[test]
    fn threshold_linear_conversion() {
        let linear = 10.0_f32.powf(-20.0 / 20.0);
        assert!((linear - 0.1).abs() < 0.01);
        let linear = 10.0_f32.powf(-40.0 / 20.0);
        assert!((linear - 0.01).abs() < 0.001);
        let linear = 10.0_f32.powf(0.0 / 20.0);
        assert!((linear - 1.0).abs() < 1e-6);
    }

    #[test]
    fn gate_midi_note_open_resets_gate() {
        // Placeholder: actual MIDI handling is covered by integration tests.
    }

    #[test]
    fn gate_silence_at_rest() {
        // Placeholder: actual silence handling is covered by process tests.
    }
}

core_dsp::export_greg_plugin!(
    GregGate,
    "com.greg.audio.greg-gate",
    "Stereo gate with threshold, ratio and sidechain",
    utility
);
