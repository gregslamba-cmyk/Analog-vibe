#![forbid(unsafe_code)]
#![allow(unknown_lints, semicolon_in_expressions_from_non_local_macros)]

mod crossover;

use std::sync::{Arc, atomic::Ordering};

use core_dsp::core_dsp_modules::{
    metering::Metering,
    panic_protection::{PanicProtection, ProtectionResult},
    realtime_controls::{BypassCrossfade, LatencyDelay},
};
use crossover::{BandCount, ChannelCrossover, CrossoverMode};
use greg_gui_core::prelude::*;
use greg_gui_core::{
    EnumSwitch, GuiTelemetry, KnobSize, ParamDef, RotaryKnob, ToggleSwitch,
    create_greg_editor_with_params,
};
use nih_plug::prelude::*;

#[derive(Clone, Lens)]
struct EditorData {
    params: Arc<RackParams>,
}

impl Model for EditorData {}

#[derive(Params)]
struct RackParams {
    #[id = "band_count"]
    band_count: EnumParam<BandCount>,
    #[id = "crossover_mode"]
    crossover_mode: EnumParam<CrossoverMode>,
    #[id = "band_1_gain"]
    band_1_gain: FloatParam,
    #[id = "band_2_gain"]
    band_2_gain: FloatParam,
    #[id = "band_3_gain"]
    band_3_gain: FloatParam,
    #[id = "band_4_gain"]
    band_4_gain: FloatParam,
    #[id = "bypass"]
    bypass: BoolParam,
    #[allow(dead_code)]
    #[id = "Oversampling"]
    oversampling: EnumParam<Oversampling>,
    #[allow(dead_code)]
    #[id = "invert_left"]
    invert_left: BoolParam,
    #[allow(dead_code)]
    #[id = "invert_right"]
    invert_right: BoolParam,
}

impl Default for RackParams {
    fn default() -> Self {
        Self {
            band_count: EnumParam::new("Bands", BandCount::Two),
            crossover_mode: EnumParam::new("Crossover", CrossoverMode::MinimumPhase),
            band_1_gain: band_gain_param("Band 1 Gain"),
            band_2_gain: band_gain_param("Band 2 Gain"),
            band_3_gain: band_gain_param("Band 3 Gain"),
            band_4_gain: band_gain_param("Band 4 Gain"),
            bypass: BoolParam::new("Bypass", false),
            oversampling: EnumParam::new("Oversampling", Oversampling::X1),
            invert_left: BoolParam::new("Invert Left Polarity", false),
            invert_right: BoolParam::new("Invert Right Polarity", false),
        }
    }
}

