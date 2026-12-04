use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use core_dsp::core_dsp_modules::console_output_color::ConsoleOutputColor;
use core_dsp::core_dsp_modules::dsp_graph::DspGraphNode;
use greg_73_comp_engine::CompressorEngine;
use greg_73_eq_engine::EqEngine;
use greg_73_gain_engine::PreampEngine;

use crate::ParameterBank;
use crate::sidechain::SidechainBuffer;

pub(super) struct PreampNode {
    engine: PreampEngine,
    parameters: Arc<ParameterBank>,
}

impl PreampNode {
    pub(super) fn new(sample_rate: f64, parameters: Arc<ParameterBank>) -> Self {
        Self {
            engine: PreampEngine::new(sample_rate),
            parameters,
        }
    }
}

impl DspGraphNode for PreampNode {
    fn process_node(
        &mut self,
        inputs: &[&[f64]],
        outputs: &mut [&mut [f64]],
        _num_channels: usize,
        num_samples: usize,
    ) {
        let (Some(input), Some(output)) = (inputs.first(), outputs.first_mut()) else {
            return;
        };
        let parameters = self.parameters.load();
        self.engine.set_revision(parameters.preamp_revision);
        process_samples(input, output, num_samples, |sample| {
            self.engine.process(
                sample,
                parameters.preamp_gain_db,
                parameters.preamp_drive,
                parameters.preamp_output_level_db,
            )
        });
    }

    fn reset(&mut self) {
        self.engine.reset();
    }

    fn node_name(&self) -> &'static str {
        "Greg73PreampNode"
    }
}

pub(super) struct EqNode {
    engine: EqEngine,
    parameters: Arc<ParameterBank>,
}

impl EqNode {
    pub(super) fn new(sample_rate: f64, parameters: Arc<ParameterBank>) -> Self {
        Self {
            engine: EqEngine::new(sample_rate),
            parameters,
        }
    }
}

impl DspGraphNode for EqNode {
    fn process_node(
        &mut self,
        inputs: &[&[f64]],
        outputs: &mut [&mut [f64]],
        _num_channels: usize,
        num_samples: usize,
    ) {
        let (Some(input), Some(output)) = (inputs.first(), outputs.first_mut()) else {
            return;
        };
        self.engine.set_parameters(self.parameters.load().eq);
        process_samples(input, output, num_samples, |sample| {
            self.engine.process(sample)
        });
    }

    fn reset(&mut self) {
        self.engine.reset();
    }

    fn node_name(&self) -> &'static str {
        "Greg73EqNode"
    }
}

pub(super) struct CompressorNode {
    engine: CompressorEngine,
    parameters: Arc<ParameterBank>,
    sidechain: Arc<SidechainBuffer>,
    gr: Arc<AtomicU64>,
}

impl CompressorNode {
    pub(super) fn new(
        sample_rate: f64,
        parameters: Arc<ParameterBank>,
        sidechain: Arc<SidechainBuffer>,
        gr: Arc<AtomicU64>,
    ) -> Self {
        Self {
            engine: CompressorEngine::new(sample_rate),
            parameters,
            sidechain,
            gr,
        }
    }
}

impl DspGraphNode for CompressorNode {
    fn process_node(
        &mut self,
        inputs: &[&[f64]],
        outputs: &mut [&mut [f64]],
        _num_channels: usize,
        num_samples: usize,
    ) {
        let (Some(input), Some(output)) = (inputs.first(), outputs.first_mut()) else {
            return;
        };
        self.engine
            .set_parameters(self.parameters.load().compressor);
        let mut last_gr = 0.0_f64;
        for (index, (input, output)) in input
            .iter()
            .take(num_samples)
            .zip(output.iter_mut())
            .enumerate()
        {
            *output = self
                .engine
                .process_with_sidechain(*input, self.sidechain.sample(index));
            last_gr = last_gr.max(self.engine.gain_reduction_db());
        }
        self.gr.store(last_gr.to_bits(), Ordering::Relaxed);
    }

    fn reset(&mut self) {
        self.engine.reset();
    }

    fn node_name(&self) -> &'static str {
        "Greg73CompressorNode"
    }
}

pub(super) struct OutputColorNode {
    engine: ConsoleOutputColor,
    sample_rate: f64,
    parameters: Arc<ParameterBank>,
}

impl OutputColorNode {
    pub(super) fn new(sample_rate: f64, parameters: Arc<ParameterBank>) -> Self {
        let mut engine = ConsoleOutputColor::default();
        let _ = engine.configure(sample_rate);
        Self {
            engine,
            sample_rate,
            parameters,
        }
    }
}

impl DspGraphNode for OutputColorNode {
    fn process_node(
        &mut self,
        inputs: &[&[f64]],
        outputs: &mut [&mut [f64]],
        _num_channels: usize,
        num_samples: usize,
    ) {
        let (Some(input), Some(output)) = (inputs.first(), outputs.first_mut()) else {
            return;
        };
        let count = num_samples.min(input.len()).min(output.len());
        output[..count].copy_from_slice(&input[..count]);
        self.engine.set_params(self.parameters.load().output_color);
        self.engine.process_mono(output, count);
    }

    fn reset(&mut self) {
        let _ = self.engine.configure(self.sample_rate);
    }

    fn node_name(&self) -> &'static str {
        "Greg73OutputColorNode"
    }
}

fn process_samples(
    input: &[f64],
    output: &mut [f64],
    num_samples: usize,
    mut process: impl FnMut(f64) -> f64,
) {
    for (input, output) in input.iter().take(num_samples).zip(output.iter_mut()) {
        *output = process(*input);
    }
}
