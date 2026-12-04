use std::{fmt, sync::Arc};
use std::sync::atomic::{AtomicU64, Ordering};

use core_dsp::core_dsp_modules::dsp_graph::{
    AudioGraphBuilder, CompiledAudioGraph, DspGraphNode, GraphCompileError,
};

use crate::sidechain::SidechainBuffer;
use crate::{ChannelStripChannel, ChannelStripParameters, ParameterBank};

const MAX_STRIP_CHANNELS: usize = 8;

/// Errors that can occur while preparing a multichannel strip graph.
#[derive(Debug)]
pub enum ChannelStripEngineError {
    /// The requested host channel count is outside 1..=8.
    InvalidChannelCount(usize),
    /// The core graph rejected the prepared strip graph.
    GraphCompile(GraphCompileError),
}

impl fmt::Display for ChannelStripEngineError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidChannelCount(count) => {
                write!(formatter, "unsupported channel count: {count}")
            }
            Self::GraphCompile(error) => write!(formatter, "strip graph compile failed: {error:?}"),
        }
    }
}

impl std::error::Error for ChannelStripEngineError {}

impl From<GraphCompileError> for ChannelStripEngineError {
    fn from(error: GraphCompileError) -> Self {
        Self::GraphCompile(error)
    }
}

/// Multichannel host graph containing one independent strip graph per channel.
pub struct ChannelStripMultiChannel {
    graph: CompiledAudioGraph,
    parameters: Arc<ParameterBank>,
    sidechain_banks: Vec<Arc<SidechainBuffer>>,
    channel_count: usize,
    gr: Arc<AtomicU64>,
}

impl ChannelStripMultiChannel {
    /// Prepares a host graph for 1..=8 channels outside the audio callback.
    pub fn new(
        sample_rate: f64,
        max_block_size: usize,
        channel_count: usize,
        parameters: ChannelStripParameters,
    ) -> Result<Self, ChannelStripEngineError> {
        if !(1..=MAX_STRIP_CHANNELS).contains(&channel_count) {
            return Err(ChannelStripEngineError::InvalidChannelCount(channel_count));
        }

        let parameters = Arc::new(ParameterBank::new(parameters));
        let mut channel_graphs = Vec::with_capacity(MAX_STRIP_CHANNELS);
        let mut sidechain_banks = Vec::with_capacity(MAX_STRIP_CHANNELS);
        for _ in 0..MAX_STRIP_CHANNELS {
            let sidechain = SidechainBuffer::new(max_block_size);
            channel_graphs.push(ChannelStripChannel::with_shared_parameters(
                sample_rate,
                max_block_size,
                Arc::clone(&parameters),
                Arc::clone(&sidechain),
            )?);
            sidechain_banks.push(sidechain);
        }

        let mut builder = AudioGraphBuilder::new();
        let gr = Arc::new(AtomicU64::new(0));
        builder.add_node(
            "73_channel_bank",
            Box::new(ChannelBankNode {
                channels: channel_graphs,
                gr: Arc::clone(&gr),
            }),
        );
        let graph = builder.compile(sample_rate, max_block_size, channel_count)?;

        Ok(Self {
            graph,
            parameters,
            sidechain_banks,
            channel_count,
            gr,
        })
    }

    /// Updates all channel strips at the next block boundary.
    pub fn set_parameters(&self, parameters: ChannelStripParameters) {
        self.parameters.store(parameters);
    }

    /// Processes channel-major buffers, chunking blocks larger than the prepared maximum.
    pub fn process(&mut self, inputs: &[&[f64]], outputs: &mut [&mut [f64]], num_samples: usize) {
        self.process_with_sidechain(inputs, outputs, &[], num_samples);
    }

    /// Processes audio with mono or channel-matched external detector buffers.
    pub fn process_with_sidechain(
        &mut self,
        inputs: &[&[f64]],
        outputs: &mut [&mut [f64]],
        sidechain_inputs: &[&[f64]],
        num_samples: usize,
    ) {
        for output in outputs.iter_mut() {
            output
                .iter_mut()
                .take(num_samples)
                .for_each(|sample| *sample = 0.0);
        }

        let block_limit = self.graph.max_block_size().max(1);
        let mut offset = 0;
        while offset < num_samples {
            let count = (num_samples - offset).min(block_limit);
            for (channel, bank) in self.sidechain_banks.iter().enumerate() {
                let source = match sidechain_inputs.len() {
                    1 => sidechain_inputs.first(),
                    2 => sidechain_inputs.get(channel % 2),
                    _ => sidechain_inputs.get(channel),
                };
                let sidechain = source.and_then(|samples| samples.get(offset..offset + count));
                bank.write_block(sidechain, count);
            }
            let empty_input: &[f64] = &[];
            let mut input_channels = [empty_input; MAX_STRIP_CHANNELS];
            for (channel, source) in input_channels
                .iter_mut()
                .zip(inputs.iter())
                .take(self.channel_count)
            {
                let start = offset.min(source.len());
                let end = (offset + count).min(source.len());
                *channel = source.get(start..end).unwrap_or(&[]);
            }

            let mut output_channels: [&mut [f64]; MAX_STRIP_CHANNELS] =
                std::array::from_fn(|_| &mut [] as &mut [f64]);
            for (channel, destination) in outputs.iter_mut().enumerate().take(self.channel_count) {
                let start = offset.min(destination.len());
                let end = (offset + count).min(destination.len());
                output_channels[channel] = destination.get_mut(start..end).unwrap_or(&mut []);
            }

            self.graph.process(
                &input_channels[..self.channel_count],
                &mut output_channels[..self.channel_count],
                count,
            );
            offset += count;
        }
    }

