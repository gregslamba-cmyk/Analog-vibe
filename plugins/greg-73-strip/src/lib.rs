//! Host wrapper for the reusable, per-channel 73-style strip graph.
//!
//! The DSP engines live in the plugin layer; this crate adapts them to CLAP and
//! VST3 while allocating channel and conversion buffers only during initialize.
//!
//! Copyright (c) 2026 Alberto Gregorio Ferraris. All rights reserved.

#![forbid(unsafe_code)]
#![allow(
    unknown_lints,
    semicolon_in_expressions_from_non_local_macros,
    clippy::too_many_arguments
)]

mod editor;
mod params;

use std::sync::Arc;

use core_dsp::core_dsp_modules::panic_protection::{PanicProtection, ProtectionResult};
use core_dsp::core_dsp_modules::realtime_controls::BypassCrossfade;
use greg_gui_core::GuiTelemetry;
use nih_plug::prelude::*;
use params::StripParams;
use plugin_support::DYNAMICS_IO_LAYOUTS;

const STRIP_CHANNELS: usize = 8;

struct Greg73Strip {
    params: Arc<StripParams>,
    graph: Option<greg_73_strip_engine::ChannelStripMultiChannel>,
    bypass_crossfades: [BypassCrossfade<f32>; STRIP_CHANNELS],
    input_scratch: [Vec<f64>; STRIP_CHANNELS],
    output_scratch: [Vec<f64>; STRIP_CHANNELS],
    dry_scratch: [Vec<f64>; STRIP_CHANNELS],
    sidechain_scratch: [Vec<f64>; STRIP_CHANNELS],
    sample_rate: f64,
    max_block_size: usize,
    bypass_ramp_samples: u32,
    last_bypassed: bool,
    panic_protection: PanicProtection,
    telemetry: Arc<GuiTelemetry>,
}

impl Default for Greg73Strip {
    fn default() -> Self {
        Self {
            params: Arc::new(StripParams::default()),
            graph: None,
            bypass_crossfades: [BypassCrossfade::default(); STRIP_CHANNELS],
            input_scratch: std::array::from_fn(|_| Vec::new()),
            output_scratch: std::array::from_fn(|_| Vec::new()),
            dry_scratch: std::array::from_fn(|_| Vec::new()),
            sidechain_scratch: std::array::from_fn(|_| Vec::new()),
            sample_rate: 48_000.0,
            max_block_size: 1,
            bypass_ramp_samples: 240,
            last_bypassed: false,
            panic_protection: PanicProtection::default(),
            telemetry: GuiTelemetry::new(true),
        }
    }
}

