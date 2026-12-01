use super::{ClapInstance, ports::PortBuffer};
use crate::ffi::{
    CLAP_AUDIO_PORT_IS_MAIN, CLAP_AUDIO_PORT_SUPPORTS_64BITS, CLAP_EXT_AUDIO_PORTS,
    CLAP_EXT_AUDIO_PORTS_CONFIG, clap_audio_port_info, clap_audio_ports_config,
    clap_plugin_audio_ports, clap_plugin_audio_ports_config,
};

impl ClapInstance {
    /// Activates the plugin for the requested main audio channel layout.
    pub fn activate(
        &mut self,
        sample_rate: f64,
        max_block_size: usize,
        input_channels: usize,
        output_channels: usize,
    ) -> Result<(), String> {
        self.require_main_thread()?;
        if !sample_rate.is_finite()
            || sample_rate <= 0.0
            || max_block_size == 0
            || u32::try_from(max_block_size).is_err()
            || input_channels == 0
            || output_channels == 0
        {
            return Err("invalid sample rate, block size, or main-port layout".to_string());
        }
        self.stop_and_deactivate();
        self.select_audio_config(input_channels, output_channels)?;
        let (input_infos, main_input) = self.audio_ports(true)?;
        let (output_infos, main_output) = self.audio_ports(false)?;
        if input_infos[main_input].channel_count as usize != input_channels
            || output_infos[main_output].channel_count as usize != output_channels
        {
            return Err("plugin main audio ports do not match the requested layout".to_string());
        }
        let use_f64 = input_infos
            .iter()
            .chain(&output_infos)
            .all(|port| port.flags & CLAP_AUDIO_PORT_SUPPORTS_64BITS != 0);
        self.input_ports = input_infos
            .iter()
            .map(|port| PortBuffer::new(port.channel_count as usize, max_block_size, use_f64))
            .collect();
        self.output_ports = output_infos
            .iter()
            .map(|port| PortBuffer::new(port.channel_count as usize, max_block_size, use_f64))
            .collect();
        self.input_audio_buffers = self.input_ports.iter().map(|port| port.buffer).collect();
        self.output_audio_buffers = self.output_ports.iter().map(|port| port.buffer).collect();
        self.main_input_port = main_input;
        self.main_output_port = main_output;
        self.main_input_channels = input_channels;
        self.main_output_channels = output_channels;
        self.max_block_size = max_block_size;

        let plugin = unsafe { &*self.plugin };
        let activate = plugin
            .activate
            .ok_or_else(|| "CLAP plugin has no activate callback".to_string())?;
        if !unsafe { activate(self.plugin, sample_rate, 1, max_block_size as u32) } {
            return Err("CLAP plugin activation failed".to_string());
        }
        self.active = true;
        let Some(start) = plugin.start_processing else {
            self.stop_and_deactivate();
            return Err("CLAP plugin has no start_processing callback".to_string());
        };
        if !unsafe { start(self.plugin) } {
            self.stop_and_deactivate();
            return Err("CLAP plugin start_processing failed".to_string());
        }
        self.processing = true;
        self.latency_samples = self
            .latency_extension
            .and_then(|extension| extension.get)
            .map_or(0, |get| unsafe { get(self.plugin) });
        Ok(())
    }

    fn select_audio_config(
        &self,
        input_channels: usize,
        output_channels: usize,
    ) -> Result<(), String> {
        let Some(extension) =
            self.extension::<clap_plugin_audio_ports_config>(CLAP_EXT_AUDIO_PORTS_CONFIG)
        else {
            return Ok(());
        };
        let (Some(count), Some(get), Some(select)) =
            (extension.count, extension.get, extension.select)
        else {
            return Err("CLAP audio-port configuration extension is incomplete".to_string());
        };
        for index in 0..unsafe { count(self.plugin) } {
            let mut config = unsafe { std::mem::zeroed::<clap_audio_ports_config>() };
            if !unsafe { get(self.plugin, index, &mut config) } {
                continue;
            }
            if config.has_main_input
                && config.has_main_output
                && config.main_input_channel_count as usize == input_channels
                && config.main_output_channel_count as usize == output_channels
            {
                if !unsafe { select(self.plugin, config.id) } {
                    return Err("plugin rejected the matching audio-port configuration".to_string());
                }
                return Ok(());
            }
        }
        Ok(())
    }

    pub(super) fn audio_ports(
        &self,
        is_input: bool,
    ) -> Result<(Vec<clap_audio_port_info>, usize), String> {
        let extension = self
            .extension::<clap_plugin_audio_ports>(CLAP_EXT_AUDIO_PORTS)
            .ok_or_else(|| "plugin does not expose clap.audio-ports".to_string())?;
        let (Some(count), Some(get)) = (extension.count, extension.get) else {
            return Err("CLAP audio-ports extension is incomplete".to_string());
        };
        let count = unsafe { count(self.plugin, is_input) } as usize;
        if count == 0 {
            return Err("plugin has no audio ports in the requested direction".to_string());
        }
        let mut ports = Vec::with_capacity(count);
        let mut main = None;
        for index in 0..count {
            let mut info = unsafe { std::mem::zeroed::<clap_audio_port_info>() };
            if !unsafe { get(self.plugin, index as u32, is_input, &mut info) } {
                return Err("plugin failed to describe an audio port".to_string());
            }
            if info.channel_count == 0 {
                return Err("plugin declares an audio port with zero channels".to_string());
            }
            if info.flags & CLAP_AUDIO_PORT_IS_MAIN != 0 && main.replace(index).is_some() {
                return Err("plugin declares multiple main audio ports".to_string());
            }
            ports.push(info);
        }
        let main = main.unwrap_or(if count == 1 { 0 } else { usize::MAX });
        if main == usize::MAX {
            return Err("plugin does not identify a unique main audio port".to_string());
        }
        Ok((ports, main))
    }

    /// Reads the plugin's current main-port channel counts without activating it.
    pub fn default_channel_counts(&self) -> Result<(usize, usize), String> {
        let (inputs, main_input) = self.audio_ports(true)?;
        let (outputs, main_output) = self.audio_ports(false)?;
        Ok((
            inputs[main_input].channel_count as usize,
            outputs[main_output].channel_count as usize,
        ))
    }

    pub(super) fn stop_and_deactivate(&mut self) {
        if self.processing {
            if let Some(stop) = unsafe { (*self.plugin).stop_processing } {
                unsafe { stop(self.plugin) };
            }
            self.processing = false;
        }
        if self.active {
            if let Some(deactivate) = unsafe { (*self.plugin).deactivate } {
                unsafe { deactivate(self.plugin) };
            }
            self.active = false;
        }
    }
}
