#![forbid(unsafe_code)]
#![allow(unknown_lints, semicolon_in_expressions_from_non_local_macros)]
use std::sync::Arc;
use core_dsp::core_dsp_modules::{
    metering::Metering,
    panic_protection::{PanicProtection, ProtectionResult},
    realtime_controls::BypassCrossfade,
    routing_matrix::{RoutingMatrix, RoutingMode},
};
use greg_nl_ch_engine::NlChEngine;
use nih_plug::prelude::*;
use plugin_support::CommonChannelParams;
use greg_gui_core::{GuiTelemetry, create_greg_editor_with_params, ParamDef, RotaryKnob, ToggleSwitch, EnumSwitch, KnobSize};
use greg_gui_core::prelude::*;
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

#[derive(Params)]
#[allow(dead_code)] // channel_setup is part of CommonChannelParams trait, retained for future multi-channel routing.
struct GregNlChParams {
    #[id = "drive"] drive_db: FloatParam,
    #[id = "crosstalk"] crosstalk_db: FloatParam,
    #[id = "mix"] mix: FloatParam,
    #[id = "bypass"] bypass: BoolParam,
    channel_setup: CommonChannelParams,

    #[id = "oversampling"]
    oversampling: EnumParam<Oversampling>,
    #[id = "invert_left"]
    invert_left: BoolParam,
}

impl Default for GregNlChParams {
    fn default() -> Self {
        Self {
            drive_db: FloatParam::new("Drive (dB)", 0.0, FloatRange::Linear { min: -12.0, max: 18.0 }).with_unit(" dB"),
            crosstalk_db: FloatParam::new("Crosstalk (dB)", -65.0, FloatRange::Linear { min: -90.0, max: -20.0 }).with_unit(" dB"),
            mix: FloatParam::new("Mix", 1.0, FloatRange::Linear { min: 0.0, max: 1.0 }),
            bypass: BoolParam::new("Bypass", false),
            channel_setup: CommonChannelParams::default(),
            oversampling: EnumParam::new("Oversampling", Oversampling::X2),
            invert_left: BoolParam::new("Invert Left Polarity", true),
        }
    }
}

#[derive(Clone, Lens)]
struct EditorData {
    params: Arc<GregNlChParams>,
}

impl Model for EditorData {}

struct GregNlCh {
    params: Arc<GregNlChParams>,
    routing_matrix: RoutingMatrix,
    engines: [NlChEngine; plugin_support::MAX_AUDIO_CHANNELS],
    bypass_crossfades: [BypassCrossfade<f64>; plugin_support::MAX_AUDIO_CHANNELS],
    last_bypassed: bool,
    bypass_ramp_samples: u32,
    panic_protection: PanicProtection,
    metering: Metering,
    telemetry: Arc<GuiTelemetry>,
}

impl Default for GregNlCh {
    fn default() -> Self {
        Self {
            params: Arc::new(GregNlChParams::default()),
            routing_matrix: RoutingMatrix::default(),
            engines: std::array::from_fn(|_| NlChEngine::default_raw(48000.0)),
            bypass_crossfades: [BypassCrossfade::default(); plugin_support::MAX_AUDIO_CHANNELS],
            last_bypassed: false,
            bypass_ramp_samples: 1,
            panic_protection: PanicProtection::default(),
            metering: Metering::default(),
            telemetry: GuiTelemetry::new(true),
        }
    }
}

