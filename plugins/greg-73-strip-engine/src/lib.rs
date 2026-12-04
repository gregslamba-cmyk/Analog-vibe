//! Single-channel graph engine for the Greg 73 channel strip.
//!
//! The compiled graph reuses the standalone preamp, EQ, and compressor
//! engines in serial order. Graph construction and parameter storage
//! allocation happen outside the audio callback.
//!
//! Copyright (c) 2026 Alberto Gregorio Ferraris. All rights reserved.

#![forbid(unsafe_code)]

mod multichannel;
mod nodes;
mod sidechain;

pub use multichannel::{ChannelStripEngineError, ChannelStripMultiChannel};

use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

use core_dsp::core_dsp_modules::console_output_color::ConsoleOutputColorParams;
use core_dsp::core_dsp_modules::dsp_graph::{
    AudioGraphBuilder, CompiledAudioGraph, GraphCompileError,
};
use greg_73_comp_engine::CompressorParameters;
use greg_73_eq_engine::EqParameters;
use greg_73_gain_engine::PreampRevision;
use nodes::{CompressorNode, EqNode, OutputColorNode, PreampNode};
use sidechain::SidechainBuffer;

/// Parameters for one independent strip channel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChannelStripParameters {
    /// Preamplifier revision and calibration.
    pub preamp_revision: PreampRevision,
    /// Preamplifier gain in dB.
    pub preamp_gain_db: f64,
    /// Preamplifier drive, in the standalone engine's native units.
    pub preamp_drive: f64,
    /// Preamplifier output level in dB.
    pub preamp_output_level_db: f64,
    /// Inductor EQ controls.
    pub eq: EqParameters,
    /// VCA compressor controls.
    pub compressor: CompressorParameters,
    /// Console output transformer controls.
    pub output_color: ConsoleOutputColorParams,
}

impl Default for ChannelStripParameters {
    fn default() -> Self {
        Self {
            preamp_revision: PreampRevision::Rev73,
            preamp_gain_db: 0.0,
            preamp_drive: 1.0,
            preamp_output_level_db: 0.0,
            eq: EqParameters::default(),
            compressor: CompressorParameters::default(),
            output_color: ConsoleOutputColorParams::default(),
        }
    }
}

/// One precompiled channel path: preamp → EQ → compressor.
pub struct ChannelStripChannel {
    graph: CompiledAudioGraph,
    parameters: Arc<ParameterBank>,
    sidechain: Arc<SidechainBuffer>,
    compressor_gr: Arc<AtomicU64>,
}

impl ChannelStripChannel {
    /// Builds one channel graph for `sample_rate` Hz and the maximum block size.
    pub fn new(
        sample_rate: f64,
        max_block_size: usize,
        parameters: ChannelStripParameters,
    ) -> Result<Self, GraphCompileError> {
        let shared = Arc::new(ParameterBank::new(parameters));
        let sidechain = SidechainBuffer::new(max_block_size);
        Self::with_shared_parameters(sample_rate, max_block_size, shared, sidechain)
    }

    fn with_shared_parameters(
        sample_rate: f64,
        max_block_size: usize,
        shared: Arc<ParameterBank>,
        sidechain: Arc<SidechainBuffer>,
    ) -> Result<Self, GraphCompileError> {
        let mut builder = AudioGraphBuilder::new();
        let compressor_gr = Arc::new(AtomicU64::new(0));
        let preamp = builder.add_node(
            "73_preamp",
            Box::new(PreampNode::new(sample_rate, Arc::clone(&shared))),
        );
        let eq = builder.add_node(
            "73_eq",
            Box::new(EqNode::new(sample_rate, Arc::clone(&shared))),
        );
        let compressor = builder.add_node(
            "73_compressor",
            Box::new(CompressorNode::new(
                sample_rate,
                Arc::clone(&shared),
                Arc::clone(&sidechain),
                Arc::clone(&compressor_gr),
            )),
        );
        let output = builder.add_node(
            "73_output",
            Box::new(OutputColorNode::new(sample_rate, Arc::clone(&shared))),
        );
        builder.connect(preamp, eq)?;
        builder.connect(eq, compressor)?;
        builder.connect(compressor, output)?;
        let graph = builder.compile(sample_rate, max_block_size, 1)?;
        Ok(Self {
            graph,
            parameters: shared,
            sidechain,
            compressor_gr,
        })
    }

