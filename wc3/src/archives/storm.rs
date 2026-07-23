use core::ffi::{c_void, CStr};

use crate::addresses;

pub type SFileOpenArchiveFn =
    unsafe extern "C" fn(path: *const u8, priority: u32, flags: u32, out: *mut usize) -> i32;

pub type SFileOpenFileExFn =
    unsafe extern "C" fn(archive: usize, name: *const u8, mode: u32, out: *mut usize) -> i32;

pub type SFileGetFileSizeFn = unsafe extern "C" fn(file: usize, size_high: *mut i32) -> i32;

pub type SFileReadFileFn = unsafe extern "C" fn(
    file: usize,
    buffer: *mut u8,
    to_read: i32,
    read: *mut i32,
    distance_high: i32,
) -> i32;

pub type SFileCloseFileFn = unsafe extern "C" fn(file: usize) -> i32;

pub type SFileCloseArchiveFn = unsafe extern "C" fn(archive: usize) -> i32;

pub type SFileLoadFileFn = unsafe extern "C" fn(
    name: *const u8,
    out_buffer: *mut *mut u8,
    size: *mut u32,
    reserve: u32,
    overlapped: *mut c_void,
) -> i32;

pub type SFileUnloadFileFn = unsafe extern "C" fn(file: usize) -> i32;

pub type SMemAllocFn = unsafe extern "C" fn(
    size: u32,
    trace_name: usize,
    trace_line: i32,
    flags: i32,
) -> *mut u8;

pub type SMemFreeFn =
    unsafe extern "C" fn(handle: usize, trace_name: usize, trace_line: i32) -> i32;

pub const DEFAULT_OPEN_FILE_MODE: u32 = 0;

pub fn open_archive(path: &CStr, priority: u32, flags: u32) -> Option<usize> {
    let addrs = addresses::get();
    let mut archive = 0usize;

    let ok = unsafe {
        let f: SFileOpenArchiveFn = core::mem::transmute(addrs.storm.sfile_open_archive);
        f(path.as_ptr() as *const u8, priority, flags, &mut archive)
    };

    if ok == 0 || archive == 0 {
        None
    } else {
        Some(archive)
    }
}

pub fn open_file_ex(archive: usize, name: &CStr, mode: u32) -> Option<usize> {
    let addrs = addresses::get();
    let mut file = 0usize;

    let ok = unsafe {
        let f: SFileOpenFileExFn = core::mem::transmute(addrs.storm.sfile_open_file_ex);
        f(archive, name.as_ptr() as *const u8, mode, &mut file)
    };

    if ok == 0 || file == 0 {
        None
    } else {
        Some(file)
    }
}

pub fn get_file_size(file: usize) -> Option<u32> {
    let addrs = addresses::get();

    let size = unsafe {
        let f: SFileGetFileSizeFn = core::mem::transmute(addrs.storm.sfile_get_file_size);
        f(file, core::ptr::null_mut())
    };

    if size <= 0 {
        None
    } else {
        Some(size as u32)
    }
}

pub fn read_file(file: usize, buffer: &mut [u8]) -> Option<usize> {
    let addrs = addresses::get();
    let mut read = 0i32;

    let ok = unsafe {
        let f: SFileReadFileFn = core::mem::transmute(addrs.storm.sfile_read_file);
        f(
            file,
            buffer.as_mut_ptr(),
            buffer.len() as i32,
            &mut read,
            0,
        )
    };

    if ok == 0 {
        None
    } else {
        Some(read as usize)
    }
}

pub fn close_file(file: usize) {
    let addrs = addresses::get();
    unsafe {
        let f: SFileCloseFileFn = core::mem::transmute(addrs.storm.sfile_close_file);
        f(file);
    }
}

pub fn close_archive(archive: usize) {
    let addrs = addresses::get();
    unsafe {
        let f: SFileCloseArchiveFn = core::mem::transmute(addrs.storm.sfile_close_archive);
        f(archive);
    }
}

pub fn load_file(name: &CStr) -> Option<(*mut u8, u32)> {
    let addrs = addresses::get();
    let mut buffer: *mut u8 = core::ptr::null_mut();
    let mut size = 0u32;

    let ok = unsafe {
        let f: SFileLoadFileFn = core::mem::transmute(addrs.storm.sfile_load_file);
        f(
            name.as_ptr() as *const u8,
            &mut buffer,
            &mut size,
            1,
            core::ptr::null_mut(),
        )
    };

    if ok == 0 || buffer.is_null() {
        None
    } else {
        Some((buffer, size))
    }
}

pub fn unload_file(file: usize) {
    let addrs = addresses::get();
    unsafe {
        let f: SFileUnloadFileFn = core::mem::transmute(addrs.storm.sfile_unload_file);
        f(file);
    }
}

pub fn mem_alloc(size: u32) -> *mut u8 {
    let addrs = addresses::get();
    unsafe {
        let f: SMemAllocFn = core::mem::transmute(addrs.storm.smem_alloc);
        f(size, 0, 0, 0)
    }
}

pub fn mem_free(handle: usize) {
    if handle == 0 {
        return;
    }
    let addrs = addresses::get();
    unsafe {
        let f: SMemFreeFn = core::mem::transmute(addrs.storm.smem_free);
        f(handle, 0, 0);
    }
}
