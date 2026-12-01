#![forbid(unsafe_code)]
#![allow(unknown_lints, semicolon_in_expressions_from_non_local_macros)]

use std::sync::{Arc, atomic::Ordering};

use core_dsp::core_dsp_modules::{
    metering::Metering,
    panic_protection::{PanicProtection, ProtectionResult},
    preamp_discrete::DiscretePreamp,
};
use nih_plug::prelude::*;
use nih_plug_vizia::vizia::prelude::*;
use greg_gui_core::{create_greg_editor_full, GuiTelemetry, ParamAccess};
use plugin_support::CommonChannelParams;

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
            channel_setup: CommonChannelParams::default(),
        }
    }
}

struct GregClassAPreamp {
    params: Arc<GregClassAPreampParams>,
    oversampling: Oversampling,
    last_oversampling: Oversampling,
    preamp: DiscretePreamp,
    metering: Metering,
    panic_protection: PanicProtection,
    telemetry: Arc<GuiTelemetry>,
}

impl Default for GregClassAPreamp {
    fn default() -> Self {
        let params = Arc::new(GregClassAPreampParams::default());
        let oversampling = params.oversampling.value();
        Self {
            params,
            oversampling,
            last_oversampling: Oversampling::X1,
            preamp: DiscretePreamp::new(48000.0),
            metering: Metering::default(),
            panic_protection: PanicProtection::default(),
            telemetry: GuiTelemetry::new(false),
        }
    }
}

impl Plugin for GregClassAPreamp {
    const NAME: &'static str = "Greg Class-A Preamp";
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
        _audio_io_layout: &AudioIOLayout,
        _buffer_config: &BufferConfig,
        _context: &mut impl InitContext<Self>,
    ) -> bool {
        self.oversampling = self.params.oversampling.value();
        if self.last_oversampling != self.oversampling {
            self.last_oversampling = self.oversampling;
        }
        true
    }

    fn reset(&mut self) {
        self.preamp.reset();
    }

    fn process(&mut self, buffer: &mut Buffer, _aux: &mut AuxiliaryBuffers, _context: &mut impl ProcessContext<Self>) -> ProcessStatus {
        let gain_lin = 10.0_f64.powf(self.params.gain.value() as f64 / 20.0);
        let mix = self.params.mix.value();
        let bypass = self.params.bypass.value();
        let invert_left = self.params.invert_left.value();

        self.metering.begin_block();
        let pr = self.panic_protection.run(|| {
            for mut frame in buffer.iter_samples() {
                for sample in frame.iter_mut() {
                    let input = if sample.is_finite() { *sample } else { 0.0 };
                    let dry = input;
                    let wet = dry * gain_lin as f32;
                    let out = dry * (1.0 - mix) + wet * mix;
                    let final_out = if bypass {
                        if invert_left { -dry } else { dry }
                    } else {
                        if invert_left { -out } else { out }
                    };
                    *sample = if final_out.is_finite() { final_out } else { dry };
                    self.metering.record_sample(input, final_out, 0.0);
                }
            }
        });
        self.metering.publish_block();

        self.telemetry.num_channels.store(buffer.channels() as u32, Ordering::Relaxed);
        let snap = self.metering.snapshot();
        self.telemetry.set_gr_and_phase(snap.gain_reduction_db, snap.phase_correlation);

        if pr == ProtectionResult::Tripped {
            silence_buffer(buffer);
        }

        ProcessStatus::Normal
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        let telemetry = self.telemetry.clone();
        let params = self.params.clone();
        create_greg_editor_full(
            "Greg Class-A Preamp",
            telemetry,
            move |_cx| {},
            move |_cx| {},
            None,
            move |cx| EditorData { params: params.clone() }.build(cx),
            &[] as &[ParamAccess],
        )
    }
}

fn silence_buffer(buffer: &mut Buffer) {
    for mut frame in buffer.iter_samples() {
        for sample in frame.iter_mut() {
            *sample = 0.0;
        }
    }
}

core_dsp::export_greg_plugin!(
    GregClassAPreamp,
    "com.greg.audio.greg-class-a-preamp",
    "Class-A discrete preamp with oversampling",
    utility
);
