use crate::ffi::{
    CLAP_EXT_AUDIO_PORTS, CLAP_EXT_AUDIO_PORTS_CONFIG, CLAP_EXT_LATENCY, CLAP_EXT_PARAMS,
    CLAP_EXT_STATE, CLAP_EXT_THREAD_CHECK, clap_host, clap_host_audio_ports,
    clap_host_audio_ports_config, clap_host_latency, clap_host_params, clap_host_state,
    clap_host_thread_check,
};
use std::{
    ffi::{CStr, c_char, c_void},
    ptr,
    sync::atomic::{AtomicBool, Ordering},
    thread::ThreadId,
};

pub(crate) struct HostContext {
    pub(crate) main_thread: ThreadId,
    pub(crate) audio_thread: AtomicBool,
    pub(crate) latency_changed: AtomicBool,
    pub(crate) params_changed: AtomicBool,
    pub(crate) state_changed: AtomicBool,
    pub(crate) audio_ports_changed: AtomicBool,
    pub(crate) audio_ports_config_changed: AtomicBool,
    pub(crate) restart_requested: AtomicBool,
    pub(crate) process_requested: AtomicBool,
    pub(crate) callback_requested: AtomicBool,
}

impl HostContext {
    pub(crate) fn new() -> Self {
        Self {
            main_thread: std::thread::current().id(),
            audio_thread: AtomicBool::new(false),
            latency_changed: AtomicBool::new(false),
            params_changed: AtomicBool::new(false),
            state_changed: AtomicBool::new(false),
            audio_ports_changed: AtomicBool::new(false),
            audio_ports_config_changed: AtomicBool::new(false),
            restart_requested: AtomicBool::new(false),
            process_requested: AtomicBool::new(false),
            callback_requested: AtomicBool::new(false),
        }
    }
}

static HOST_NAME: &CStr = c"Analog-Vibe Plugin Host";
static HOST_VENDOR: &CStr = c"Analog-Vibe";
static HOST_URL: &CStr = c"https://example.invalid";
static HOST_VERSION: &CStr = c"0.1.0";

pub(crate) static HOST_THREAD_CHECK: clap_host_thread_check = clap_host_thread_check {
    is_main_thread: Some(is_main_thread),
    is_audio_thread: Some(is_audio_thread),
};
pub(crate) static HOST_LATENCY: clap_host_latency = clap_host_latency {
    changed: Some(latency_changed),
};
pub(crate) static HOST_PARAMS: clap_host_params = clap_host_params {
    rescan: Some(params_rescan),
    clear: Some(params_clear),
    request_flush: Some(params_request_flush),
};
pub(crate) static HOST_STATE: clap_host_state = clap_host_state {
    mark_dirty: Some(state_mark_dirty),
};
pub(crate) static HOST_AUDIO_PORTS: clap_host_audio_ports = clap_host_audio_ports {
    is_rescan_flag_supported: Some(audio_ports_rescan_supported),
    rescan: Some(audio_ports_rescan),
};
pub(crate) static HOST_AUDIO_PORTS_CONFIG: clap_host_audio_ports_config =
    clap_host_audio_ports_config {
        rescan: Some(audio_ports_config_rescan),
    };

pub(crate) fn make_host(context: &mut HostContext) -> Box<clap_host> {
    Box::new(clap_host {
        clap_version: crate::ffi::CLAP_VERSION,
        host_data: (context as *mut HostContext).cast(),
        name: HOST_NAME.as_ptr(),
        vendor: HOST_VENDOR.as_ptr(),
        url: HOST_URL.as_ptr(),
        version: HOST_VERSION.as_ptr(),
        get_extension: Some(get_extension),
        request_restart: Some(request_restart),
        request_process: Some(request_process),
        request_callback: Some(request_callback),
    })
}

unsafe fn context(host: *const clap_host) -> Option<&'static HostContext> {
    if host.is_null() || unsafe { (*host).host_data }.is_null() {
        return None;
    }
    Some(unsafe { &*((*host).host_data.cast::<HostContext>()) })
}

