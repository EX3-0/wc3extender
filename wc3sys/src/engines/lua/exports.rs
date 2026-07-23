use core::ffi::c_void;

use crate::{c_abi, logging};

#[unsafe(no_mangle)]
pub extern "C" fn wc3sys_lua_register_function(
    name: *const u8,
    signature: *const u8,
    function: *const c_void,
) -> i32 {
    let Some(name) = (unsafe { c_abi::borrowed_str_from_ptr(name) }) else {
        logging::warn("wc3sys_lua_register_function: null/invalid name");
        return 0;
    };

    let Some(signature) = (unsafe { c_abi::borrowed_str_from_ptr(signature) }) else {
        logging::warn(&format!(
            "wc3sys_lua_register_function({name}): null/invalid signature"
        ));
        return 0;
    };

    let Some(engine) = super::engine() else {
        logging::warn("wc3sys_lua_register_function: Lua engine not installed");
        return 0;
    };

    match engine.register_function(name, signature, function) {
        Ok(()) => 1,
        Err(error) => {
            logging::warn(&format!(
                "wc3sys_lua_register_function({name}): {error}"
            ));
            0
        }
    }
}


#[unsafe(no_mangle)]
pub extern "C" fn wc3sys_lua_state() -> *mut c_void {
    super::engine()
        .map(|engine| engine.state_ptr())
        .unwrap_or(core::ptr::null_mut())
}

#[unsafe(no_mangle)]
pub extern "C" fn wc3sys_lua_generation() -> u32 {
    super::engine()
        .map(|engine| engine.generation())
        .unwrap_or(0)
}
