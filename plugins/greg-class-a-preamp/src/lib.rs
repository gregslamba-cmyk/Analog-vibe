#![forbid(unsafe_code)]
#![allow(unknown_lints, semicolon_in_expressions_from_non_local_macros)]

use std::sync::Arc;

use core_dsp::core_dsp_modules::{
    metering::Metering,
    realtime_controls::BypassCrossfade,
};
use nih_plug::prelude::*;
use nih_plug_vizia::vizia::prelude::*;
use greg_class_a_preamp_engine::{ClassAPreampEngine, ClassAPreampEngineParams};
use greg_gui_core::{create_greg_editor_full, GuiTelemetry, ParamAccess};
use greg_gui_core::prelude::*;
use plugin_support::{CommonChannelParams, MAX_AUDIO_CHANNELS};

#[derive(Clone, Lens)]
struct EditorData {
    #[allow(dead_code)]
    params: Arc<GregClassAPreampParams>,
}

impl Model for EditorData {}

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

impl From<Oversampling> for core_dsp::core_dsp_modules::resampler_bitdepth::OversamplingFactor {
    fn from(value: Oversampling) -> Self {
        match value {
            Oversampling::X1 => core_dsp::core_dsp_modules::resampler_bitdepth::OversamplingFactor::X1,
            Oversampling::X2 => core_dsp::core_dsp_modules::resampler_bitdepth::OversamplingFactor::X2,
            Oversampling::X4 => core_dsp::core_dsp_modules::resampler_bitdepth::OversamplingFactor::X4,
            Oversampling::X8 => core_dsp::core_dsp_modules::resampler_bitdepth::OversamplingFactor::X8,
        }
    }
}

#[derive(Params)]
struct GregClassAPreampParams {
    #[id = "Oversampling"]
    oversampling: EnumParam<Oversampling>,
    gain: FloatParam,
    mix: FloatParam,
    bypass: BoolParam,
    invert_left: BoolParam,
    #[allow(dead_code)]
    #[id = "Analog Drift"]
    analog_drift: FloatParam,
    #[allow(dead_code)]
    #[id = "invert_right"]
    invert_right: BoolParam,
    #[allow(dead_code)]
    channel_setup: CommonChannelParams,
}

impl Default for GregClassAPreampParams {
    fn default() -> Self {
        Self {
            oversampling: EnumParam::new("Oversampling", Oversampling::X1),
            gain: FloatParam::new("Gain", 0.0, FloatRange::Linear { min: -12.0, max: 24.0 }).with_smoother(SmoothingStyle::Linear(10.0)),
            mix: FloatParam::new("Mix", 1.0, FloatRange::Linear { min: 0.0, max: 1.0 }).with_smoother(SmoothingStyle::Linear(10.0)),
            bypass: BoolParam::new("Bypass", false),
            invert_left: BoolParam::new("Invert Left Polarity", false),
            analog_drift: FloatParam::new("Analog Drift", 0.0, FloatRange::Linear { min: 0.0, max: 1.0 }),
            invert_right: BoolParam::new("Invert Right Polarity", false),
            channel_setup: CommonChannelParams::default(),
        }
    }
}

struct GregClassAPreamp {
    params: Arc<GregClassAPreampParams>,
    engines: [ClassAPreampEngine; MAX_AUDIO_CHANNELS],
    oversampling: Oversampling,
    last_oversampling: Oversampling,
    bypass_crossfades: [BypassCrossfade<f64>; MAX_AUDIO_CHANNELS],
    last_bypassed: bool,
    bypass_ramp_samples: u32,
    metering: Metering,
    telemetry: Arc<GuiTelemetry>,
}

impl Default for GregClassAPreamp {
    fn default() -> Self {
        let params = Arc::new(GregClassAPreampParams::default());
        let oversampling = params.oversampling.value();
        let mut engines = std::array::from_fn(|_| ClassAPreampEngine::default_raw(48000.0));
        for engine in engines.iter_mut() {
            let ep = greg_class_a_preamp_engine::ClassAPreampEngineParams {
                input_gain_db: 0.0,
                drive_db: 0.0,
                output_trim_db: 0.0,
                mix: 1.0,
                invert_left: false,
                oversampling: 1,
            };
            engine.configure(ep);
            engine.initialize(48000.0);
        }
        Self {
            params,
            engines,
            oversampling,
            last_oversampling: Oversampling::X1,
            bypass_crossfades: std::array::from_fn(|_| BypassCrossfade::<f64>::default()),
            last_bypassed: false,
            bypass_ramp_samples: 1,
            metering: Metering::default(),
            telemetry: GuiTelemetry::new(false),
        }
    }
}