    /// Publishes new channel controls for the next processing block.
    pub fn set_parameters(&self, parameters: ChannelStripParameters) {
        self.parameters.store(parameters);
    }

    /// Processes arbitrary-length input in preallocated graph-sized chunks.
    pub fn process(&mut self, input: &[f64], output: &mut [f64]) {
        self.process_with_sidechain(input, None, output);
    }

    /// Processes audio with an optional external detector buffer.
    pub fn process_with_sidechain(
        &mut self,
        input: &[f64],
        sidechain: Option<&[f64]>,
        output: &mut [f64],
    ) {
        output.fill(0.0);
        let sample_count = input.len().min(output.len());
        let block_limit = self.graph.max_block_size();
        let mut offset = 0;
        while offset < sample_count {
            let count = (sample_count - offset).min(block_limit);
            let sidechain_block = sidechain.and_then(|key| key.get(offset..offset + count));
            self.sidechain.write_block(sidechain_block, count);
            self.process_graph_block(
                &input[offset..offset + count],
                &mut output[offset..offset + count],
                count,
            );
            offset += count;
        }
    }

    pub(crate) fn process_prepared(&mut self, input: &[f64], output: &mut [f64]) {
        output.fill(0.0);
        let sample_count = input.len().min(output.len());
        let block_limit = self.graph.max_block_size();
        let mut offset = 0;
        while offset < sample_count {
            let count = (sample_count - offset).min(block_limit);
            self.process_graph_block(
                &input[offset..offset + count],
                &mut output[offset..offset + count],
                count,
            );
            offset += count;
        }
    }

    fn process_graph_block(&mut self, input: &[f64], output: &mut [f64], count: usize) {
        let inputs: [&[f64]; 1] = [input];
        let mut outputs: [&mut [f64]; 1] = [output];
        self.graph.process(&inputs, &mut outputs, count);
    }

    /// Returns the latest computed gain reduction in dB (max across the last block).
    pub fn gain_reduction_db(&self) -> f64 {
        f64::from_bits(self.compressor_gr.load(Ordering::Relaxed))
    }

    /// Returns the compiled graph latency in samples.
    pub fn latency_samples(&self) -> usize {
        self.graph.latency_samples()
    }

    /// Resets all three DSP stages and graph delay state.
    pub fn reset(&mut self) {
        self.sidechain.disable();
        self.graph.reset();
    }
}

struct ParameterBank {
    preamp_gain_db: AtomicU64,
    preamp_drive: AtomicU64,
    preamp_output_level_db: AtomicU64,
    preamp_revision: AtomicU64,
    eq_low_gain_db: AtomicU64,
    eq_hpf_freq_hz: AtomicU64,
    eq_low_freq_hz: AtomicU64,
    eq_mid_freq_hz: AtomicU64,
    eq_mid_gain_db: AtomicU64,
    eq_mid_q: AtomicU64,
    eq_high_gain_db: AtomicU64,
    eq_revision: AtomicU64,
    comp_threshold_db: AtomicU64,
    comp_ratio: AtomicU64,
    comp_attack_ms: AtomicU64,
    comp_release_ms: AtomicU64,
    comp_sidechain_hpf_hz: AtomicU64,
    comp_vca_drive: AtomicU64,
    output_color_mode: AtomicU64,
    output_drive_db: AtomicU64,
    output_hysteresis: AtomicU64,
    output_bass_weight: AtomicU64,
    output_floor_db: AtomicU64,
}