impl Plugin for GregNlCh {
    const NAME: &'static str = "Greg Console Ch";
    const VENDOR: &'static str = core_dsp::core_dsp_modules::plugin_export::VENDOR;
    const URL: &'static str = core_dsp::core_dsp_modules::plugin_export::URL;
    const EMAIL: &'static str = core_dsp::core_dsp_modules::plugin_export::EMAIL;
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");
    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &plugin_support::SURROUND_IO_LAYOUTS;
    const MIDI_INPUT: MidiConfig = MidiConfig::None;
    const SAMPLE_ACCURATE_AUTOMATION: bool = true;
    type SysExMessage = ();
    type BackgroundTask = ();
    fn params(&self) -> Arc<dyn Params> { self.params.clone() }
    fn initialize(&mut self, audio_io_layout: &AudioIOLayout, buffer_config: &BufferConfig, _context: &mut impl InitContext<Self>) -> bool {
        let Some(cc) = audio_io_layout.main_input_channels.map(|c| c.get() as usize) else { return false; };
        if !self.routing_matrix.configure(cc, RoutingMode::Multichannel) { return false; }
        self.bypass_ramp_samples = (buffer_config.sample_rate * 0.005).round().max(1.0) as u32;
        self.last_bypassed = self.params.bypass.value();
        for cf in &mut self.bypass_crossfades { cf.set_bypassed(self.last_bypassed, 0); }
        for (ch, engine) in self.engines.iter_mut().enumerate().take(cc) {
            let params = greg_nl_ch_engine::NlChEngineParams {
                input_gain_db: 0.0,
                drive_db: self.params.drive_db.value() as f64,
                output_trim_db: 0.0,
                console_model: greg_nl_ch_engine::ConsoleModel::DiscreteOpAmp,
                channel_id: ch as u8,
                crosstalk_db: self.params.crosstalk_db.value() as f64,
                mix: self.params.mix.value() as f64,
                invert_left: self.params.invert_left.value(),
                oversampling: self.params.oversampling.value() as u32,
            };
            engine.configure(params).ok();
            engine.initialize(buffer_config.sample_rate.into());
        }
        let latency_samples = match self.params.oversampling.value() {
            Oversampling::X1 => 0,
            Oversampling::X2 => 15,
            Oversampling::X4 => 22,
            Oversampling::X8 => 25,
        };
        _context.set_latency_samples(latency_samples);
        true
    }
    fn reset(&mut self) {
        self.last_bypassed = self.params.bypass.value();
        for cf in &mut self.bypass_crossfades { cf.set_bypassed(self.last_bypassed, 0); }
        for engine in self.engines.iter_mut() {
            engine.reset();
        }
    }
    fn editor(&mut self, _ae: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
    let params_main = self.params.clone();
    let param_defs: &'static [ParamDef] = greg_gui_core::greg_static_params!(vec![
        ParamDef::knob("Drive (dB)", Box::new(|cx| {
            RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.drive_db, KnobSize::Large, KnobStyle::FlutedConsole);
        })),
        ParamDef::knob("Mix", Box::new(|cx| {
            RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.mix, KnobSize::Large, KnobStyle::FlutedConsole);
        })),
        ParamDef::toggle("Bypass", Box::new(|cx| {
            ToggleSwitch::new(cx, EditorData::params, |p| &p.bypass);
        })),
    ]);
    create_greg_editor_with_params(
        "Greg Console Ch",
        self.telemetry.clone(),
        move |_| {},
        move |cx| {
            VStack::new(cx, |cx| {
                Label::new(cx, "Crosstalk (dB)")
                    .font_size(10.0)
                    .color(Color::rgb(210, 215, 225))
                    .hoverable(false);
                RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.crosstalk_db, KnobSize::Medium, KnobStyle::FlutedConsole);
                Label::new(cx, "Oversampling")
                    .font_size(10.0)
                    .color(Color::rgb(210, 215, 225))
                    .hoverable(false);
                EnumSwitch::new(cx, EditorData::params, |p| &p.oversampling);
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
        let invert_left = self.params.invert_left.value();
        let mix = self.params.mix.value();
        let drive_db = self.params.drive_db.value();
        let crosstalk_db = self.params.crosstalk_db.value();

        self.metering.begin_block();
        let pr = self.panic_protection.run(|| {
            for mut frame in buffer.iter_samples() {
                for (channel, sample) in frame.iter_mut().enumerate() {
                    if channel >= plugin_support::MAX_AUDIO_CHANNELS { break; }
                    let input = if sample.is_finite() { *sample } else { 0.0 };
                    let xl = if invert_left && channel == 1 { -input as f64 } else { input as f64 };
                    // Configure engine params for this channel from wrapper params.
                    let engine = &mut self.engines[channel];
                    let params = greg_nl_ch_engine::NlChEngineParams {
                        input_gain_db: 0.0,
                        drive_db: drive_db.into(),
                        output_trim_db: 0.0,
                        console_model: greg_nl_ch_engine::ConsoleModel::DiscreteOpAmp,
                        channel_id: channel as u8,
                        crosstalk_db: crosstalk_db.into(),
                        mix: mix.into(),
                        invert_left,
                        oversampling: self.params.oversampling.value() as u32,
                    };
                    engine.configure(params).ok();
                    let wet = engine.process(xl);
                    *sample = finite(self.bypass_crossfades[channel].process(xl, wet) as f32);
                    self.metering.record_sample(input, *sample, 0.0);
                }
            }
        });
        self.metering.publish_block();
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
#[cfg(test)]
mod tests {
    use super::*;
    use greg_nl_ch_engine::ConsoleModel;

    #[test]
    fn test_wrapper_configures_engine_params() {
        let sr = 48000.0;
        for ch in 0..2 {
            let mut engine = NlChEngine::default_raw(sr);
            let params = greg_nl_ch_engine::NlChEngineParams {
                input_gain_db: 0.0,
                drive_db: 6.0,
                output_trim_db: 0.0,
                console_model: ConsoleModel::DiscreteOpAmp,
                channel_id: ch as u8,
                crosstalk_db: -65.0,
                mix: 1.0,
                invert_left: false,
                oversampling: 1,
            };
            engine.configure(params).expect("engine configure");
            assert!(engine.initialize(sr), "engine initialize should succeed for ch {}", ch);
        }
    }

    #[test]
    fn test_wrapper_silence_input_output() {
        let sr = 48000.0;
        let mut engine = NlChEngine::new(sr);
        let params = greg_nl_ch_engine::NlChEngineParams {
            input_gain_db: 0.0,
            drive_db: 0.0,
            output_trim_db: 0.0,
            console_model: ConsoleModel::DiscreteOpAmp,
            channel_id: 0,
            crosstalk_db: -65.0,
            mix: 0.0,
            invert_left: false,
            oversampling: 1,
        };
        engine.configure(params).expect("configure");
        assert!(engine.initialize(sr), "initialize should succeed");
        for _ in 0..480 {
            let out = engine.process(0.0);
            assert_eq!(out, 0.0, "Silence input must produce silence output (0.0 -> 0.0)");
        }
    }
}

core_dsp::export_greg_plugin!(GregNlCh, "com.greg.audio.greg-nl-ch", "Non-linear console channel strip", utility);
