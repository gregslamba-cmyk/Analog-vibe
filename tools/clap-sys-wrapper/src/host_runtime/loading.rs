use super::{
    ClapInstance, ParameterDescriptor,
    callbacks::{HostContext, make_host},
    events::EventBuffer,
    library::{DynamicLibrary, EntryGuard, LibraryState},
};
use crate::ffi::{
    CLAP_EXT_LATENCY, CLAP_EXT_PARAMS, CLAP_EXT_STATE, CLAP_PLUGIN_FACTORY_ID, clap_host,
    clap_param_info, clap_plugin_entry, clap_plugin_factory, clap_version_is_compatible,
};
use std::{
    ffi::{CStr, CString},
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64},
    },
};

impl ClapInstance {
    /// Loads the first plugin descriptor in a CLAP library and initializes it.
    pub fn load(path: &Path) -> Result<(Self, super::PluginDescriptor), String> {
        Self::load_by_id(path, None)
    }

    /// Loads a descriptor selected by its CLAP plugin identifier.
    pub fn load_by_id(
        path: &Path,
        requested_id: Option<&str>,
    ) -> Result<(Self, super::PluginDescriptor), String> {
        let library = DynamicLibrary::open(path)
            .map_err(|error| format!("cannot load CLAP library: {error}"))?;
        let entry_pointer = library
            .symbol::<clap_plugin_entry>(c"clap_entry")
            .map_err(|error| format!("CLAP entry symbol is unavailable: {error}"))?;
        let entry = unsafe { *entry_pointer };
        if !clap_version_is_compatible(entry.clap_version) {
            return Err("CLAP library uses an incompatible ABI version".to_string());
        }
        let path_c = CString::new(path.as_os_str().to_string_lossy().as_bytes())
            .map_err(|_| "plugin path contains a null byte".to_string())?;
        let init = entry
            .init
            .ok_or_else(|| "CLAP entry has no init callback".to_string())?;
        if !unsafe { init(path_c.as_ptr()) } {
            return Err("CLAP entry initialization failed".to_string());
        }
        let entry_guard = EntryGuard::initialized(entry);
        let factory = entry
            .get_factory
            .ok_or_else(|| "CLAP entry has no factory callback".to_string())?;
        let factory_ptr =
            unsafe { factory(CLAP_PLUGIN_FACTORY_ID.as_ptr()) }.cast::<clap_plugin_factory>();
        if factory_ptr.is_null() {
            return Err("CLAP plugin factory is missing".to_string());
        }
        let factory_ref = unsafe { &*factory_ptr };
        let count = factory_ref
            .get_plugin_count
            .ok_or_else(|| "CLAP factory has no descriptor-count callback".to_string())?;
        let descriptor_count = unsafe { count(factory_ptr) };
        if descriptor_count == 0 {
            return Err("CLAP library contains no plugin descriptors".to_string());
        }
        let get_descriptor = factory_ref
            .get_plugin_descriptor
            .ok_or_else(|| "CLAP factory has no descriptor callback".to_string())?;
        let mut selected = None;
        for index in 0..descriptor_count {
            let descriptor_ptr = unsafe { get_descriptor(factory_ptr, index) };
            if descriptor_ptr.is_null() {
                continue;
            }
            let descriptor = unsafe { &*descriptor_ptr };
            if requested_id.is_none_or(|id| {
                !descriptor.id.is_null()
                    && unsafe { CStr::from_ptr(descriptor.id) }.to_bytes() == id.as_bytes()
            }) {
                selected = Some(descriptor_ptr);
                break;
            }
        }
        let descriptor_ptr = selected.ok_or_else(|| {
            requested_id.map_or_else(
                || "CLAP factory returned no valid descriptor".to_string(),
                |id| format!("CLAP plugin id not found: {id}"),
            )
        })?;
        let descriptor = unsafe { &*descriptor_ptr };
        let metadata = super::PluginDescriptor {
            id: c_string(descriptor.id, "plugin id")?,
            name: c_string(descriptor.name, "plugin name")?,
            vendor: c_string(descriptor.vendor, "plugin vendor")?,
            version: c_string(descriptor.version, "plugin version")?,
        };
        let mut host_context = Box::new(HostContext::new());
        let host: Box<clap_host> = make_host(&mut host_context);
        let create = factory_ref
            .create_plugin
            .ok_or_else(|| "CLAP factory has no create callback".to_string())?;
        let plugin_id = CString::new(metadata.id.as_bytes())
            .map_err(|_| "plugin id contains a null byte".to_string())?;
        let plugin_ptr = unsafe { create(factory_ptr, &*host, plugin_id.as_ptr()) };
        if plugin_ptr.is_null() {
            return Err("CLAP factory failed to create the plugin instance".to_string());
        }
        let plugin = unsafe { &*plugin_ptr };
        let Some(plugin_init) = plugin.init else {
            if let Some(destroy) = plugin.destroy {
                unsafe { destroy(plugin_ptr) };
            }
            return Err("CLAP plugin has no init callback".to_string());
        };
        if !unsafe { plugin_init(plugin_ptr) } {
            if let Some(destroy) = plugin.destroy {
                unsafe { destroy(plugin_ptr) };
            }
            return Err("CLAP plugin initialization failed".to_string());
        }

        let mut instance = Self {
            _library: LibraryState {
                _entry: entry_guard,
                _library: library,
            },
            plugin: plugin_ptr,
            host_context,
            _host: host,
            initialized: true,
            active: false,
            processing: false,
            max_block_size: 0,
            main_input_channels: 0,
            main_output_channels: 0,
            main_input_port: 0,
            main_output_port: 0,
            input_ports: Vec::new(),
            output_ports: Vec::new(),
            input_audio_buffers: Vec::new(),
            output_audio_buffers: Vec::new(),
            parameters: Arc::from([]),
            parameter_descriptors: Vec::new(),
            parameter_extension: None,
            state_extension: None,
            latency_extension: None,
            event_buffer: EventBuffer::new(0),
            steady_time: 0,
            latency_samples: 0,
        };
        instance.load_extensions();
        Ok((instance, metadata))
    }

