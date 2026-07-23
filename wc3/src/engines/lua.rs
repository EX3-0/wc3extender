use core::ffi::c_void;
use std::ffi::CString;

use crate::sys::{wc3sys_lua_generation, wc3sys_lua_register_function, wc3sys_lua_state};

/// Registers a Lua-only global function backed by the WC3 x86 native ABI.
pub fn register_function(name: &str, signature: &str, function: *const c_void) -> bool {
    let name = CString::new(name).expect("invalid Lua function name");
    let signature = CString::new(signature).expect("invalid Lua function signature");

    wc3sys_lua_register_function()(
        name.as_ptr() as *const u8,
        signature.as_ptr() as *const u8,
        function,
    ) != 0
}


/// Returns the current engine-owned `lua_State*`, or null when Lua is unavailable.
///
/// The pointer is invalidated whenever `generation()` changes.
pub fn state() -> *mut c_void {
    wc3sys_lua_state()()
}

/// Increments whenever the engine replaces its Lua state.
pub fn generation() -> u32 {
    wc3sys_lua_generation()()
}
