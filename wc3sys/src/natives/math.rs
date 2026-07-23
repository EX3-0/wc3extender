use core::ffi::c_void;
use std::ffi::CString;

use crate::{engines, logging};

fn register_native(name: &str, signature: &str, func: *const c_void) {
    let c_name = CString::new(name).unwrap();
    let c_sig = CString::new(signature).unwrap();

    match engines::request_plugin_native(c_name, c_sig, func) {
        Ok(_) => crate::log_native_registration!("math: queued {name} {signature}"),
        Err(e) => logging::error(&format!("math: failed to queue {name}: {e}")),
    }
}

pub unsafe extern "C" fn math_round_native(value: *const f32) -> i32 {
    if value.is_null() {
        return 0;
    }

    let value = unsafe { *value };
    value.round_ties_even() as i32
}

pub unsafe extern "C" fn bit_or_native(a: i32, b: i32) -> i32 {
    a | b
}

pub unsafe extern "C" fn bit_and_native(a: i32, b: i32) -> i32 {
    a & b
}

pub unsafe extern "C" fn bit_xor_native(a: i32, b: i32) -> i32 {
    a ^ b
}

pub fn register_custom_natives() {
    register_native("MathRound", "(R)I", math_round_native as *const c_void);
    register_native("BlzBitOr", "(II)I", bit_or_native as *const c_void);
    register_native("BlzBitAnd", "(II)I", bit_and_native as *const c_void);
    register_native("BlzBitXor", "(II)I", bit_xor_native as *const c_void);
}