    fn load_extensions(&mut self) {
        self.parameter_extension = self.extension(CLAP_EXT_PARAMS);
        self.state_extension = self.extension(CLAP_EXT_STATE);
        self.latency_extension = self.extension(CLAP_EXT_LATENCY);
        self.load_parameters();
    }

    pub(super) fn extension<T: Copy>(&self, id: &CStr) -> Option<T> {
        let plugin = unsafe { &*self.plugin };
        let get_extension = plugin.get_extension?;
        let pointer = unsafe { get_extension(self.plugin, id.as_ptr()) };
        if pointer.is_null() {
            None
        } else {
            Some(unsafe { *pointer.cast::<T>() })
        }
    }

    fn load_parameters(&mut self) {
        let Some(extension) = self.parameter_extension else {
            return;
        };
        let (Some(count), Some(get_info)) = (extension.count, extension.get_info) else {
            return;
        };
        let count = unsafe { count(self.plugin) } as usize;
        let mut parameters = Vec::with_capacity(count);
        self.parameter_descriptors.reserve(count);
        for index in 0..count {
            let mut raw = unsafe { std::mem::zeroed::<clap_param_info>() };
            if !unsafe { get_info(self.plugin, index as u32, &mut raw) } {
                continue;
            }
            let name = c_array_string(&raw.name);
            let module = c_array_string(&raw.module);
            self.parameter_descriptors.push(ParameterDescriptor {
                id: raw.id,
                flags: raw.flags,
                name,
                module,
                min_value: raw.min_value,
                max_value: raw.max_value,
                default_value: raw.default_value,
            });
            parameters.push(Arc::new(super::events::ParameterSlot {
                id: raw.id,
                flags: raw.flags,
                min_value: raw.min_value,
                max_value: raw.max_value,
                value_bits: AtomicU64::new(raw.default_value.to_bits()),
                dirty: AtomicBool::new(false),
            }));
        }
        self.parameters = Arc::from(parameters);
        self.event_buffer = EventBuffer::new(self.parameters.len());
    }
}

fn c_string(pointer: *const std::ffi::c_char, field: &str) -> Result<String, String> {
    if pointer.is_null() {
        return Err(format!("CLAP descriptor has a null {field}"));
    }
    Ok(unsafe { CStr::from_ptr(pointer) }
        .to_string_lossy()
        .into_owned())
}

fn c_array_string<const N: usize>(value: &[std::ffi::c_char; N]) -> String {
    let bytes = unsafe { std::slice::from_raw_parts(value.as_ptr().cast::<u8>(), N) };
    let end = bytes.iter().position(|byte| *byte == 0).unwrap_or(N);
    String::from_utf8_lossy(&bytes[..end]).into_owned()
}
