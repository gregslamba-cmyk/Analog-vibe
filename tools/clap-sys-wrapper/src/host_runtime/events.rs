use crate::ffi::{
    CLAP_CORE_EVENT_SPACE_ID, CLAP_EVENT_IS_LIVE, CLAP_EVENT_PARAM_VALUE, clap_event_header,
    clap_event_param_value, clap_input_events, clap_output_events,
};
use std::{
    ffi::c_void,
    ptr,
    sync::{Arc, atomic::Ordering},
};

pub(crate) struct ParameterSlot {
    pub(crate) id: u32,
    pub(crate) flags: u32,
    pub(crate) min_value: f64,
    pub(crate) max_value: f64,
    pub(crate) value_bits: std::sync::atomic::AtomicU64,
    pub(crate) dirty: std::sync::atomic::AtomicBool,
}

impl ParameterSlot {
    pub(crate) fn set(&self, value: f64) {
        self.value_bits.store(value.to_bits(), Ordering::Relaxed);
        self.dirty.store(true, Ordering::Release);
    }
}

pub(crate) struct EventBuffer {
    events: Vec<clap_event_param_value>,
    count: usize,
}

impl EventBuffer {
    pub(crate) fn new(capacity: usize) -> Self {
        Self {
            events: Vec::with_capacity(capacity),
            count: 0,
        }
    }

    pub(crate) fn begin_block(&mut self, parameters: &[Arc<ParameterSlot>]) {
        self.events.clear();
        for parameter in parameters {
            if parameter.dirty.swap(false, Ordering::AcqRel) {
                let value = f64::from_bits(parameter.value_bits.load(Ordering::Relaxed));
                self.events.push(clap_event_param_value {
                    header: clap_event_header {
                        size: std::mem::size_of::<clap_event_param_value>() as u32,
                        time: 0,
                        space_id: CLAP_CORE_EVENT_SPACE_ID,
                        type_: CLAP_EVENT_PARAM_VALUE,
                        flags: CLAP_EVENT_IS_LIVE,
                    },
                    param_id: parameter.id,
                    cookie: ptr::null_mut(),
                    note_id: -1,
                    port_index: -1,
                    channel: -1,
                    key: -1,
                    value,
                });
            }
        }
        self.count = self.events.len();
    }

    pub(crate) fn input_events(&mut self) -> clap_input_events {
        clap_input_events {
            ctx: (self as *mut Self).cast(),
            size: Some(input_size),
            get: Some(input_get),
        }
    }
}

unsafe extern "C" fn input_size(events: *const clap_input_events) -> u32 {
    if events.is_null() || unsafe { (*events).ctx }.is_null() {
        return 0;
    }
    let buffer = unsafe { &*((*events).ctx.cast::<EventBuffer>()) };
    buffer.count as u32
}

unsafe extern "C" fn input_get(
    events: *const clap_input_events,
    index: u32,
) -> *const clap_event_header {
    if events.is_null() || unsafe { (*events).ctx }.is_null() {
        return ptr::null();
    }
    let buffer = unsafe { &*((*events).ctx.cast::<EventBuffer>()) };
    buffer
        .events
        .get(index as usize)
        .map_or(ptr::null(), |event| &event.header)
}

pub(crate) fn output_events() -> clap_output_events {
    clap_output_events {
        ctx: ptr::null_mut::<c_void>(),
        try_push: Some(reject_unsupported_output_event),
    }
}

unsafe extern "C" fn reject_unsupported_output_event(
    _events: *const clap_output_events,
    _event: *const clap_event_header,
) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, AtomicU64};

    #[test]
    fn pending_parameter_becomes_a_single_live_clap_event() {
        let parameter = Arc::new(ParameterSlot {
            id: 17,
            flags: 0,
            min_value: 0.0,
            max_value: 1.0,
            value_bits: AtomicU64::new(0.25_f64.to_bits()),
            dirty: AtomicBool::new(false),
        });
        parameter.set(0.75);
        let mut buffer = EventBuffer::new(1);
        buffer.begin_block(&[Arc::clone(&parameter)]);
        let mut input_events = buffer.input_events();

        assert_eq!(
            unsafe { input_events.size.expect("size callback")(&input_events) },
            1
        );
        let header = unsafe { input_events.get.expect("get callback")(&input_events, 0) };
        assert!(!header.is_null());
        let event = unsafe { &*header.cast::<clap_event_param_value>() };
        assert_eq!(event.param_id, 17);
        assert_eq!(event.value, 0.75);
        assert_eq!(event.header.flags, CLAP_EVENT_IS_LIVE);

        buffer.begin_block(&[parameter]);
        input_events = buffer.input_events();
        assert_eq!(
            unsafe { input_events.size.expect("size callback")(&input_events) },
            0
        );
    }

    #[test]
    fn unsupported_plugin_output_events_are_rejected() {
        let output = output_events();
        let event = clap_event_header {
            size: std::mem::size_of::<clap_event_header>() as u32,
            time: 0,
            space_id: CLAP_CORE_EVENT_SPACE_ID,
            type_: CLAP_EVENT_PARAM_VALUE,
            flags: CLAP_EVENT_IS_LIVE,
        };
        assert!(!unsafe { output.try_push.expect("try_push callback")(&output, &event) });
    }
}
