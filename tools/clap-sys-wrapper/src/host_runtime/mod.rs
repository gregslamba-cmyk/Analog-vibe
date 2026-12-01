mod activation;
mod callbacks;
mod controls;
mod events;
mod library;
mod loading;
mod ports;
mod processing;
mod streams;

pub use controls::{ParameterControlError, ParameterControlHandle};

use crate::ffi::{
    clap_audio_buffer, clap_host, clap_plugin, clap_plugin_latency, clap_plugin_params,
    clap_plugin_state,
};
use callbacks::HostContext;
use events::{EventBuffer, ParameterSlot};
use library::LibraryState;
use ports::PortBuffer;
use std::sync::Arc;

/// CLAP plugin metadata copied from its descriptor.
#[derive(Debug, Clone)]
pub struct PluginDescriptor {
    pub id: String,
    pub name: String,
    pub vendor: String,
    pub version: String,
}

/// Public metadata for a hosted CLAP parameter.
#[derive(Debug, Clone)]
pub struct ParameterDescriptor {
    pub id: u32,
    pub flags: u32,
    pub name: String,
    pub module: String,
    pub min_value: f64,
    pub max_value: f64,
    pub default_value: f64,
}

/// Errors returned by the real-time processing call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessError {
    NotProcessing,
    InvalidBufferLayout,
    BlockTooLarge,
    PluginFailed,
}

/// Loaded CLAP plugin instance with preallocated audio and event buffers.
pub struct ClapInstance {
    pub(super) _library: LibraryState,
    pub(super) plugin: *const clap_plugin,
    pub(super) host_context: Box<HostContext>,
    pub(super) _host: Box<clap_host>,
    pub(super) initialized: bool,
    pub(super) active: bool,
    pub(super) processing: bool,
    pub(super) max_block_size: usize,
    pub(super) main_input_channels: usize,
    pub(super) main_output_channels: usize,
    pub(super) main_input_port: usize,
    pub(super) main_output_port: usize,
    pub(super) input_ports: Vec<PortBuffer>,
    pub(super) output_ports: Vec<PortBuffer>,
    pub(super) input_audio_buffers: Vec<clap_audio_buffer>,
    pub(super) output_audio_buffers: Vec<clap_audio_buffer>,
    pub(super) parameters: Arc<[Arc<ParameterSlot>]>,
    pub(super) parameter_descriptors: Vec<ParameterDescriptor>,
    pub(super) parameter_extension: Option<clap_plugin_params>,
    pub(super) state_extension: Option<clap_plugin_state>,
    pub(super) latency_extension: Option<clap_plugin_latency>,
    pub(super) event_buffer: EventBuffer,
    pub(super) steady_time: i64,
    pub(super) latency_samples: u32,
}

unsafe impl Send for ClapInstance {}
