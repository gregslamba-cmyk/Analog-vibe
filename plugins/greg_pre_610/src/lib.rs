#![forbid(unsafe_code)]
#![allow(unknown_lints, semicolon_in_expressions_from_non_local_macros)]

use std::sync::Arc;
use std::sync::atomic::Ordering;

use core_dsp::core_dsp_modules::{
    metering::Metering,
    realtime_controls::BypassCrossfade,
};
use nih_plug::prelude::*;
use nih_plug_vizia::vizia::prelude::*;
use greg_pre_610_engine::{Pre610Engine, Pre610EngineParams};
use greg_gui_core::{create_greg_editor_with_params, GuiTelemetry};
use plugin_support::{CommonChannelParams, MAX_AUDIO_CHANNELS};

#[derive(Clone, Lens)]
struct EditorData {
    #[allow(dead_code)]
    params: Arc<GregPre610Params>,
}

impl Model for EditorData {}

#[derive(Enum, Debug, PartialEq, Eq, Clone, Copy, Default)]
enum InputImpedanceParam {
    #[default]
    Mic500,
    Mic2k,
    HiZ,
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

#[derive(Params)]
struct GregPre610Params {
    #[id = "bypass"]
    bypass: BoolParam,
    #[id = "oversampling"]
    oversampling: EnumParam<Oversampling>,
    input_impedance: EnumParam<InputImpedanceParam>,
    drive_db: FloatParam,
    output_trim_db: FloatParam,
    mix: FloatParam,
    #[allow(dead_code)]
    invert_left: BoolParam,
    #[allow(dead_code)]
    invert_right: BoolParam,
    #[allow(dead_code)]
    channel_setup: CommonChannelParams,
}

impl Default for GregPre610Params {
    fn default() -> Self {
        Self {
            bypass: BoolParam::new("Bypass", false).make_bypass(),
            oversampling: EnumParam::new("Oversampling", Oversampling::X1),
            input_impedance: EnumParam::new("Input Impedance", InputImpedanceParam::default()),
            drive_db: FloatParam::new(
                "Drive",
                0.0,
                FloatRange::Linear { min: 0.0, max: 24.0 },
            ).with_smoother(SmoothingStyle::Linear(10.0)),
            output_trim_db: FloatParam::new(
                "Output Trim",
                0.0,
                FloatRange::Linear { min: -24.0, max: 12.0 },
            ).with_smoother(SmoothingStyle::Linear(10.0)),
            mix: FloatParam::new(
                "Mix",
                1.0,
                FloatRange::Linear { min: 0.0, max: 1.0 },
            ).with_smoother(SmoothingStyle::Linear(10.0)),
            invert_left: BoolParam::new("Invert Left Polarity", false),
            invert_right: BoolParam::new("Invert Right Polarity", false),
            channel_setup: CommonChannelParams::default(),
        }
    }
}

struct GregPre610 {
    params: Arc<GregPre610Params>,
    engines: [Pre610Engine; MAX_AUDIO_CHANNELS],
    bypass_crossfades: [BypassCrossfade<f64>; MAX_AUDIO_CHANNELS],
    last_bypassed: bool,
    sample_rate: f64,
    metering: Metering,
    telemetry: Arc<GuiTelemetry>,
}

impl Default for GregPre610 {
    fn default() -> Self {
        let params = Arc::new(GregPre610Params::default());
        let mut engines = std::array::from_fn(|_| Pre610Engine::new());
        for engine in engines.iter_mut() {
            engine.initialize(48000.0);
        }
        Self {
            params: params.clone(),
            engines,
            bypass_crossfades: std::array::from_fn(|_| BypassCrossfade::<f64>::default()),
            last_bypassed: false,
            sample_rate: 48_000.0,
            metering: Metering::default(),
            telemetry: GuiTelemetry::new(true),
        }
    }
}

impl Plugin for GregPre610 {
    const NAME: &'static str = "Greg 610 Tube Pre";
    const VENDOR: &'static str = "Alberto Gregorio Ferraris";
    const URL: &'static str = "https://github.com/gregslamba-cmyk/Analog-vibe";
    const EMAIL: &'static str = "info@analog-vibe.example";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");
    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(2),
            main_output_channels: NonZeroU32::new(2),
            ..AudioIOLayout::const_default()
        },
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(1),
            main_output_channels: NonZeroU32::new(1),
            ..AudioIOLayout::const_default()
        },
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(4),
            main_output_channels: NonZeroU32::new(4),
            ..AudioIOLayout::const_default()
        },
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(8),
            main_output_channels: NonZeroU32::new(8),
            ..AudioIOLayout::const_default()
        },
    ];

    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        let params = self.params.clone();
        let telemetry = self.telemetry.clone();
        let tel_main = self.telemetry.clone();
        create_greg_editor_with_params(
            "Greg 610 Tube Pre",
            telemetry,
            move |cx| {
                // MAIN — hardware 610 Tube Pre desktop layout: fianchetti laterali,
                // griglia superiore con TubeGlowWindow (valvole 12AX7), AnalogVuMeter
                // centrale, grande Gain a sinistra e Output Level a destra.
                use greg_gui_core::prelude::*;
                let tel_body = tel_main.clone();
                let tel_meter = tel_main.clone();
                VStack::new(cx, move |cx| {
                    // Griglia superiore: doppia valvola con bagliore ambrato dinamico.
                    HStack::new(cx, move |cx| {
                        TubeGlowWindow { telemetry: tel_body.clone() }
                            .build(cx, |_| {})
                            .width(Pixels(120.0))
                            .height(Pixels(70.0));
                        TubeGlowWindow { telemetry: tel_body.clone() }
                            .build(cx, |_| {})
                            .width(Pixels(120.0))
                            .height(Pixels(70.0));
                    })
                    .height(Pixels(70.0))
                    .child_space(Pixels(8.0));
                    // Corpo: Gain (sx) — AnalogVuMeter (centro) — Output (dx).
                    HStack::new(cx, move |cx| {
                        VStack::new(cx, move |cx| {
                            Label::new(cx, "GAIN").font_size(10.0).color(Color::rgb(210, 215, 225));
                            RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.drive_db, KnobSize::Large, KnobStyle::ClassicChickenHead);
                            Label::new(cx, "IMPEDANCE").font_size(9.0).color(Color::rgb(175, 180, 190));
                            EnumSwitch::new(cx, EditorData::params, |p| &p.input_impedance);
                        })
                        .width(Pixels(150.0))
                        .child_space(Pixels(4.0));
                        AnalogVuMeter { telemetry: tel_meter.clone(), is_output: false }
                            .build(cx, |_| {})
                            .width(Pixels(64.0))
                            .height(Pixels(200.0));
                        VStack::new(cx, move |cx| {
                            Label::new(cx, "OUTPUT LEVEL").font_size(10.0).color(Color::rgb(210, 215, 225));
                            RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.output_trim_db, KnobSize::Large, KnobStyle::ClassicChickenHead);
                        })
                        .width(Pixels(150.0))
                        .child_space(Pixels(4.0));
                    })
                    .height(Pixels(220.0))
                    .child_space(Pixels(12.0))
                    .width(Stretch(1.0))
                    .background_color(Color::rgb(32, 35, 42))
                    .child_space(Pixels(8.0));
                })
                .width(Stretch(1.0))
                .height(Stretch(1.0))
                .child_space(Pixels(6.0));
            },
            move |cx| {
                use greg_gui_core::prelude::*;
                VStack::new(cx, |cx| {
                    Label::new(cx, "Advanced Parameters")
                        .font_size(12.0)
                        .color(Color::rgb(210, 215, 225))
                        .bottom(Pixels(6.0));
                    RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.mix, KnobSize::Medium, KnobStyle::ClassicChickenHead)
                        .width(Pixels(115.0))
                        .height(Pixels(24.0));
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.invert_left)
                        .width(Pixels(115.0))
                        .height(Pixels(24.0));
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.invert_right)
                        .width(Pixels(115.0))
                        .height(Pixels(24.0));
                    EnumSwitch::new(cx, EditorData::params, |p| &p.oversampling)
                        .width(Pixels(115.0))
                        .height(Pixels(24.0));
                })
                .child_space(Pixels(10.0));
            },
            None,
            move |cx| {
                let p = params.clone();
                EditorData { params: p }.build(cx);
            },
        )
    }

    fn initialize(
        &mut self,
        _audio_io_layout: &AudioIOLayout,
        buffer_config: &BufferConfig,
        _context: &mut impl InitContext<Self>,
    ) -> bool {
        self.sample_rate = buffer_config.sample_rate as f64;
        for engine in self.engines.iter_mut() {
            engine.initialize(buffer_config.sample_rate as f64);
        }
        self.metering.begin_block();
        true
    }

    fn reset(&mut self) {
        for engine in self.engines.iter_mut() {
            engine.reset();
        }
        for _cf in self.bypass_crossfades.iter_mut() {
            // No public reset for BypassCrossfade; leave as-is
        }
        self.metering.begin_block();
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        _context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        let params = self.params.clone();
        let bypassed = params.bypass.value();

        if bypassed != self.last_bypassed {
            self.last_bypassed = bypassed;
            self.metering.begin_block();
        }

        self.metering.begin_block();

        let num_channels = buffer.channels().min(MAX_AUDIO_CHANNELS);
        let channel_slices = buffer.as_slice();

        // Configure engines once per channel
        for ch in 0..num_channels {
            let engine = &mut self.engines[ch];
            engine.configure(self.sample_rate, Pre610EngineParams {
                input_impedance: match params.input_impedance.value() {
                    InputImpedanceParam::Mic500 => greg_pre_610_engine::InputImpedance::Mic500,
                    InputImpedanceParam::Mic2k => greg_pre_610_engine::InputImpedance::Mic2k,
                    InputImpedanceParam::HiZ => greg_pre_610_engine::InputImpedance::HiZ,
                },
                drive_db: params.drive_db.value() as f64,
                output_trim_db: params.output_trim_db.value() as f64,
                auto_unity_gain: true,
                mix: params.mix.value() as f64,
                tone: greg_pre_610_engine::ToneParams::default(),
            });
        }

        // Process each channel's samples
        for (ch, channel_samples) in channel_slices.iter_mut().enumerate().take(num_channels) {
            let engine = &mut self.engines[ch];
            for s in channel_samples.iter_mut() {
                let input_val = if s.is_finite() { *s } else { 0.0 };
                let out = engine.process(input_val as f64);
                *s = finite(out as f32);
                self.metering.record_sample(input_val, out as f32, 0.0);
            }
        }

        self.metering.publish_block();

        let snap = self.metering.snapshot();
        let to_lin = |d: f32| -> f32 { 10.0f32.powf(d * 0.05) };
        if snap.input_peak_dbfs.is_finite() { self.telemetry.push_in_peak(0, to_lin(snap.input_peak_dbfs)); }
        if snap.output_peak_dbfs.is_finite() { self.telemetry.push_out_peak(0, to_lin(snap.output_peak_dbfs)); }
        self.telemetry.set_gr_and_phase(snap.gain_reduction_db, snap.phase_correlation);

        self.telemetry.num_channels.store(num_channels as u32, Ordering::Relaxed);

        ProcessStatus::Normal
    }
}

core_dsp::export_greg_plugin!(
    GregPre610,
    "com.greg.audio.greg-pre-610",
    "Tube preamp with impedance selector, drive, tone, and output trim"
);

/// Finite helper — replaces any non-finite f32 sample with 0.0.
fn finite(s: f32) -> f32 {
    if s.is_finite() { s } else { 0.0 }
}
