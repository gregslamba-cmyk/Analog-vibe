use core_dsp::core_dsp_modules::dsp_graph::{
    AudioGraphBuilder, CompiledAudioGraph, DspGraphNode, GraphCompileError, SummerMixerNode,
};
use std::sync::Arc;

use crate::{GregBayParams, RoutingTopology, SlotModule};

// [Direttore Autorizzato — non modificare senza revisione Cline]
pub(super) fn compile_graph(
    params: Arc<GregBayParams>,
    topology: RoutingTopology,
    sample_rate: f64,
    max_block_size: usize,
    channels: usize,
) -> Result<CompiledAudioGraph, GraphCompileError> {
    let mut builder = AudioGraphBuilder::new();
    let invert_alternating = topology == RoutingTopology::Invert;
    let slots: [usize; 4] = std::array::from_fn(|slot| {
        builder.add_node(
            "effect",
            Box::new(BayEffectNode::new(
                Arc::clone(&params),
                slot,
                invert_alternating && slot % 2 == 1,
            )),
        )
    });

    match topology {
        RoutingTopology::Serial | RoutingTopology::Invert => {
            connect_chain(&mut builder, &slots)?;
        }
        RoutingTopology::Parallel => {
            connect_parallel(&mut builder, &slots, 4)?;
        }
        RoutingTopology::DoubleParallel => {
            builder.connect(slots[0], slots[1])?;
            builder.connect(slots[2], slots[3])?;
            let mixer = add_mixer(&mut builder, 2);
            builder.connect(slots[1], mixer)?;
            builder.connect(slots[3], mixer)?;
        }
        RoutingTopology::MidSide => {
            let encoder = builder.add_node(
                "mid_side_encode",
                Box::new(MidSideNode),
            );
            let decoder = builder.add_node(
                "mid_side_decode",
                Box::new(MidSideNode),
            );
            builder.connect(encoder, slots[0])?;
            connect_chain(&mut builder, &slots)?;
            builder.connect(slots[3], decoder)?;
        }
    }

    builder.compile(sample_rate, max_block_size, channels)
}

fn connect_chain(
    builder: &mut AudioGraphBuilder,
    slots: &[usize; 4],
) -> Result<(), GraphCompileError> {
    for pair in slots.windows(2) {
        if let [from, to] = pair {
            builder.connect(*from, *to)?;
        }
    }
    Ok(())
}

fn connect_parallel(
    builder: &mut AudioGraphBuilder,
    slots: &[usize; 4],
    branches: usize,
) -> Result<(), GraphCompileError> {
    let mixer = add_mixer(builder, branches);
    for slot in slots {
        builder.connect(*slot, mixer)?;
    }
    Ok(())
}

fn add_mixer(builder: &mut AudioGraphBuilder, branches: usize) -> usize {
    let mut mixer = SummerMixerNode::new();
    let gain = 1.0 / branches.max(1) as f64;
    mixer.input_gains.fill(gain);
    builder.add_node("parallel_sum", Box::new(mixer))
}

struct BayEffectNode {
    params: Arc<GregBayParams>,
    slot: usize,
    invert: bool,
    sample_rate: f64,
    low_state: [f64; 8],
    previous_input: [f64; 8],
    high_state: [f64; 8],
}

impl BayEffectNode {
    fn new(params: Arc<GregBayParams>, slot: usize, invert: bool) -> Self {
        Self {
            params,
            slot,
            invert,
            sample_rate: 48_000.0,
            low_state: [0.0; 8],
            previous_input: [0.0; 8],
            high_state: [0.0; 8],
        }
    }

    fn module(&self) -> SlotModule {
        match self.slot {
            0 => self.params.slot_1_module.value(),
            1 => self.params.slot_2_module.value(),
            2 => self.params.slot_3_module.value(),
            _ => self.params.slot_4_module.value(),
        }
    }

    fn level_db(&self) -> f64 {
        let value = match self.slot {
            0 => self.params.slot_1.value(),
            1 => self.params.slot_2.value(),
            2 => self.params.slot_3.value(),
            _ => self.params.slot_4.value(),
        };
        f64::from(value.clamp(-24.0, 24.0))
    }

    fn cutoff_hz(&self) -> f64 {
        let value = match self.slot {
            0 => self.params.slot_1_cutoff.value(),
            1 => self.params.slot_2_cutoff.value(),
            2 => self.params.slot_3_cutoff.value(),
            _ => self.params.slot_4_cutoff.value(),
        };
        f64::from(value)
    }
}