fn band_gain_param(name: &'static str) -> FloatParam {
    FloatParam::new(
        name,
        0.0,
        FloatRange::Linear {
            min: -24.0,
            max: 24.0,
        },
    )
    .with_unit(" dB")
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

// [Direttore Autorizzato — non modificare senza revisione Cline]
struct GregMultibandRack {
    params: Arc<RackParams>,
    crossovers: [Option<ChannelCrossover>; 8],
    bypass_crossfades: [BypassCrossfade<f64>; 8],
    dry_delays: [LatencyDelay<f64, 128>; 8],
    wet_delays: [LatencyDelay<f64, 128>; 8],
    last_mode: CrossoverMode,
    last_band_count: BandCount,
    last_bypassed: bool,
    bypass_ramp_samples: u32,
    channel_count: usize,
    panic_protection: PanicProtection,
    metering: Metering,
    telemetry: Arc<GuiTelemetry>,
}

impl Default for GregMultibandRack {
    fn default() -> Self {
        Self {
            params: Arc::new(RackParams::default()),
            crossovers: std::array::from_fn(|_| None),
            bypass_crossfades: [BypassCrossfade::default(); 8],
            dry_delays: [LatencyDelay::default(); 8],
            wet_delays: [LatencyDelay::default(); 8],
            last_mode: CrossoverMode::MinimumPhase,
            last_band_count: BandCount::Two,
            last_bypassed: false,
            bypass_ramp_samples: 1,
            channel_count: 0,
            panic_protection: PanicProtection::default(),
            metering: Metering::default(),
            telemetry: GuiTelemetry::new(true),
        }
    }
}

impl Plugin for GregMultibandRack {
    const NAME: &'static str = "Greg Multiband Rack";
    const VENDOR: &'static str = core_dsp::core_dsp_modules::plugin_export::VENDOR;
    const URL: &'static str = core_dsp::core_dsp_modules::plugin_export::URL;
    const EMAIL: &'static str = core_dsp::core_dsp_modules::plugin_export::EMAIL;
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
        if !(1..=self.crossovers.len()).contains(&channel_count) {
            return false;
        }

        let sample_rate = f64::from(buffer_config.sample_rate);
        for crossover in &mut self.crossovers {
            *crossover = ChannelCrossover::new(sample_rate);
            if crossover.is_none() {
                return false;
            }
        }
        self.channel_count = channel_count;
        self.bypass_ramp_samples = (buffer_config.sample_rate * 0.005).round().max(1.0) as u32;
        self.last_mode = self.params.crossover_mode.value();
        self.last_band_count = self.params.band_count.value();
        self.last_bypassed = self.params.bypass.value();
        let latency = CrossoverMode::LinearPhase.latency_samples() as usize;
        for channel in 0..self.crossovers.len() {
            self.dry_delays[channel].reset();
            self.wet_delays[channel].reset();
            if !self.dry_delays[channel].set_delay_samples(latency)
                || !self.wet_delays[channel].set_delay_samples(latency)
            {
                return false;
            }
            self.bypass_crossfades[channel].set_bypassed(self.last_bypassed, 0);
        }
        context.set_latency_samples(latency as u32);
        true
    }

    fn reset(&mut self) {
        for crossover in self.crossovers.iter_mut().flatten() {
            crossover.reset();
        }
        for delay in &mut self.dry_delays {
            delay.reset();
        }
        for delay in &mut self.wet_delays {
            delay.reset();
        }
        self.last_mode = self.params.crossover_mode.value();
        self.last_band_count = self.params.band_count.value();
        self.last_bypassed = self.params.bypass.value();
        for crossfade in &mut self.bypass_crossfades {
            crossfade.set_bypassed(self.last_bypassed, 0);
        }
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        let params = self.params.clone();
        let definitions: &'static [ParamDef] = greg_gui_core::greg_static_params!(vec![
            ParamDef::enum_switch(
                "Bands",
                Box::new(|cx| {
                    EnumSwitch::new(cx, EditorData::params, |p| &p.band_count);
                })
            ),
            ParamDef::enum_switch(
                "Crossover",
                Box::new(|cx| {
                    EnumSwitch::new(cx, EditorData::params, |p| &p.crossover_mode);
                })
            ),
            ParamDef::knob(
                "Band 1 Gain",
                Box::new(|cx| {
                    RotaryKnob::new(cx, EditorData::params, |p| &p.band_1_gain, KnobSize::Large);
                })
            ),
            ParamDef::knob(
                "Band 2 Gain",
                Box::new(|cx| {
                    RotaryKnob::new(cx, EditorData::params, |p| &p.band_2_gain, KnobSize::Large);
                })
            ),
            ParamDef::knob(
                "Band 3 Gain",
                Box::new(|cx| {
                    RotaryKnob::new(cx, EditorData::params, |p| &p.band_3_gain, KnobSize::Large);
                })
            ),
            ParamDef::knob(
                "Band 4 Gain",
                Box::new(|cx| {
                    RotaryKnob::new(cx, EditorData::params, |p| &p.band_4_gain, KnobSize::Large);
                })
            ),
            ParamDef::toggle(
                "Bypass",
                Box::new(|cx| {
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.bypass);
                })
            ),
        ]);
        create_greg_editor_with_params(
            "Greg Multiband Rack",
            self.telemetry.clone(),
            move |_| {},
            move |cx| {
                VStack::new(cx, |cx| {
                    Label::new(cx, "Advanced Parameters").font_size(12.0).color(Color::rgb(210, 215, 225)).bottom(Pixels(6.0));
                    EnumSwitch::new(cx, EditorData::params, |p| &p.oversampling).width(Pixels(115.0)).height(Pixels(24.0));
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.bypass).width(Pixels(115.0)).height(Pixels(24.0));
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.invert_left).width(Pixels(115.0)).height(Pixels(24.0));
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.invert_right).width(Pixels(115.0)).height(Pixels(24.0));
                }).child_space(Pixels(10.0));
            },
            Some(definitions),
            move |cx| {
                EditorData {
                    params: params.clone(),
                }
                .build(cx)
            },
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
        let mode = self.params.crossover_mode.value();
        let band_count = self.params.band_count.value();
        if mode != self.last_mode || band_count != self.last_band_count {
            for crossover in self.crossovers.iter_mut().flatten() {
                crossover.reset();
            }
            if mode != self.last_mode {
                for delay in &mut self.wet_delays {
                    delay.reset();
                }
            }
            self.last_mode = mode;
            self.last_band_count = band_count;
        }

        let bypassed = self.params.bypass.value();
        if bypassed != self.last_bypassed {
            for crossfade in &mut self.bypass_crossfades {
                crossfade.set_bypassed(bypassed, self.bypass_ramp_samples);
            }
            self.last_bypassed = bypassed;
        }

        let gains = [
            db_to_linear(self.params.band_1_gain.value()),
            db_to_linear(self.params.band_2_gain.value()),
            db_to_linear(self.params.band_3_gain.value()),
            db_to_linear(self.params.band_4_gain.value()),
        ];
        let channel_count = buffer.channels().min(self.channel_count);
        self.metering.begin_block();
        let protection = self.panic_protection.run(|| {
            for mut frame in buffer.iter_samples() {
                for (channel, sample) in frame.iter_mut().enumerate().take(channel_count) {
                    let input = if sample.is_finite() {
                        f64::from(*sample)
                    } else {
                        0.0
                    };
                    let Some(crossover) = self.crossovers[channel].as_mut() else {
                        *sample = 0.0;
                        continue;
                    };
                    let mut bands = [0.0; 4];
                    crossover.process_sample(input, mode, band_count, &mut bands);
                    let mut wet = bands
                        .iter()
                        .zip(gains)
                        .take(band_count.count())
                        .map(|(band, gain)| band * gain)
                        .sum::<f64>();
                    if mode == CrossoverMode::MinimumPhase {
                        wet = self.wet_delays[channel].process(wet);
                    }
                    let dry = self.dry_delays[channel].process(input);
                    let output = self.bypass_crossfades[channel].process(dry, wet);
                    *sample = finite_f32(output as f32);
                    self.metering.record_sample(input as f32, *sample, 0.0);
                    self.telemetry.push_in_peak(channel, input.abs() as f32);
                    self.telemetry.push_out_peak(channel, output.abs() as f32);
                }
            }
        });

        self.metering.publish_block();
        self.telemetry
            .num_channels
            .store(channel_count as u32, Ordering::Relaxed);
        let snapshot = self.metering.snapshot();
        self.telemetry
            .set_gr_and_phase(snapshot.gain_reduction_db, snapshot.phase_correlation);
        if protection == ProtectionResult::Tripped {
            silence_buffer(buffer);
        }
        ProcessStatus::Normal
    }
}

fn db_to_linear(value: f32) -> f64 {
    10.0_f64.powf(f64::from(value.clamp(-24.0, 24.0)) / 20.0)
}

fn finite_f32(value: f32) -> f32 {
    if value.is_finite() { value } else { 0.0 }
}

fn silence_buffer(buffer: &mut Buffer) {
    for mut frame in buffer.iter_samples() {
        for sample in frame.iter_mut() {
            *sample = 0.0;
        }
    }
}

core_dsp::export_greg_plugin!(
    GregMultibandRack,
    "com.greg.audio.greg-multiband-rack",
    "Configurable multiband crossover rack",
    utility
);
