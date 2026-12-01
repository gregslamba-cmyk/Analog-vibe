use super::{ClapInstance, ParameterDescriptor, events::ParameterSlot, streams};
use crate::ffi::{CLAP_PARAM_IS_READONLY, clap_plugin_state};
use std::sync::{Arc, atomic::Ordering};

/// Lock-free parameter control that remains usable after a plugin enters a graph.
#[derive(Clone)]
pub struct ParameterControlHandle {
    parameters: Arc<[Arc<ParameterSlot>]>,
}

/// Validation failures from a parameter control handle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParameterControlError {
    UnknownParameter,
    ReadOnly,
    InvalidValue,
}

impl ParameterControlHandle {
    /// Queues a finite parameter value for the next processing block.
    pub fn set_parameter(&self, id: u32, value: f64) -> Result<(), ParameterControlError> {
        let parameter = self
            .parameters
            .iter()
            .find(|parameter| parameter.id == id)
            .ok_or(ParameterControlError::UnknownParameter)?;
        if parameter.flags & CLAP_PARAM_IS_READONLY != 0 {
            return Err(ParameterControlError::ReadOnly);
        }
        if !value.is_finite() || value < parameter.min_value || value > parameter.max_value {
            return Err(ParameterControlError::InvalidValue);
        }
        parameter.set(value);
        Ok(())
    }

    /// Returns the last queued value or the plugin's initial default.
    pub fn parameter_value(&self, id: u32) -> Option<f64> {
        self.parameters
            .iter()
            .find(|parameter| parameter.id == id)
            .map(|parameter| f64::from_bits(parameter.value_bits.load(Ordering::Acquire)))
    }
}

impl ClapInstance {
    /// Requests a parameter value change to be delivered at the next audio block.
    pub fn set_parameter(&self, id: u32, value: f64) -> Result<(), String> {
        self.parameter_control_handle()
            .set_parameter(id, value)
            .map_err(|error| format!("CLAP parameter update rejected: {error:?}"))
    }

    /// Reads the current plugin parameter value on the loading thread.
    pub fn parameter_value(&self, id: u32) -> Result<Option<f64>, String> {
        self.require_main_thread()?;
        let Some(extension) = self.parameter_extension else {
            return Ok(None);
        };
        let Some(get_value) = extension.get_value else {
            return Ok(None);
        };
        let mut value = 0.0;
        if unsafe { get_value(self.plugin, id, &mut value) } && value.is_finite() {
            Ok(Some(value))
        } else {
            Ok(None)
        }
    }

    /// Returns copied parameter descriptors.
    pub fn parameters(&self) -> &[ParameterDescriptor] {
        &self.parameter_descriptors
    }

    /// Creates a lock-free handle for use after moving this instance into a graph.
    pub fn parameter_control_handle(&self) -> ParameterControlHandle {
        ParameterControlHandle {
            parameters: Arc::clone(&self.parameters),
        }
    }

    /// Serializes plugin state on the loading thread.
    pub fn save_state(&self) -> Result<Vec<u8>, String> {
        self.require_main_thread()?;
        let extension = self
            .state_extension
            .ok_or_else(|| "plugin does not expose clap.state".to_string())?;
        unsafe { streams::save_to_bytes(self.plugin, &extension) }
    }

    /// Restores plugin state while the instance is deactivated.
    pub fn load_state(&mut self, data: &[u8]) -> Result<(), String> {
        self.require_main_thread()?;
        if self.active {
            return Err("CLAP state must be restored before activation".to_string());
        }
        let extension: clap_plugin_state = self
            .state_extension
            .ok_or_else(|| "plugin does not expose clap.state".to_string())?;
        unsafe { streams::load_from_bytes(self.plugin, &extension, data) }
    }

    /// Refreshes the cached latency outside the process callback.
    pub fn refresh_latency(&mut self) -> Result<usize, String> {
        self.require_main_thread()?;
        if self
            .host_context
            .latency_changed
            .swap(false, Ordering::AcqRel)
        {
            self.latency_samples = self
                .latency_extension
                .and_then(|extension| extension.get)
                .map_or(0, |get| unsafe { get(self.plugin) });
        }
        Ok(self.latency_samples as usize)
    }

    /// Returns the active main-port channel counts.
    pub fn channel_counts(&self) -> (usize, usize) {
        (self.main_input_channels, self.main_output_channels)
    }

    /// Handles CLAP callbacks requested for the main thread.
    pub fn on_main_thread(&mut self) -> Result<bool, String> {
        self.require_main_thread()?;
        if !self
            .host_context
            .callback_requested
            .swap(false, Ordering::AcqRel)
        {
            return Ok(false);
        }
        if let Some(callback) = unsafe { (*self.plugin).on_main_thread } {
            unsafe { callback(self.plugin) };
        }
        Ok(true)
    }

    /// Returns and clears the pending host restart request.
    pub fn take_restart_request(&self) -> bool {
        self.host_context
            .restart_requested
            .swap(false, Ordering::AcqRel)
    }

    /// Returns and clears the pending host processing request.
    pub fn take_process_request(&self) -> bool {
        self.host_context
            .process_requested
            .swap(false, Ordering::AcqRel)
    }

    /// Returns and clears the pending parameter-rescan request.
    pub fn take_parameter_rescan_request(&self) -> bool {
        self.host_context
            .params_changed
            .swap(false, Ordering::AcqRel)
    }

    /// Returns and clears the pending audio-port rescan request.
    pub fn take_audio_ports_rescan_request(&self) -> bool {
        self.host_context
            .audio_ports_changed
            .swap(false, Ordering::AcqRel)
    }

    /// Returns and clears the pending audio-port-configuration rescan request.
    pub fn take_audio_ports_config_rescan_request(&self) -> bool {
        self.host_context
            .audio_ports_config_changed
            .swap(false, Ordering::AcqRel)
    }

    /// Returns and clears the pending project-state dirty notification.
    pub fn take_state_dirty_request(&self) -> bool {
        self.host_context
            .state_changed
            .swap(false, Ordering::AcqRel)
    }

    pub(super) fn require_main_thread(&self) -> Result<(), String> {
        if std::thread::current().id() == self.host_context.main_thread {
            Ok(())
        } else {
            Err("CLAP lifecycle operation must run on the loading thread".to_string())
        }
    }
}
