use core::ffi::CStr;
use std::ffi::CString;

use crate::addresses;

use super::storm;

pub type LoadCachedGameFileFn = unsafe extern "C" fn(
    path: *const u8,
    out_buffer: *mut *mut u8,
    out_size: *mut u32,
    take_ownership: i32,
) -> i32;

pub type ReleaseLoadedFileBufferFn =
    unsafe extern "C" fn(buffer: *mut u8, force_free: i32) -> i32;

fn release_loaded_file_buffer(buffer: *mut u8) {
    if buffer.is_null() {
        return;
    }

    unsafe {
        let release: ReleaseLoadedFileBufferFn =
            core::mem::transmute(addresses::get().archives.release_loaded_file_buffer);
        release(buffer, 1);
    }
}

pub fn read_mpq_file(path: &CStr) -> Option<Vec<u8>> {
    let (buffer, size) = storm::load_file(path)?;

    let bytes = unsafe { core::slice::from_raw_parts(buffer, size as usize).to_vec() };
    release_loaded_file_buffer(buffer);
    Some(bytes)
}

pub fn read_cached_game_file(path: &CStr) -> Option<Vec<u8>> {
    let addrs = addresses::get();
    let mut buffer: *mut u8 = core::ptr::null_mut();
    let mut size = 0u32;

    let ok = unsafe {
        let f: LoadCachedGameFileFn = core::mem::transmute(addrs.archives.load_cached_game_file);
        f(path.as_ptr() as *const u8, &mut buffer, &mut size, 0)
    };

    if ok == 0 || buffer.is_null() {
        return None;
    }

    let bytes = unsafe { core::slice::from_raw_parts(buffer, size as usize).to_vec() };
    release_loaded_file_buffer(buffer);
    Some(bytes)
}

pub fn read_mpq_file_str(path: &str) -> Option<Vec<u8>> {
    let path = CString::new(path).ok()?;
    read_mpq_file(&path)
}

pub fn read_cached_game_file_str(path: &str) -> Option<Vec<u8>> {
    let path = CString::new(path).ok()?;
    read_cached_game_file(&path)
}
