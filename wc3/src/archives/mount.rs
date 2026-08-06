use core::ffi::CStr;
use std::ffi::CString;

use super::errors::MountError;
use super::storm;

pub mod mpq_open_flags {
    pub const NONE: u32 = 0;
    pub const UNSUPPORTED_0X1: u32 = 0x1;
    pub const ASYNC_INDEX: u32 = 0x2;
    pub const UNKNOWN_0X4: u32 = 0x4;
}

pub const DEFAULT_MPQ_OPEN_FLAGS: u32 = mpq_open_flags::ASYNC_INDEX;

pub fn open_archive_file(path: &CStr, priority: i32, flags: u32) -> Option<u32> {
    storm::open_archive(path, priority as u32, flags).map(|h| h as u32)
}

pub fn mount_mpq_file_cstr(path: &CStr, priority: i32) -> Option<u32> {
    open_archive_file(path, priority, DEFAULT_MPQ_OPEN_FLAGS)
}

pub fn mount_mpq_file(path: &str, priority: i32) -> Result<u32, MountError> {
    let cstring = CString::new(path).map_err(|_| MountError::InteriorNul)?;
    mount_mpq_file_cstr(&cstring, priority).ok_or(MountError::EngineRejected)
}

pub fn queue_mpq_file(path: &str, priority: i32) -> bool {
    let Ok(path) = CString::new(path) else {
        return false;
    };

    crate::sys::wc3sys_queue_mpq_file()(path.as_ptr() as *const u8, priority) != 0
}