impl Plugin for Greg73Strip {
    const NAME: &'static str = "Greg 1073 Strip";
    const VENDOR: &'static str = core_dsp::core_dsp_modules::plugin_export::VENDOR;
    const URL: &'static str = core_dsp::core_dsp_modules::plugin_export::URL;
    const EMAIL: &'static str = core_dsp::core_dsp_modules::plugin_export::EMAIL;
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");
    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &DYNAMICS_IO_LAYOUTS;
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
        let Some(channels) = audio_io_layout
            .main_input_channels
            .map(|count| count.get() as usize)
            .filter(|count| (1..=STRIP_CHANNELS).contains(count))
        else {
            return false;
        };
        let sample_rate = buffer_config.sample_rate as f64;
        if !sample_rate.is_finite() || sample_rate <= 0.0 {
            return false;
        }
        self.sample_rate = sample_rate;
        self.max_block_size = (buffer_config.max_buffer_size as usize).max(1);
        for scratch in self
            .input_scratch
            .iter_mut()
            .chain(self.output_scratch.iter_mut())
            .chain(self.dry_scratch.iter_mut())
            .chain(self.sidechain_scratch.iter_mut())
        {
            scratch.resize(self.max_block_size, 0.0);
        }
        let graph = match greg_73_strip_engine::ChannelStripMultiChannel::new(
            sample_rate,
            self.max_block_size,
            channels,
            self.params.engine_parameters(),
        ) {
            Ok(graph) => graph,
            Err(_) => return false,
        };
        let latency = graph.latency_samples();
        let Ok(latency) = u32::try_from(latency) else {
            return false;
        };
        context.set_latency_samples(latency);
        self.graph = Some(graph);
        self.bypass_ramp_samples = (sample_rate * 0.005).round().max(1.0) as u32;
        self.last_bypassed = self.params.bypass.value();
        for crossfade in &mut self.bypass_crossfades {
            crossfade.set_bypassed(self.last_bypassed, 0);
        }
        true
    }

    fn reset(&mut self) {
        if let Some(graph) = self.graph.as_mut() {
            graph.reset();
        }
        self.last_bypassed = self.params.bypass.value();
        for crossfade in &mut self.bypass_crossfades {
            crossfade.set_bypassed(self.last_bypassed, 0);
        }
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        editor::create_editor(self.params.clone(), self.telemetry.clone())
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        aux: &mut AuxiliaryBuffers,
        _context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        if self.panic_protection.is_disabled() {
            for channel in buffer.as_slice() {
                for sample in channel.iter_mut() {
                    *sample = 0.0;
                }
            }
            return ProcessStatus::Error("channel strip DSP protection is latched");
        }
        let Some(graph) = self.graph.as_mut() else {
            return ProcessStatus::Error("channel strip graph was not initialized");
        };
        let channels = buffer.channels().min(STRIP_CHANNELS);
        if channels == 0 || buffer.samples() == 0 {
            return ProcessStatus::Normal;
        }
        let active_channels = self
            .params
            .channel_setup
            .value()
            .channel_count()
            .unwrap_or(channels)
            .min(channels);
        let use_sidechain =
            self.params.external_sidechain.value() || self.params.sidechain_listen.value();
        let sidechain_listen = self.params.sidechain_listen.value();
        let sidechain_buffers = if use_sidechain {
            aux.inputs
                .first_mut()
                .map(|sidechain| sidechain.as_slice_immutable())
        } else {
            None
        };
        let sidechain_channels = sidechain_buffers
            .map(|sidechain| sidechain.len().min(STRIP_CHANNELS))
            .unwrap_or(0);
        let bypassed = self.params.bypass.value();
        if bypassed != self.last_bypassed {
            for crossfade in &mut self.bypass_crossfades {
                crossfade.set_bypassed(bypassed, self.bypass_ramp_samples);
            }
            self.last_bypassed = bypassed;
        }
        graph.set_parameters(self.params.engine_parameters());
        let output_gain = 10.0_f64.powf(self.params.output_gain_db.value() as f64 / 20.0);
        let mix = self.params.mix.value() as f64;
        let pan = self.params.pan.value() as f64;
        let left_pan = if pan > 0.0 {
            (pan * std::f64::consts::FRAC_PI_2).cos()
        } else {
            1.0
        };
        let right_pan = if pan < 0.0 {
            (pan.abs() * std::f64::consts::FRAC_PI_2).cos()
        } else {
            1.0
        };
        let sample_count = buffer.samples();
        let chunk_size = self.max_block_size.max(1);
        let telemetry = &self.telemetry;
        let protection = &self.panic_protection;
        let inputs_scratch = &mut self.input_scratch;
        let outputs_scratch = &mut self.output_scratch;
        let dry_scratch = &mut self.dry_scratch;
        let sidechain_scratch = &mut self.sidechain_scratch;
        let crossfades = &mut self.bypass_crossfades;
        let result = protection.run(|| {
            let mut input_peak = 0.0_f64;
            let mut output_peak = 0.0_f64;
            for offset in (0..sample_count).step_by(chunk_size) {
                let count = (sample_count - offset).min(chunk_size);
                let end = offset + count;
                let source_buffers = buffer.as_slice_immutable();
                for channel in 0..STRIP_CHANNELS {
                    inputs_scratch[channel][..count].fill(0.0);
                    dry_scratch[channel][..count].fill(0.0);
                    sidechain_scratch[channel][..count].fill(0.0);
                    if channel < channels
                        && let Some(source) = source_buffers
                            .get(channel)
                            .and_then(|samples| samples.get(offset..end))
                    {
                        for (index, sample) in source.iter().enumerate() {
                            let value = if sample.is_finite() {
                                *sample as f64
                            } else {
                                0.0
                            };
                            dry_scratch[channel][index] = value;
                            if channel < active_channels {
                                inputs_scratch[channel][index] = value;
                            }
                            input_peak = input_peak.max(value.abs());
                        }
                    }
                    let sidechain_channel = match sidechain_channels {
                        1 => Some(0),
                        2 => Some(channel % 2),
                        _ => Some(channel),
                    };
                    if let Some(source) = sidechain_buffers
                        .and_then(|buffers| sidechain_channel.and_then(|index| buffers.get(index)))
                        .and_then(|samples| samples.get(offset..end))
                    {
                        for (index, sample) in source.iter().enumerate() {
                            sidechain_scratch[channel][index] = if sample.is_finite() {
                                *sample as f64
                            } else {
                                f64::NAN
                            };
                        }
                    }
                    outputs_scratch[channel][..count].fill(0.0);
                }
                let channel_inputs: [&[f64]; STRIP_CHANNELS] =
                    std::array::from_fn(|channel| &inputs_scratch[channel][..count]);
                let channel_sidechains: [&[f64]; STRIP_CHANNELS] =
                    std::array::from_fn(|channel| &sidechain_scratch[channel][..count]);
                {
                    let [out0, out1, out2, out3, out4, out5, out6, out7] = outputs_scratch;
                    let mut channel_outputs: [&mut [f64]; STRIP_CHANNELS] = [
                        &mut out0[..count],
                        &mut out1[..count],
                        &mut out2[..count],
                        &mut out3[..count],
                        &mut out4[..count],
                        &mut out5[..count],
                        &mut out6[..count],
                        &mut out7[..count],
                    ];
                    graph.process_with_sidechain(
                        &channel_inputs[..channels],
                        &mut channel_outputs[..channels],
                        &channel_sidechains[..sidechain_channels],
                        count,
                    );
                }

                let output_buffers = buffer.as_slice();
                for channel in 0..active_channels {
                    let Some(destination) = output_buffers
                        .get_mut(channel)
                        .and_then(|samples| samples.get_mut(offset..end))
                    else {
                        continue;
                    };
                    for (index, sample) in destination.iter_mut().enumerate() {
                        let pan_gain = match channel {
                            0 if channels >= 2 => left_pan,
                            1 if channels >= 2 => right_pan,
                            _ => 1.0,
                        };
                        let dry = dry_scratch[channel][index];
                        let wet_source = if sidechain_listen && sidechain_channels > 0 {
                            let sidechain = sidechain_scratch[channel][index];
                            if sidechain.is_finite() {
                                sidechain
                            } else {
                                dry
                            }
                        } else {
                            outputs_scratch[channel][index]
                        };
                        let wet = wet_source * output_gain * pan_gain;
                        let mixed = dry + (wet - dry) * mix;
                        let output = crossfades[channel].process(dry as f32, mixed as f32);
                        *sample = if output.is_finite() { output } else { 0.0 };
                        output_peak = output_peak.max((*sample as f64).abs());
                    }
                }
            }
            let to_linear = |value: f64| value as f32;
            let gr = graph.gain_reduction_db();
            telemetry
                .num_channels
                .store(channels as u32, std::sync::atomic::Ordering::Relaxed);
            telemetry.push_in_peak(0, to_linear(input_peak));
            telemetry.push_out_peak(0, to_linear(output_peak));
            // Telemetry expects negative dB for gain reduction meter!
            telemetry.set_gr_and_phase(-gr.abs() as f32, 1.0);
        });
        if matches!(result, ProtectionResult::Tripped) {
            for channel in buffer.as_slice() {
                for sample in channel.iter_mut() {
                    *sample = 0.0;
                }
            }
            return ProcessStatus::Error("channel strip DSP protection tripped");
        }
        ProcessStatus::Normal
    }
}

core_dsp::export_greg_plugin!(
    Greg73Strip,
    "com.greg.audio.greg-73-strip",
    "Modular eight-channel analog preamp, equalizer, dynamics, and output strip",
    compressor
);