impl Plugin for GregClassAPreamp {
    const NAME: &'static str = "Greg Pre 512";
    const VENDOR: &'static str = "Alberto Gregorio Ferraris";
    const URL: &'static str = "https://github.com/gregslamba-cmyk/Analog-vibe";
    const EMAIL: &'static str = "gregorio.ferraris@proton.me";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    const AUDIO_IO_LAYOUTS: &[AudioIOLayout] = &[
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(1),
            main_output_channels: NonZeroU32::new(1),
            aux_input_ports: &[],
            aux_output_ports: &[],
            names: PortNames { layout: None, main_input: None, main_output: None, aux_inputs: &[], aux_outputs: &[] },
        },
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(2),
            main_output_channels: NonZeroU32::new(2),
            aux_input_ports: &[],
            aux_output_ports: &[],
            names: PortNames { layout: None, main_input: None, main_output: None, aux_inputs: &[], aux_outputs: &[] },
        },
    ];

    const MIDI_INPUT: MidiConfig = MidiConfig::None;
    const MIDI_OUTPUT: MidiConfig = MidiConfig::None;
    const SAMPLE_ACCURATE_AUTOMATION: bool = true;
    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> { self.params.clone() }

    fn initialize(
        &mut self,
        audio_io_layout: &AudioIOLayout,
        buffer_config: &BufferConfig,
        _context: &mut impl InitContext<Self>,
    ) -> bool {
        self.oversampling = self.params.oversampling.value();
        if self.last_oversampling != self.oversampling {
            self.last_oversampling = self.oversampling;
        }

        let cc = audio_io_layout.main_input_channels.map(|c| c.get() as usize).unwrap_or(0);
        for (_ch, engine) in self.engines.iter_mut().enumerate().take(cc) {
            let ep = ClassAPreampEngineParams {
                input_gain_db: self.params.gain.value() as f64,
                drive_db: 0.0,
                output_trim_db: 0.0,
                mix: self.params.mix.value() as f64,
                invert_left: self.params.invert_left.value(),
                oversampling: self.params.oversampling.value() as u32,
            };
            if !engine.configure(ep) {
                return false;
            }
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
        for cf in &mut self.bypass_crossfades {
            cf.set_bypassed(self.last_bypassed, 0);
        }
        for engine in self.engines.iter_mut() {
            engine.reset();
        }
    }

    fn process(&mut self, buffer: &mut Buffer, _aux: &mut AuxiliaryBuffers, _context: &mut impl ProcessContext<Self>) -> ProcessStatus {
        let mix = self.params.mix.value();
        let bypass = self.params.bypass.value();
        let invert_left = self.params.invert_left.value();

        if bypass != self.last_bypassed {
            for cf in &mut self.bypass_crossfades {
                cf.set_bypassed(bypass, self.bypass_ramp_samples);
            }
            self.last_bypassed = bypass;
        }

        self.metering.begin_block();

        for mut frame in buffer.iter_samples() {
            for (channel, sample) in frame.iter_mut().enumerate() {
                let input = if sample.is_finite() { *sample } else { 0.0 };
                let xl = if invert_left && channel == 1 { -input as f64 } else { input as f64 };

                let engine = &mut self.engines[channel];
                let ep = ClassAPreampEngineParams {
                    input_gain_db: self.params.gain.value() as f64,
                    drive_db: 0.0,
                    output_trim_db: 0.0,
                    mix: self.params.mix.value() as f64,
                    invert_left,
                    oversampling: self.params.oversampling.value() as u32,
                };
                engine.configure(ep);
                let wet = engine.process(xl, self.params.gain.value() as f64, 0.0, 0.0);

                let dry = input as f64;
                let out = dry * (1.0 - mix as f64) + wet * mix as f64;
                let final_out = if invert_left { -out } else { out };
                let actual_out = if bypass {
                    if invert_left { -input } else { input }
                } else {
                    final_out as f32
                };
                *sample = if actual_out.is_finite() { actual_out } else { input };
                self.metering.record_sample(input, actual_out, 0.0);
            }
        }

        self.metering.publish_block();

        self.telemetry.num_channels.store(buffer.channels() as u32, std::sync::atomic::Ordering::Relaxed);
        let snap = self.metering.snapshot();
        self.telemetry.set_gr_and_phase(snap.gain_reduction_db, snap.phase_correlation);

        ProcessStatus::Normal
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        let telemetry = self.telemetry.clone();
        let params = self.params.clone();
        create_greg_editor_full(
            "Greg Class-A Preamp",
            telemetry,
            move |_cx| {},
            move |cx| {
                VStack::new(cx, |cx| {
                    Label::new(cx, "Advanced Parameters").font_size(12.0).color(Color::rgb(210, 215, 225)).bottom(Pixels(6.0));
                    EnumSwitch::new(cx, EditorData::params, |p| &p.oversampling).width(Pixels(115.0)).height(Pixels(24.0));
                    RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.analog_drift, KnobSize::Small, KnobStyle::ModernRingArc).width(Pixels(115.0)).height(Pixels(24.0));
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.bypass).width(Pixels(115.0)).height(Pixels(24.0));
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.invert_left).width(Pixels(115.0)).height(Pixels(24.0));
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.invert_right).width(Pixels(115.0)).height(Pixels(24.0));
                }).child_space(Pixels(10.0));
            },
            None,
            move |cx| EditorData { params: params.clone() }.build(cx),
            &[] as &[ParamAccess],
        )
    }
}

core_dsp::export_greg_plugin!(
    GregClassAPreamp,
    "com.greg.audio.greg-class-a-preamp",
    "Class-A discrete preamp with oversampling",
    utility
);
