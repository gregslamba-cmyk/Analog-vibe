use crate::ffi::{clap_istream, clap_ostream};
use std::{ffi::c_void, ptr, slice};

pub(crate) unsafe fn save_to_bytes(
    plugin: *const crate::ffi::clap_plugin,
    extension: &crate::ffi::clap_plugin_state,
) -> Result<Vec<u8>, String> {
    let save = extension
        .save
        .ok_or("CLAP state save callback is missing")?;
    let mut bytes = Vec::new();
    let stream = clap_ostream {
        ctx: (&mut bytes as *mut Vec<u8>).cast(),
        write: Some(stream_write),
    };
    if !unsafe { save(plugin, &stream) } {
        return Err("CLAP plugin rejected state save".to_string());
    }
    Ok(bytes)
}

pub(crate) unsafe fn load_from_bytes(
    plugin: *const crate::ffi::clap_plugin,
    extension: &crate::ffi::clap_plugin_state,
    bytes: &[u8],
) -> Result<(), String> {
    let load = extension
        .load
        .ok_or("CLAP state load callback is missing")?;
    let mut cursor = InputCursor { bytes, offset: 0 };
    let stream = clap_istream {
        ctx: (&mut cursor as *mut InputCursor<'_>).cast(),
        read: Some(stream_read),
    };
    if !unsafe { load(plugin, &stream) } {
        return Err("CLAP plugin rejected state load".to_string());
    }
    Ok(())
}

unsafe extern "C" fn stream_write(
    stream: *const clap_ostream,
    buffer: *const c_void,
    size: u64,
) -> i64 {
    if stream.is_null() {
        return -1;
    }
    if size == 0 {
        return 0;
    }
    if buffer.is_null() {
        return -1;
    }
    let context = unsafe { (*stream).ctx.cast::<Vec<u8>>() };
    if context.is_null() {
        return -1;
    }
    let Ok(size) = usize::try_from(size) else {
        return -1;
    };
    let bytes = unsafe { slice::from_raw_parts(buffer.cast::<u8>(), size) };
    unsafe { &mut *context }.extend_from_slice(bytes);
    i64::try_from(size).unwrap_or(-1)
}

struct InputCursor<'a> {
    bytes: &'a [u8],
    offset: usize,
}

unsafe extern "C" fn stream_read(
    stream: *const clap_istream,
    buffer: *mut c_void,
    size: u64,
) -> i64 {
    if stream.is_null() {
        return -1;
    }
    if size == 0 {
        return 0;
    }
    if buffer.is_null() {
        return -1;
    }
    let context = unsafe { (*stream).ctx.cast::<InputCursor<'_>>() };
    if context.is_null() {
        return -1;
    }
    let Ok(requested) = usize::try_from(size) else {
        return -1;
    };
    let cursor = unsafe { &mut *context };
    let remaining = cursor.bytes.len().saturating_sub(cursor.offset);
    let count = requested.min(remaining);
    let Some(end) = cursor.offset.checked_add(count) else {
        return -1;
    };
    let Some(source) = cursor.bytes.get(cursor.offset..end) else {
        return -1;
    };
    unsafe { ptr::copy_nonoverlapping(source.as_ptr(), buffer.cast::<u8>(), count) };
    cursor.offset = end;
    i64::try_from(count).unwrap_or(-1)
}
