use crate::ffi::clap_plugin_entry;
#[cfg(unix)]
use std::{ffi::CString, ptr};
use std::{
    ffi::{CStr, c_void},
    path::Path,
};

pub(super) struct EntryGuard {
    pub(super) entry: clap_plugin_entry,
    initialized: bool,
}

impl EntryGuard {
    pub(super) fn initialized(entry: clap_plugin_entry) -> Self {
        Self {
            entry,
            initialized: true,
        }
    }
}

impl Drop for EntryGuard {
    fn drop(&mut self) {
        if self.initialized
            && let Some(deinit) = self.entry.deinit
        {
            unsafe { deinit() };
        }
    }
}

pub(crate) struct LibraryState {
    pub(super) _entry: EntryGuard,
    pub(super) _library: DynamicLibrary,
}

pub(super) struct DynamicLibrary(*mut c_void);

impl DynamicLibrary {
    pub(super) fn open(path: &Path) -> Result<Self, String> {
        #[cfg(unix)]
        {
            let path = CString::new(path.as_os_str().to_string_lossy().as_bytes())
                .map_err(|_| "plugin path contains a null byte".to_string())?;
            let handle = unsafe { libc::dlopen(path.as_ptr(), libc::RTLD_NOW | libc::RTLD_LOCAL) };
            if handle.is_null() {
                return Err(last_dynamic_loader_error("dlopen"));
            }
            Ok(Self(handle))
        }
        #[cfg(not(unix))]
        {
            let _ = path;
            Err("CLAP dynamic loading is currently supported only on Unix".to_string())
        }
    }

    pub(super) fn symbol<T>(&self, name: &CStr) -> Result<*const T, String> {
        #[cfg(unix)]
        {
            let pointer = unsafe { libc::dlsym(self.0, name.as_ptr()) };
            if pointer.is_null() {
                return Err(last_dynamic_loader_error("dlsym"));
            }
            Ok(pointer.cast())
        }
        #[cfg(not(unix))]
        {
            let _ = name;
            Err("CLAP dynamic loading is currently supported only on Unix".to_string())
        }
    }
}

impl Drop for DynamicLibrary {
    fn drop(&mut self) {
        #[cfg(unix)]
        if !self.0.is_null() {
            unsafe { libc::dlclose(self.0) };
            self.0 = ptr::null_mut();
        }
    }
}

unsafe impl Send for DynamicLibrary {}

#[cfg(unix)]
fn last_dynamic_loader_error(operation: &str) -> String {
    let error = unsafe { libc::dlerror() };
    if error.is_null() {
        format!("{operation} failed with an unknown dynamic loader error")
    } else {
        format!(
            "{operation} failed: {}",
            unsafe { CStr::from_ptr(error) }.to_string_lossy()
        )
    }

    #[cfg(not(unix))]
    fn last_dynamic_loader_error(operation: &str) -> String {
        format!("{operation} is unavailable on this platform")
    }
}
