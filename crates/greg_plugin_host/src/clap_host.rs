//! CLAP plugin loading, lifecycle, processing and graph adaptation.

use super::{
    HostedParameterInfo, HostedPlugin, PluginFormat, PluginHostError, PluginInfo, PluginState,
};
use clap_sys_wrapper::host_runtime::{ClapInstance, ParameterControlHandle, ProcessError};
use core_dsp::core_dsp_modules::dsp_graph::DspGraphNode;
use std::path::Path;

/// A real CLAP plugin instance backed by the isolated FFI runtime.
pub struct ClapPlugin {
    instance: ClapInstance,
    info: PluginInfo,
    parameters: Vec<HostedParameterInfo>,
    control_handle: ParameterControlHandle,
    cached_latency: usize,
    graph_error: bool,
}

impl ClapPlugin {
    fn load(path: &Path) -> Result<Box<dyn HostedPlugin>, PluginHostError> {
        Self::load_by_id(path, None)
    }

    fn load_by_id(
        path: &Path,
        plugin_id: Option<&str>,
    ) -> Result<Box<dyn HostedPlugin>, PluginHostError> {
        let (instance, descriptor) =
            ClapInstance::load_by_id(path, plugin_id).map_err(PluginHostError::LibraryLoad)?;
        let (num_audio_inputs, num_audio_outputs) = instance
            .default_channel_counts()
            .map_err(PluginHostError::Initialization)?;
        let parameters = instance
            .parameters()
            .iter()
            .map(|parameter| HostedParameterInfo {
                id: parameter.id,
                flags: parameter.flags,
                name: parameter.name.clone(),
                module: parameter.module.clone(),
                min_value: parameter.min_value,
                max_value: parameter.max_value,
                default_value: parameter.default_value,
            })
            .collect();
        let control_handle = instance.parameter_control_handle();
        let info = PluginInfo {
            name: descriptor.name,
            vendor: descriptor.vendor,
            version: descriptor.version,
            unique_id: descriptor.id,
            format: PluginFormat::Clap,
            num_audio_inputs,
            num_audio_outputs,
        };
        Ok(Box::new(Self {
            instance,
            info,
            parameters,
            control_handle,
            cached_latency: 0,
            graph_error: false,
        }))
    }

    fn process_error(error: ProcessError) -> PluginHostError {
        match error {
            ProcessError::NotProcessing => PluginHostError::NotProcessing,
            ProcessError::InvalidBufferLayout => PluginHostError::InvalidAudioBuffers,
            ProcessError::BlockTooLarge => PluginHostError::BlockSizeExceeded,
            ProcessError::PluginFailed => PluginHostError::PluginProcessFailed,
        }
    }

    fn silence(outputs: &mut [&mut [f64]], num_samples: usize) {
        for output in outputs {
            let count = num_samples.min(output.len());
            output[..count].fill(0.0);
        }
    }
}

impl HostedPlugin for ClapPlugin {
    fn initialize(
        &mut self,
        sample_rate: f64,
        max_block_size: usize,
        num_inputs: usize,
        num_outputs: usize,
    ) -> Result<(), PluginHostError> {
        self.instance
            .activate(sample_rate, max_block_size, num_inputs, num_outputs)
            .map_err(PluginHostError::Initialization)?;
        self.info.num_audio_inputs = num_inputs;
        self.info.num_audio_outputs = num_outputs;
        self.graph_error = false;
        self.cached_latency = self
            .instance
            .refresh_latency()
            .map_err(PluginHostError::Initialization)?;
        Ok(())
    }

    fn reset(&mut self) {
        self.instance.reset();
    }

    fn process(
        &mut self,
        inputs: &[&[f64]],
        outputs: &mut [&mut [f64]],
        num_samples: usize,
    ) -> Result<(), PluginHostError> {
        self.instance
            .process(inputs, outputs, num_samples)
            .map_err(Self::process_error)
    }

    fn get_state(&self) -> Result<PluginState, PluginHostError> {
        self.instance
            .save_state()
            .map(PluginState)
            .map_err(PluginHostError::Clap)
    }

    fn set_state(&mut self, state: &PluginState) -> Result<(), PluginHostError> {
        self.instance
            .load_state(&state.0)
            .map_err(PluginHostError::Clap)
    }

