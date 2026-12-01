use super::{ClapInstance, events};
use crate::ffi::{
    CLAP_PROCESS_CONTINUE, CLAP_PROCESS_CONTINUE_IF_NOT_QUIET, CLAP_PROCESS_SLEEP,
    CLAP_PROCESS_TAIL, clap_input_events, clap_output_events, clap_process,
};
use std::{ptr, sync::atomic::Ordering};

impl ClapInstance {
    /// Processes one block. The callback performs no host-side heap allocation.
    pub fn process(
        &mut self,
        inputs: &[&[f64]],
        outputs: &mut [&mut [f64]],
        frames: usize,
    ) -> Result<(), super::ProcessError> {
        if !self.processing {
            return Err(super::ProcessError::NotProcessing);
        }
        if frames > self.max_block_size {
            return Err(super::ProcessError::BlockTooLarge);
        }
        if inputs.len() != self.main_input_channels
            || outputs.len() != self.main_output_channels
            || inputs.iter().any(|buffer| buffer.len() < frames)
            || outputs.iter().any(|buffer| buffer.len() < frames)
        {
            return Err(super::ProcessError::InvalidBufferLayout);
        }
        if frames == 0 {
            return Ok(());
        }

        for port in &mut self.input_ports {
            port.clear(frames);
        }
        for port in &mut self.output_ports {
            port.clear(frames);
        }
        let main_input = &mut self.input_ports[self.main_input_port];
        for (channel, input) in inputs.iter().enumerate() {
            main_input.copy_input(channel, input, frames);
        }
        self.event_buffer.begin_block(&self.parameters);
        let mut input_events: clap_input_events = self.event_buffer.input_events();
        let output_events: clap_output_events = events::output_events();
        let process = clap_process {
            steady_time: self.steady_time,
            frames_count: frames as u32,
            transport: ptr::null(),
            audio_inputs: self.input_audio_buffers.as_ptr(),
            audio_outputs: self.output_audio_buffers.as_mut_ptr(),
            audio_inputs_count: self.input_audio_buffers.len() as u32,
            audio_outputs_count: self.output_audio_buffers.len() as u32,
            in_events: &mut input_events,
            out_events: &output_events,
        };
        let Some(process_fn) = (unsafe { (*self.plugin).process }) else {
            silence(outputs, frames);
            return Err(super::ProcessError::PluginFailed);
        };
        self.host_context
            .audio_thread
            .store(true, Ordering::Relaxed);
        let status = unsafe { process_fn(self.plugin, &process) };
        self.host_context
            .audio_thread
            .store(false, Ordering::Relaxed);
        self.steady_time = self.steady_time.saturating_add(frames as i64);
        if !matches!(
            status,
            CLAP_PROCESS_CONTINUE
                | CLAP_PROCESS_CONTINUE_IF_NOT_QUIET
                | CLAP_PROCESS_TAIL
                | CLAP_PROCESS_SLEEP
        ) {
            silence(outputs, frames);
            return Err(super::ProcessError::PluginFailed);
        }
        let main_output = &self.output_ports[self.main_output_port];
        for (channel, output) in outputs.iter_mut().enumerate() {
            main_output.copy_output(channel, output, frames);
            for sample in &mut output[..frames] {
                if !sample.is_finite() {
                    *sample = 0.0;
                }
            }
        }
        Ok(())
    }

    /// Resets the plugin's DSP state.
    pub fn reset(&mut self) {
        if self.active
            && let Some(reset) = unsafe { (*self.plugin).reset }
        {
            unsafe { reset(self.plugin) };
        }
        self.steady_time = 0;
    }
}

impl Drop for ClapInstance {
    fn drop(&mut self) {
        self.stop_and_deactivate();
        if self.initialized {
            if let Some(destroy) = unsafe { (*self.plugin).destroy } {
                unsafe { destroy(self.plugin) };
            }
            self.initialized = false;
        }
    }
}

fn silence(outputs: &mut [&mut [f64]], frames: usize) {
    for output in outputs {
        let count = frames.min(output.len());
        output[..count].fill(0.0);
    }
}