    /// Returns the latest computed gain reduction in dB (max across all channels).
    pub fn gain_reduction_db(&self) -> f64 {
        f64::from_bits(self.gr.load(Ordering::Relaxed))
    }

    /// Returns the active host channel count.
    pub fn channel_count(&self) -> usize {
        self.channel_count
    }

    /// Returns the compiled host graph latency in samples.
    pub fn latency_samples(&self) -> usize {
        self.graph.latency_samples()
    }

    /// Resets the outer graph and all independent channel graphs.
    pub fn reset(&mut self) {
        self.graph.reset();
    }
}

struct ChannelBankNode {
    channels: Vec<ChannelStripChannel>,
    gr: Arc<AtomicU64>,
}

impl DspGraphNode for ChannelBankNode {
    fn process_node(
        &mut self,
        inputs: &[&[f64]],
        outputs: &mut [&mut [f64]],
        num_channels: usize,
        num_samples: usize,
    ) {
        let mut max_gr = 0.0_f64;
        for (index, channel) in self.channels.iter_mut().enumerate().take(num_channels) {
            let (Some(input), Some(output)) = (inputs.get(index), outputs.get_mut(index)) else {
                continue;
            };
            let count = num_samples.min(input.len()).min(output.len());
            channel.process_prepared(&input[..count], &mut output[..count]);
            max_gr = max_gr.max(channel.gain_reduction_db());
        }
        self.gr.store(max_gr.to_bits(), Ordering::Relaxed);
    }

    fn reset(&mut self) {
        for channel in &mut self.channels {
            channel.reset();
        }
    }

    fn node_name(&self) -> &'static str {
        "Greg73ChannelBankNode"
    }
}

#[cfg(test)]
mod tests {
    use super::{ChannelStripEngineError, ChannelStripMultiChannel};
    use crate::{ChannelStripChannel, ChannelStripParameters};

    #[test]
    fn multichannel_graph_matches_independent_channel_graphs_for_1_to_8_channels() {
        let parameters = ChannelStripParameters::default();
        for channel_count in 1..=8 {
            let mut strip = ChannelStripMultiChannel::new(48_000.0, 7, channel_count, parameters)
                .expect("valid channel count and graph");
            let input_storage: Vec<Vec<f64>> = (0..channel_count)
                .map(|channel| {
                    (0..32)
                        .map(|sample| (channel as f64 + 1.0) * sample as f64 * 0.001)
                        .collect()
                })
                .collect();
            let mut output_storage = vec![vec![0.0; 32]; channel_count];
            let inputs: Vec<&[f64]> = input_storage.iter().map(Vec::as_slice).collect();
            let mut outputs: Vec<&mut [f64]> =
                output_storage.iter_mut().map(Vec::as_mut_slice).collect();

            strip.process(&inputs, &mut outputs, 32);

            for channel in 0..channel_count {
                assert!(
                    output_storage[channel]
                        .iter()
                        .any(|sample| sample.abs() > f64::EPSILON),
                    "channel {channel} produced silence for non-silent input"
                );
                let mut reference =
                    ChannelStripChannel::new(48_000.0, 7, parameters).expect("valid channel graph");
                let mut expected = [0.0; 32];
                reference.process(&input_storage[channel], &mut expected);
                assert_eq!(output_storage[channel], expected);
            }
        }
    }

    #[test]
    fn multichannel_graph_rejects_counts_outside_supported_range() {
        assert!(matches!(
            ChannelStripMultiChannel::new(48_000.0, 64, 0, ChannelStripParameters::default()),
            Err(ChannelStripEngineError::InvalidChannelCount(0))
        ));
        assert!(matches!(
            ChannelStripMultiChannel::new(48_000.0, 64, 9, ChannelStripParameters::default()),
            Err(ChannelStripEngineError::InvalidChannelCount(9))
        ));
    }

    #[test]
    fn default_controls_preserve_tone_through_single_and_multichannel_graphs() {
        let mut strip = ChannelStripMultiChannel::new(
            48_000.0,
            256,
            2,
            ChannelStripParameters::default(),
        )
        .expect("valid default parameter configuration");
        let input: Vec<f64> = (0..256)
            .map(|sample| (std::f64::consts::TAU * 440.0 * sample as f64 / 48_000.0).sin() * 0.5)
            .collect();
        let inputs = [input.as_slice(), input.as_slice()];
        let mut left = vec![0.0; input.len()];
        let mut right = vec![0.0; input.len()];
        let mut outputs = [left.as_mut_slice(), right.as_mut_slice()];

        strip.process(&inputs, &mut outputs, input.len());

        let mut single = ChannelStripChannel::new(
            48_000.0,
            256,
            ChannelStripParameters::default(),
        )
        .expect("valid single-channel graph");
        let mut single_output = vec![0.0; input.len()];
        single.process(&input, &mut single_output);
        assert!(
            single_output.iter().any(|sample| sample.abs() > 0.001),
            "single-channel graph produced silence for a tone"
        );
        assert!(left.iter().any(|sample| sample.abs() > 0.001));
        assert!(right.iter().any(|sample| sample.abs() > 0.001));
    }
}