    fn latency_samples(&self) -> usize {
        self.cached_latency
    }

    fn refresh_latency_samples(&mut self) -> Result<usize, PluginHostError> {
        self.cached_latency = self
            .instance
            .refresh_latency()
            .map_err(PluginHostError::Clap)?;
        Ok(self.cached_latency)
    }

    fn parameters(&self) -> &[HostedParameterInfo] {
        &self.parameters
    }

    fn control_handle(&self) -> Option<ParameterControlHandle> {
        Some(self.control_handle.clone())
    }

    fn set_parameter_value(&self, id: u32, value: f64) -> Result<(), PluginHostError> {
        self.instance
            .set_parameter(id, value)
            .map_err(|_| PluginHostError::ParameterUnavailable)
    }

    fn parameter_value(&self, id: u32) -> Result<Option<f64>, PluginHostError> {
        self.instance
            .parameter_value(id)
            .map_err(PluginHostError::Clap)
    }

    fn on_main_thread(&mut self) -> Result<bool, PluginHostError> {
        self.instance
            .on_main_thread()
            .map_err(PluginHostError::Clap)
    }

    fn take_restart_request(&self) -> bool {
        self.instance.take_restart_request()
    }

    fn take_process_request(&self) -> bool {
        self.instance.take_process_request()
    }

    fn take_parameter_rescan_request(&self) -> bool {
        self.instance.take_parameter_rescan_request()
    }

    fn take_audio_ports_rescan_request(&self) -> bool {
        self.instance.take_audio_ports_rescan_request()
    }

    fn take_audio_ports_config_rescan_request(&self) -> bool {
        self.instance.take_audio_ports_config_rescan_request()
    }

    fn take_state_dirty_request(&self) -> bool {
        self.instance.take_state_dirty_request()
    }

    fn take_process_error(&mut self) -> bool {
        std::mem::take(&mut self.graph_error)
    }

    fn info(&self) -> &PluginInfo {
        &self.info
    }

    fn as_dsp_graph_node(&mut self) -> &mut dyn DspGraphNode {
        self
    }

    fn into_dsp_graph_node(self: Box<Self>) -> Box<dyn DspGraphNode> {
        self
    }
}

impl DspGraphNode for ClapPlugin {
    fn initialize(&mut self, sample_rate: f64, max_block_size: usize) {
        self.initialize_with_channels(sample_rate, max_block_size, self.info.num_audio_inputs);
    }

    fn initialize_with_channels(
        &mut self,
        sample_rate: f64,
        max_block_size: usize,
        num_channels: usize,
    ) {
        if self
            .instance
            .activate(sample_rate, max_block_size, num_channels, num_channels)
            .is_err()
        {
            self.graph_error = true;
            return;
        }
        self.info.num_audio_inputs = num_channels;
        self.info.num_audio_outputs = num_channels;
        match self.instance.refresh_latency() {
            Ok(latency) => {
                self.graph_error = false;
                self.cached_latency = latency;
            }
            Err(_) => {
                self.graph_error = true;
                self.cached_latency = 0;
            }
        }
    }

    fn reset(&mut self) {
        self.instance.reset();
    }

    fn latency_samples(&self) -> usize {
        self.cached_latency
    }

    fn take_process_error(&mut self) -> bool {
        std::mem::take(&mut self.graph_error)
    }

    fn process_node(
        &mut self,
        inputs: &[&[f64]],
        outputs: &mut [&mut [f64]],
        _num_channels: usize,
        num_samples: usize,
    ) {
        if self.instance.process(inputs, outputs, num_samples).is_err() {
            self.graph_error = true;
            Self::silence(outputs, num_samples);
        }
    }

    fn node_name(&self) -> &'static str {
        "HostedClapPlugin"
    }
}

/// Loads a CLAP library and returns its first plugin instance.
pub fn load_clap_plugin(path: &Path) -> Result<Box<dyn HostedPlugin>, PluginHostError> {
    ClapPlugin::load(path)
}

/// Loads a specific descriptor from a CLAP library that exports multiple plugins.
pub fn load_clap_plugin_by_id(
    path: &Path,
    plugin_id: &str,
) -> Result<Box<dyn HostedPlugin>, PluginHostError> {
    ClapPlugin::load_by_id(path, Some(plugin_id))
}