impl ParameterBank {
    fn new(parameters: ChannelStripParameters) -> Self {
        let bank = Self {
            preamp_gain_db: AtomicU64::new(0),
            preamp_drive: AtomicU64::new(0),
            preamp_output_level_db: AtomicU64::new(0),
            preamp_revision: AtomicU64::new(0),
            eq_low_gain_db: AtomicU64::new(0),
            eq_hpf_freq_hz: AtomicU64::new(0),
            eq_low_freq_hz: AtomicU64::new(0),
            eq_mid_freq_hz: AtomicU64::new(0),
            eq_mid_gain_db: AtomicU64::new(0),
            eq_mid_q: AtomicU64::new(0),
            eq_high_gain_db: AtomicU64::new(0),
            eq_revision: AtomicU64::new(0),
            comp_threshold_db: AtomicU64::new(0),
            comp_ratio: AtomicU64::new(0),
            comp_attack_ms: AtomicU64::new(0),
            comp_release_ms: AtomicU64::new(0),
            comp_sidechain_hpf_hz: AtomicU64::new(0),
            comp_vca_drive: AtomicU64::new(0),
            output_color_mode: AtomicU64::new(0),
            output_drive_db: AtomicU64::new(0),
            output_hysteresis: AtomicU64::new(0),
            output_bass_weight: AtomicU64::new(0),
            output_floor_db: AtomicU64::new(0),
        };
        bank.store(parameters);
        bank
    }

    fn store(&self, parameters: ChannelStripParameters) {
        Self::store_value(&self.preamp_gain_db, parameters.preamp_gain_db);
        Self::store_value(&self.preamp_drive, parameters.preamp_drive);
        Self::store_value(
            &self.preamp_output_level_db,
            parameters.preamp_output_level_db,
        );
        Self::store_value(
            &self.preamp_revision,
            if parameters.preamp_revision == PreampRevision::Rev81 {
                1.0
            } else {
                0.0
            },
        );
        Self::store_value(&self.eq_low_gain_db, parameters.eq.low_gain_db);
        Self::store_value(&self.eq_hpf_freq_hz, parameters.eq.hpf_freq_hz);
        Self::store_value(&self.eq_low_freq_hz, parameters.eq.low_freq_hz);
        Self::store_value(&self.eq_mid_freq_hz, parameters.eq.mid_freq_hz);
        Self::store_value(&self.eq_mid_gain_db, parameters.eq.mid_gain_db);
        Self::store_value(&self.eq_mid_q, parameters.eq.mid_q);
        Self::store_value(&self.eq_high_gain_db, parameters.eq.high_gain_db);
        Self::store_value(
            &self.eq_revision,
            if parameters.eq.revision == greg_73_eq_engine::EqRevision::Rev81 {
                1.0
            } else {
                0.0
            },
        );
        Self::store_value(&self.comp_threshold_db, parameters.compressor.threshold_db);
        Self::store_value(&self.comp_ratio, parameters.compressor.ratio);
        Self::store_value(&self.comp_attack_ms, parameters.compressor.attack_ms);
        Self::store_value(&self.comp_release_ms, parameters.compressor.release_ms);
        Self::store_value(
            &self.comp_sidechain_hpf_hz,
            parameters.compressor.sidechain_hpf_hz,
        );
        Self::store_value(&self.comp_vca_drive, parameters.compressor.vca_drive);
        Self::store_value(
            &self.output_color_mode,
            match parameters.output_color.mode {
                core_dsp::core_dsp_modules::console_output_color::ColorMode::Linear => 0.0,
                core_dsp::core_dsp_modules::console_output_color::ColorMode::Transformer => 1.0,
                core_dsp::core_dsp_modules::console_output_color::ColorMode::Tube => 2.0,
                core_dsp::core_dsp_modules::console_output_color::ColorMode::Tape => 3.0,
                core_dsp::core_dsp_modules::console_output_color::ColorMode::ClassATransformer8078 => 4.0,
                core_dsp::core_dsp_modules::console_output_color::ColorMode::VcaConsole4000 => 5.0,
                core_dsp::core_dsp_modules::console_output_color::ColorMode::DiscreteOpAmp2520 => 6.0,
                core_dsp::core_dsp_modules::console_output_color::ColorMode::DiscreteTransistor32C => 7.0,
                core_dsp::core_dsp_modules::console_output_color::ColorMode::InductiveDeskARange => 8.0,
                core_dsp::core_dsp_modules::console_output_color::ColorMode::VintageTubeDeskTG => 9.0,
                core_dsp::core_dsp_modules::console_output_color::ColorMode::BroadcastLine962 => 10.0,
                core_dsp::core_dsp_modules::console_output_color::ColorMode::SuperAnalogue9000 => 11.0,
            },
        );
        Self::store_value(&self.output_drive_db, parameters.output_color.drive_db);
        Self::store_value(&self.output_hysteresis, parameters.output_color.hysteresis);
        Self::store_value(
            &self.output_bass_weight,
            parameters.output_color.bass_weight,
        );
        Self::store_value(
            &self.output_floor_db,
            parameters.output_color.output_floor_db,
        );
    }