impl DspGraphNode for BayEffectNode {
    fn initialize(&mut self, sample_rate: f64, _max_block_size: usize) {
        self.sample_rate = if sample_rate.is_finite() && sample_rate > 0.0 {
            sample_rate
        } else {
            48_000.0
        };
        self.reset();
    }

    fn reset(&mut self) {
        self.low_state.fill(0.0);
        self.previous_input.fill(0.0);
        self.high_state.fill(0.0);
    }

    fn process_node(
        &mut self,
        inputs: &[&[f64]],
        outputs: &mut [&mut [f64]],
        num_channels: usize,
        num_samples: usize,
    ) {
        let module = self.module();
        let level = self.level_db();
        let amplitude = 10.0_f64.powf(level / 20.0);
        let cutoff = self
            .cutoff_hz()
            .clamp(5.0, self.sample_rate * 0.45);
        let low_alpha = 1.0 - (-std::f64::consts::TAU * cutoff / self.sample_rate).exp();
        let high_alpha = 1.0 - low_alpha;
        let clip_reference = 1.0_f64.tanh();

        for channel in 0..num_channels.min(8) {
            let Some(input) = inputs.get(channel).copied() else {
                continue;
            };
            let Some(output) = outputs.get_mut(channel) else {
                continue;
            };
            let count = num_samples.min(input.len()).min(output.len());
            for index in 0..count {
                let sample = if input[index].is_finite() {
                    input[index]
                } else {
                    0.0
                };
                let filtered = match module {
                    SlotModule::None => sample,
                    SlotModule::Gain => sample * amplitude,
                    SlotModule::SoftClip => {
                        (sample * amplitude).tanh() / clip_reference
                    }
                    SlotModule::LowPass => {
                        self.low_state[channel] +=
                            low_alpha * (sample - self.low_state[channel]);
                        self.low_state[channel]
                    }
                    SlotModule::HighPass => {
                        let high = high_alpha
                            * (self.high_state[channel] + sample - self.previous_input[channel]);
                        self.high_state[channel] = high;
                        high
                    }
                };
                self.previous_input[channel] = sample;
                let processed = if self.invert { -filtered } else { filtered };
                output[index] = if processed.is_finite() { processed } else { 0.0 };
            }
        }
    }

    fn node_name(&self) -> &'static str {
        "GregBayEffectNode"
    }
}

struct MidSideNode;

impl DspGraphNode for MidSideNode {
    fn process_node(
        &mut self,
        inputs: &[&[f64]],
        outputs: &mut [&mut [f64]],
        num_channels: usize,
        num_samples: usize,
    ) {
        let Some(left) = inputs.first().copied() else {
            return;
        };
        let right = inputs.get(1).copied().unwrap_or(&[]);
        let Some((output_left, remaining_outputs)) = outputs.split_first_mut() else {
            return;
        };
        let count = num_samples
            .min(left.len())
            .min(right.len())
            .min(output_left.len());
        if num_channels < 2 {
            output_left[..count].copy_from_slice(&left[..count]);
        } else if let Some(output_right) = remaining_outputs.first_mut() {
            let scale = std::f64::consts::FRAC_1_SQRT_2;
            for index in 0..count {
                let l = left[index];
                let r = right[index];
                let first = (l + r) * scale;
                let second = (l - r) * scale;
                output_left[index] = if first.is_finite() { first } else { 0.0 };
                output_right[index] = if second.is_finite() { second } else { 0.0 };
            }
        }
        for channel in 2..num_channels {
            if let (Some(input), Some(output)) =
                (inputs.get(channel), remaining_outputs.get_mut(channel - 1))
            {
                let count = num_samples.min(input.len()).min(output.len());
                output[..count].copy_from_slice(&input[..count]);
            }
        }
    }

    fn node_name(&self) -> &'static str {
        "GregBayMidSideNode"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{GregBayParams, RoutingTopology};

    #[test]
    fn serial_and_parallel_graphs_keep_identity_defaults() {
        for topology in [RoutingTopology::Serial, RoutingTopology::Parallel] {
            let mut graph = compile_graph(
                Arc::new(GregBayParams::default()),
                topology,
                48_000.0,
                8,
                2,
            )
            .expect("default graph should compile");
            let left = [0.1, -0.2, 0.3];
            let right = [-0.4, 0.5, -0.6];
            let inputs: [&[f64]; 2] = [&left, &right];
            let mut out_left = [0.0; 3];
            let mut out_right = [0.0; 3];
            let mut outputs: [&mut [f64]; 2] = [&mut out_left, &mut out_right];

            graph.process(&inputs, &mut outputs, 3);

            assert_eq!(out_left, left);
            assert_eq!(out_right, right);
        }
    }
}
