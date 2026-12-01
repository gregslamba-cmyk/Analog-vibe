//! greg_plugin_host — Multi-format plugin hosting crate.
//!
//! Provides a uniform [`HostedPlugin`] trait backed by format-specific loaders.
//! All implementations adapt to `core_dsp::core_dsp_modules::DspGraphNode` for
//! zero-allocation graph execution with automatic PDC.

#![forbid(unsafe_code)]

pub mod clap_host;

use core_dsp::core_dsp_modules::dsp_graph::DspGraphNode;
use std::path::Path;

pub use clap_sys_wrapper::host_runtime::ParameterControlHandle;

/// Supported plugin formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PluginFormat {
    Clap,
    Lv2,
    Ladspa,
    Vst3,
    AuV2,
}

/// Generic plugin metadata.
#[derive(Debug, Clone)]
pub struct PluginInfo {
    pub name: String,
    pub vendor: String,
    pub version: String,
    pub unique_id: String,
    pub format: PluginFormat,
    pub num_audio_inputs: usize,
    pub num_audio_outputs: usize,
}

/// State container for save/load (opaque binary blob).
#[derive(Debug, Clone, Default)]
pub struct PluginState(pub Vec<u8>);

/// Public metadata for a hosted plugin parameter.
#[derive(Debug, Clone)]
pub struct HostedParameterInfo {
    pub id: u32,
    pub flags: u32,
    pub name: String,
    pub module: String,
    pub min_value: f64,
    pub max_value: f64,
    pub default_value: f64,
}

/// Uniform interface for all hosted plugins.
pub trait HostedPlugin: Send {
    fn initialize(
        &mut self,
        sample_rate: f64,
        max_block_size: usize,
        num_inputs: usize,
        num_outputs: usize,
    ) -> Result<(), PluginHostError>;

    fn reset(&mut self);

    fn process(
        &mut self,
        inputs: &[&[f64]],
        outputs: &mut [&mut [f64]],
        num_samples: usize,
    ) -> Result<(), PluginHostError>;

    fn get_state(&self) -> Result<PluginState, PluginHostError>;

    fn set_state(&mut self, state: &PluginState) -> Result<(), PluginHostError>;

    fn latency_samples(&self) -> usize;

    /// Refreshes dynamic metadata outside the audio callback.
    fn refresh_latency_samples(&mut self) -> Result<usize, PluginHostError> {
        Ok(self.latency_samples())
    }

    /// Returns parameter metadata copied from the plugin descriptor.
    fn parameters(&self) -> &[HostedParameterInfo] {
        &[]
    }

    /// Queues a parameter value for the next processing block.
    fn set_parameter_value(&self, _id: u32, _value: f64) -> Result<(), PluginHostError> {
        Err(PluginHostError::ParameterUnavailable)
    }

    /// Reads a parameter value on the host control thread when supported.
    fn parameter_value(&self, _id: u32) -> Result<Option<f64>, PluginHostError> {
        Err(PluginHostError::ParameterUnavailable)
    }

    /// Returns a lock-free parameter handle that can outlive graph insertion.
    fn control_handle(&self) -> Option<ParameterControlHandle> {
        None
    }

    /// Services a CLAP main-thread callback request.
    fn on_main_thread(&mut self) -> Result<bool, PluginHostError> {
        Ok(false)
    }

    /// Returns and clears whether the plugin requested a host restart.
    fn take_restart_request(&self) -> bool {
        false
    }

    /// Returns and clears whether the plugin requested another process block.
    fn take_process_request(&self) -> bool {
        false
    }

    /// Returns and clears parameter rescan requests.
    fn take_parameter_rescan_request(&self) -> bool {
        false
    }

    /// Returns and clears audio-port topology rescan requests.
    fn take_audio_ports_rescan_request(&self) -> bool {
        false
    }

    /// Returns and clears audio-port-configuration rescan requests.
    fn take_audio_ports_config_rescan_request(&self) -> bool {
        false
    }

    /// Returns and clears notifications that plugin state was modified.
    fn take_state_dirty_request(&self) -> bool {
        false
    }

    /// Reports and clears an error encountered by the graph adapter.
    fn take_process_error(&mut self) -> bool {
        false
    }

    fn info(&self) -> &PluginInfo;

    fn as_dsp_graph_node(&mut self) -> &mut dyn DspGraphNode;

    /// Transfers ownership of the hosted instance into a compiled graph.
    fn into_dsp_graph_node(self: Box<Self>) -> Box<dyn DspGraphNode>;
}

/// Errors from the host.
#[derive(Debug, thiserror::Error)]
pub enum PluginHostError {
    #[error("Library load failed: {0}")]
    LibraryLoad(String),
    #[error("Entry point not found: {0}")]
    EntryPoint(String),
    #[error("Initialization failed: {0}")]
    Initialization(String),
    #[error("Invalid state data")]
    InvalidState,
    #[error("Plugin state is unavailable")]
    StateUnavailable,
    #[error("Hosted plugin is not active for processing")]
    NotProcessing,
    #[error("Hosted plugin audio buffer layout is invalid")]
    InvalidAudioBuffers,
    #[error("Audio block exceeds the configured maximum")]
    BlockSizeExceeded,
    #[error("CLAP plugin returned a processing failure")]
    PluginProcessFailed,
    #[error("Plugin parameter is unavailable or invalid")]
    ParameterUnavailable,
    #[error("Format not supported: {0}")]
    UnsupportedFormat(String),
    #[error("CLAP error: {0}")]
    Clap(String),
    #[error("LV2 error: {0}")]
    Lv2(String),
    #[error("VST3 error: {0}")]
    Vst3(String),
    #[error("AU error: {0}")]
    Au(String),
}

/// Scans a directory and returns supported CLAP shared-library paths.
pub fn scan_plugins(dir: &Path) -> Result<Vec<std::path::PathBuf>, PluginHostError> {
    let mut results = Vec::new();
    let entries = std::fs::read_dir(dir).map_err(|error| {
        PluginHostError::LibraryLoad(format!("cannot scan plugin path: {error}"))
    })?;
    for entry in entries {
        let path = entry
            .map_err(|error| {
                PluginHostError::LibraryLoad(format!("cannot read plugin entry: {error}"))
            })?
            .path();
        if path.is_file() {
            let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
            match ext {
                "clap" | "so" | "dylib" => results.push(path),
                _ => {}
            }
        }
    }
    Ok(results)
}

/// Factory function: load a plugin from a path, detecting format by extension.
pub fn load_plugin(path: &Path) -> Result<Box<dyn HostedPlugin>, PluginHostError> {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    match ext {
        "clap" | "so" | "dylib" => clap_host::load_clap_plugin(path),
        _ => Err(PluginHostError::UnsupportedFormat(format!(
            "Format not yet implemented: {ext}"
        ))),
    }
}

/// Loads a specific CLAP plugin descriptor by its unique identifier.
pub fn load_clap_plugin_by_id(
    path: &Path,
    plugin_id: &str,
) -> Result<Box<dyn HostedPlugin>, PluginHostError> {
    clap_host::load_clap_plugin_by_id(path, plugin_id)
}