    fn load(&self) -> ChannelStripParameters {
        let value = Self::load_value;
        ChannelStripParameters {
            preamp_revision: if value(&self.preamp_revision) == 1.0 {
                PreampRevision::Rev81
            } else {
                PreampRevision::Rev73
            },
            preamp_gain_db: value(&self.preamp_gain_db),
            preamp_drive: value(&self.preamp_drive),
            preamp_output_level_db: value(&self.preamp_output_level_db),
            eq: EqParameters {
                revision: if value(&self.eq_revision) == 1.0 {
                    greg_73_eq_engine::EqRevision::Rev81
                } else {
                    greg_73_eq_engine::EqRevision::Rev73
                },
                hpf_freq_hz: value(&self.eq_hpf_freq_hz),
                low_freq_hz: value(&self.eq_low_freq_hz),
                low_gain_db: value(&self.eq_low_gain_db),
                mid_freq_hz: value(&self.eq_mid_freq_hz),
                mid_gain_db: value(&self.eq_mid_gain_db),
                mid_q: value(&self.eq_mid_q),
                high_gain_db: value(&self.eq_high_gain_db),
            },
            compressor: CompressorParameters {
                threshold_db: value(&self.comp_threshold_db),
                ratio: value(&self.comp_ratio),
                attack_ms: value(&self.comp_attack_ms),
                release_ms: value(&self.comp_release_ms),
                sidechain_hpf_hz: value(&self.comp_sidechain_hpf_hz),
                vca_drive: value(&self.comp_vca_drive),
            },
            output_color: ConsoleOutputColorParams {
                mode: match value(&self.output_color_mode) as u8 {
                    1 => core_dsp::core_dsp_modules::console_output_color::ColorMode::Transformer,
                    2 => core_dsp::core_dsp_modules::console_output_color::ColorMode::Tube,
                    3 => core_dsp::core_dsp_modules::console_output_color::ColorMode::Tape,
                    4 => core_dsp::core_dsp_modules::console_output_color::ColorMode::ClassATransformer8078,
                    5 => core_dsp::core_dsp_modules::console_output_color::ColorMode::VcaConsole4000,
                    6 => core_dsp::core_dsp_modules::console_output_color::ColorMode::DiscreteOpAmp2520,
                    7 => core_dsp::core_dsp_modules::console_output_color::ColorMode::DiscreteTransistor32C,
                    8 => core_dsp::core_dsp_modules::console_output_color::ColorMode::InductiveDeskARange,
                    9 => core_dsp::core_dsp_modules::console_output_color::ColorMode::VintageTubeDeskTG,
                    10 => core_dsp::core_dsp_modules::console_output_color::ColorMode::BroadcastLine962,
                    11 => core_dsp::core_dsp_modules::console_output_color::ColorMode::SuperAnalogue9000,
                    _ => core_dsp::core_dsp_modules::console_output_color::ColorMode::Linear,
                },
                drive_db: value(&self.output_drive_db),
                hysteresis: value(&self.output_hysteresis),
                bass_weight: value(&self.output_bass_weight),
                output_floor_db: value(&self.output_floor_db),
                output_drive_db: 0.0,
                output_trim_db: 0.0,
            },
        }
    }

