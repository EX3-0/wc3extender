pub mod lua;

use core::ffi::c_void;
use std::ffi::CString;

use crate::sys::wc3sys_register_native;

pub fn register_native(name: &str, signature: &str, func: *const c_void) {
    let c_name = CString::new(name).expect("invalid native name");
    let c_sig = CString::new(signature).expect("invalid native signature");

    wc3sys_register_native()(
        c_name.as_ptr() as *const u8,
        c_sig.as_ptr() as *const u8,
        func,
    );
}