unsafe extern "C" fn get_extension(
    _host: *const clap_host,
    extension_id: *const c_char,
) -> *const c_void {
    if extension_id.is_null() {
        return ptr::null();
    }
    let id = unsafe { CStr::from_ptr(extension_id) };
    if id == CLAP_EXT_THREAD_CHECK {
        (&HOST_THREAD_CHECK as *const clap_host_thread_check).cast()
    } else if id == CLAP_EXT_LATENCY {
        (&HOST_LATENCY as *const clap_host_latency).cast()
    } else if id == CLAP_EXT_PARAMS {
        (&HOST_PARAMS as *const clap_host_params).cast()
    } else if id == CLAP_EXT_STATE {
        (&HOST_STATE as *const clap_host_state).cast()
    } else if id == CLAP_EXT_AUDIO_PORTS {
        (&HOST_AUDIO_PORTS as *const clap_host_audio_ports).cast()
    } else if id == CLAP_EXT_AUDIO_PORTS_CONFIG {
        (&HOST_AUDIO_PORTS_CONFIG as *const clap_host_audio_ports_config).cast()
    } else {
        ptr::null()
    }
}

unsafe extern "C" fn is_main_thread(host: *const clap_host) -> bool {
    unsafe { context(host) }.is_some_and(|ctx| std::thread::current().id() == ctx.main_thread)
}

unsafe extern "C" fn is_audio_thread(host: *const clap_host) -> bool {
    unsafe { context(host) }.is_some_and(|ctx| ctx.audio_thread.load(Ordering::Relaxed))
}

unsafe extern "C" fn latency_changed(host: *const clap_host) {
    if let Some(ctx) = unsafe { context(host) } {
        ctx.latency_changed.store(true, Ordering::Release);
    }
}

unsafe extern "C" fn params_rescan(host: *const clap_host, _flags: u32) {
    if let Some(ctx) = unsafe { context(host) } {
        ctx.params_changed.store(true, Ordering::Release);
    }
}

unsafe extern "C" fn params_clear(host: *const clap_host, _id: u32, _flags: u32) {
    if let Some(ctx) = unsafe { context(host) } {
        ctx.params_changed.store(true, Ordering::Release);
    }
}

unsafe extern "C" fn params_request_flush(host: *const clap_host) {
    if let Some(ctx) = unsafe { context(host) } {
        ctx.params_changed.store(true, Ordering::Release);
    }
}

unsafe extern "C" fn state_mark_dirty(host: *const clap_host) {
    if let Some(ctx) = unsafe { context(host) } {
        ctx.state_changed.store(true, Ordering::Release);
    }
}

unsafe extern "C" fn audio_ports_rescan_supported(_host: *const clap_host, _flag: u32) -> bool {
    false
}

unsafe extern "C" fn audio_ports_rescan(host: *const clap_host, _flags: u32) {
    if let Some(ctx) = unsafe { context(host) } {
        ctx.audio_ports_changed.store(true, Ordering::Release);
    }
}

unsafe extern "C" fn audio_ports_config_rescan(host: *const clap_host) {
    if let Some(ctx) = unsafe { context(host) } {
        ctx.audio_ports_config_changed
            .store(true, Ordering::Release);
    }
}

unsafe extern "C" fn request_restart(host: *const clap_host) {
    if let Some(ctx) = unsafe { context(host) } {
        ctx.restart_requested.store(true, Ordering::Release);
    }
}

unsafe extern "C" fn request_process(host: *const clap_host) {
    if let Some(ctx) = unsafe { context(host) } {
        ctx.process_requested.store(true, Ordering::Release);
    }
}

unsafe extern "C" fn request_callback(host: *const clap_host) {
    if let Some(ctx) = unsafe { context(host) } {
        ctx.callback_requested.store(true, Ordering::Release);
    }
}