    fn store_value(slot: &AtomicU64, value: f64) {
        slot.store(value.to_bits(), Ordering::Relaxed);
    }

    fn load_value(slot: &AtomicU64) -> f64 {
        f64::from_bits(slot.load(Ordering::Relaxed))
    }
}

#[cfg(test)]
mod tests {
    use super::{ChannelStripChannel, ChannelStripParameters, ConsoleOutputColorParams};
    use greg_73_comp_engine::{CompressorEngine, CompressorParameters};
    use greg_73_eq_engine::{EqEngine, EqParameters, EqRevision};
    use greg_73_gain_engine::{PreampEngine, PreampRevision};

    #[test]
    fn channel_graph_matches_serial_standalone_engines_for_irregular_blocks() {
        let parameters = ChannelStripParameters {
            preamp_revision: PreampRevision::Rev81,
            preamp_gain_db: 6.0,
            preamp_drive: 3.0,
            preamp_output_level_db: -2.0,
            eq: EqParameters {
                revision: EqRevision::Rev81,
                hpf_freq_hz: 0.0,
                low_freq_hz: 60.0,
                low_gain_db: 5.0,
                mid_freq_hz: 1_600.0,
                mid_gain_db: -3.0,
                mid_q: 1.4,
                high_gain_db: 2.0,
            },
            compressor: CompressorParameters {
                threshold_db: -35.0,
                ratio: 8.0,
                attack_ms: 2.0,
                release_ms: 220.0,
                sidechain_hpf_hz: 80.0,
                vca_drive: 0.9,
            },
            output_color: ConsoleOutputColorParams::default(),
        };
        let mut channel = ChannelStripChannel::new(48_000.0, 4, ChannelStripParameters::default())
            .expect("valid serial strip graph");
        channel.set_parameters(parameters);
        let mut preamp = PreampEngine::new(48_000.0);
        preamp.set_revision(parameters.preamp_revision);
        let mut eq = EqEngine::new(48_000.0);
        eq.set_parameters(parameters.eq);
        let mut compressor = CompressorEngine::new(48_000.0);
        compressor.set_parameters(parameters.compressor);
        let input = [0.0, 0.125, -0.75, 0.25, 0.4, -0.2, 0.0, 0.3, -0.1];
        let mut output = [0.0; 9];

        channel.process(&input, &mut output);

        for (sample, actual) in input.into_iter().zip(output) {
            let expected = compressor.process(eq.process(preamp.process(
                sample,
                parameters.preamp_gain_db,
                parameters.preamp_drive,
                parameters.preamp_output_level_db,
            )));
            assert_eq!(actual, expected);
        }
        assert_eq!(channel.latency_samples(), 0);
    }

    #[test]
    fn channel_graph_resets_processing_state() {
        let mut channel = ChannelStripChannel::new(48_000.0, 8, ChannelStripParameters::default())
            .expect("valid serial strip graph");
        let input = [0.5; 8];
        let mut first = [0.0; 8];
        let mut after_reset = [0.0; 8];

        channel.process(&input, &mut first);
        channel.reset();
        channel.process(&input, &mut after_reset);

        assert_eq!(first, after_reset);
    }

    #[test]
    fn external_sidechain_changes_compression_without_replacing_audio() {
        let parameters = ChannelStripParameters::default();
        let mut internal =
            ChannelStripChannel::new(48_000.0, 16, parameters).expect("valid channel graph");
        let mut external =
            ChannelStripChannel::new(48_000.0, 16, parameters).expect("valid channel graph");
        let input: Vec<f64> = (0..128)
            .map(|index| if index % 2 == 0 { 0.08 } else { -0.08 })
            .collect();
        let sidechain: Vec<f64> = (0..128)
            .map(|index| if index % 2 == 0 { 0.8 } else { -0.8 })
            .collect();
        let mut internal_output = vec![0.0; input.len()];
        let mut external_output = vec![0.0; input.len()];

        internal.process(&input, &mut internal_output);
        external.process_with_sidechain(&input, Some(&sidechain), &mut external_output);

        assert_ne!(internal_output, external_output);
    }
}
