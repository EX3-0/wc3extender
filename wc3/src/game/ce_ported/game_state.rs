use core::ffi::c_void;

use crate::addresses;

use super::key::Key;
use super::stored_handle::StoredHandle;

pub const SIZE: usize = 0x364;
pub const HANDLE_BASE: i32 = 1_048_576;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct CGameStateVirtualFunctionTable {
    pub complete_object_destructor: usize,
    pub deleting_destructor: usize,
    pub register_event: usize,
    pub filter_event: usize,
    pub dispatch_event: usize,
    pub method_5: usize,
    pub method_6: usize,
    pub method_7: usize,
    pub method_8: usize,
    pub method_9: usize,
    pub method_10: usize,
    pub method_11: usize,
    pub method_12: usize,
    pub method_13: usize,
    pub method_14: usize,
    pub method_15: usize,
    pub method_16: usize,
    pub method_17: usize,
    pub method_18: usize,
    pub method_19: usize,
    pub method_20: usize,
    pub method_21: usize,
    pub get_type_name: usize,
    pub method_23: usize,
    pub method_24: usize,
    pub method_25: usize,
    pub method_26: usize,
    pub method_27: usize,
    pub method_28: usize,
    pub method_29: usize,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct CGameState {
    pub virtual_functions: *const CGameStateVirtualFunctionTable,
    pub reference_count: i32,
    pub field_008: usize,
    pub key: Key,
    pub field_014: usize,
    pub field_018: usize,
    pub field_01c: usize,
    pub field_020: usize,
    pub field_024: usize,
    pub field_028: usize,
    pub field_02c: usize,
    pub field_030: usize,
    pub field_034: usize,
    pub field_038: usize,
    pub field_03c: usize,
    pub field_040: usize,
    pub field_044: usize,
    pub field_048: usize,
    pub field_04c: usize,
    pub field_050: usize,
    pub field_054: usize,
    pub field_058: usize,
    pub field_05c: usize,
    pub field_060: usize,
    pub field_064: usize,
    pub field_068: usize,
    pub field_06c: usize,
    pub field_070: usize,
    pub field_074: usize,
    pub field_078: usize,
    pub field_07c: usize,
    pub field_080: usize,
    pub field_084: usize,
    pub field_088: usize,
    pub field_08c: usize,
    pub field_090: usize,
    pub field_094: usize,
    pub field_098: usize,
    pub field_09c: usize,
    pub field_0a0: usize,
    pub field_0a4: usize,
    pub field_0a8: usize,
    pub field_0ac: usize,
    pub field_0b0: usize,
    pub field_0b4: usize,
    pub field_0b8: usize,
    pub field_0bc: usize,
    pub field_0c0: usize,
    pub field_0c4: usize,
    pub field_0c8: usize,
    pub field_0cc: usize,
    pub field_0d0: usize,
    pub field_0d4: usize,
    pub field_0d8: usize,
    pub field_0dc: usize,
    pub field_0e0: usize,
    pub field_0e4: usize,
    pub field_0e8: usize,
    pub field_0ec: usize,
    pub field_0f0: usize,
    pub field_0f4: usize,
    pub field_0f8: usize,
    pub field_0fc: usize,
    pub field_100: usize,
    pub field_104: usize,
    pub field_108: usize,
    pub field_10c: usize,
    pub field_110: usize,
    pub field_114: usize,
    pub field_118: usize,
    pub field_11c: usize,
    pub field_120: usize,
    pub field_124: usize,
    pub field_128: usize,
    pub field_12c: usize,
    pub field_130: usize,
    pub field_134: usize,
    pub field_138: usize,
    pub field_13c: usize,
    pub field_140: usize,
    pub field_144: usize,
    pub field_148: usize,
    pub field_14c: usize,
    pub field_150: usize,
    pub field_154: usize,
    pub field_158: usize,
    pub field_15c: usize,
    pub field_160: usize,
    pub field_164: usize,
    pub field_168: usize,
    pub field_16c: usize,
    pub field_170: usize,
    pub field_174: usize,
    pub field_178: usize,
    pub field_17c: usize,
    pub field_180: usize,
    pub field_184: usize,
    pub field_188: usize,
    pub field_18c: usize,
    pub field_190: usize,
    pub handle_count: i32,
    pub handle_array: *const StoredHandle,
    pub field_19c: usize,
    pub field_1a0: usize,
    pub field_1a4: usize,
    pub field_1a8: usize,
    pub field_1ac: usize,
    pub field_1b0: usize,
    pub field_1b4: usize,
    pub field_1b8: usize,
    pub field_1bc: usize,
    pub field_1c0: usize,
    pub field_1c4: usize,
    pub field_1c8: usize,
    pub field_1cc: usize,
    pub field_1d0: usize,
    pub field_1d4: usize,
    pub field_1d8: usize,
    pub field_1dc: usize,
    pub field_1e0: usize,
    pub field_1e4: usize,
    pub field_1e8: usize,
    pub field_1ec: usize,
    pub field_1f0: usize,
    pub field_1f4: usize,
    pub field_1f8: usize,
    pub field_1fc: usize,
    pub field_200: usize,
    pub field_204: usize,
    pub field_208: usize,
    pub field_20c: usize,
    pub field_210: usize,
    pub field_214: usize,
    pub field_218: usize,
    pub field_21c: usize,
    pub field_220: usize,
    pub field_224: usize,
    pub field_228: usize,
    pub field_22c: usize,
    pub field_230: usize,
    pub field_234: usize,
    pub field_238: usize,
    pub field_23c: usize,
    pub field_240: usize,
    pub field_244: usize,
    pub field_248: usize,
    pub field_24c: usize,
    pub field_250: usize,
    pub field_254: usize,
    pub field_258: usize,
    pub field_25c: usize,
    pub field_260: usize,
    pub field_264: usize,
    pub field_268: usize,
    pub field_26c: usize,
    pub field_270: usize,
    pub field_274: usize,
    pub field_278: usize,
    pub field_27c: usize,
    pub field_280: usize,
    pub field_284: usize,
    pub field_288: usize,
    pub field_28c: usize,
    pub field_290: usize,
    pub field_294: usize,
    pub field_298: usize,
    pub field_29c: usize,
    pub field_2a0: usize,
    pub field_2a4: usize,
    pub field_2a8: usize,
    pub field_2ac: usize,
    pub field_2b0: usize,
    pub field_2b4: usize,
    pub field_2b8: usize,
    pub field_2bc: usize,
    pub field_2c0: usize,
    pub field_2c4: usize,
    pub field_2c8: usize,
    pub field_2cc: usize,
    pub field_2d0: usize,
    pub field_2d4: usize,
    pub field_2d8: usize,
    pub field_2dc: usize,
    pub field_2e0: usize,
    pub field_2e4: usize,
    pub field_2e8: usize,
    pub field_2ec: usize,
    pub field_2f0: usize,
    pub field_2f4: usize,
    pub field_2f8: usize,
    pub field_2fc: usize,
    pub field_300: usize,
    pub field_304: usize,
    pub field_308: usize,
    pub field_30c: usize,
    pub field_310: usize,
    pub field_314: usize,
    pub field_318: usize,
    pub field_31c: usize,
    pub field_320: usize,
    pub field_324: usize,
    pub field_328: usize,
    pub field_32c: usize,
    pub field_330: usize,
    pub field_334: usize,
    pub field_338: usize,
    pub field_33c: usize,
    pub field_340: usize,
    pub field_344: usize,
    pub field_348: usize,
    pub field_34c: usize,
    pub field_350: usize,
    pub field_354: usize,
    pub field_358: usize,
    pub field_35c: usize,
    pub field_360: usize,
}

pub type CreateHandleFn = unsafe extern "thiscall" fn(game_state: *mut CGameState, agent: usize, a3: i32) -> i32;
pub type DispatchScriptEventFn = unsafe extern "thiscall" fn(game_state: *mut CGameState, event_id: i32, event_data: *mut c_void);
pub type DecrementReferenceCountFn = unsafe extern "thiscall" fn(game_state: *mut CGameState);
pub type IsEventEnabledFn = unsafe extern "thiscall" fn(game_state: *mut CGameState, event_id: i32) -> i32;
pub type HandleRefCountFn = unsafe extern "thiscall" fn(game_state: *mut CGameState, handle: i32);

pub unsafe fn create_handle(game_state: usize, agent: usize, a3: i32) -> u32 {
    if game_state == 0 || agent == 0 {
        return 0;
    }

    let f: CreateHandleFn = unsafe { core::mem::transmute(addresses::get().game_state.create_handle) };
    unsafe { f(game_state as *mut CGameState, agent, a3) as u32 }
}

pub unsafe fn dispatch_script_event(game_state: usize, event_id: i32, event_data: *mut c_void) {
    if game_state == 0 {
        return;
    }

    let f: DispatchScriptEventFn = unsafe { core::mem::transmute(addresses::get().game_state.dispatch_event) };
    unsafe { f(game_state as *mut CGameState, event_id, event_data) };
}

pub unsafe fn decrement_reference_count(game_state: usize) {
    if game_state == 0 {
        return;
    }

    let f: DecrementReferenceCountFn =
        unsafe { core::mem::transmute(addresses::get().game_state.decrement_reference_count) };
    unsafe { f(game_state as *mut CGameState) };
}

pub unsafe fn is_event_enabled(game_state: usize, event_id: i32) -> bool {
    if game_state == 0 {
        return false;
    }

    let f: IsEventEnabledFn = unsafe { core::mem::transmute(addresses::get().game_state.is_event_enabled) };
    unsafe { f(game_state as *mut CGameState, event_id) != 0 }
}

pub unsafe fn decrement_handle_ref_count(game_state: usize, handle: i32) {
    if game_state == 0 {
        return;
    }

    let f: HandleRefCountFn =
        unsafe { core::mem::transmute(addresses::get().game_state.decrement_handle_ref_count) };
    unsafe { f(game_state as *mut CGameState, handle) };
}

pub unsafe fn increment_handle_ref_count(game_state: usize, handle: i32) {
    if game_state == 0 {
        return;
    }

    let f: HandleRefCountFn =
        unsafe { core::mem::transmute(addresses::get().game_state.increment_handle_ref_count) };
    unsafe { f(game_state as *mut CGameState, handle) };
}

pub unsafe fn as_ref<'a>(game_state: usize) -> Option<&'a CGameState> {
    if game_state == 0 {
        None
    } else {
        Some(unsafe { &*(game_state as *const CGameState) })
    }
}

pub unsafe fn handle_count(game_state: usize) -> i32 {
    unsafe { as_ref(game_state) }
        .map(|state| state.handle_count)
        .unwrap_or(0)
}

pub unsafe fn handle_array(game_state: usize) -> usize {
    unsafe { as_ref(game_state) }
        .map(|state| state.handle_array as usize)
        .unwrap_or(0)
}

pub unsafe fn is_valid_handle(game_state: usize, handle: i32) -> bool {
    if handle < HANDLE_BASE {
        return false;
    }

    let index = handle - HANDLE_BASE;
    index < unsafe { handle_count(game_state) }
}

pub unsafe fn stored_handle(game_state: usize, handle: i32) -> Option<StoredHandle> {
    if !unsafe { is_valid_handle(game_state, handle) } {
        return None;
    }

    let array = unsafe { handle_array(game_state) };
    if array == 0 {
        return None;
    }

    let index = (handle - HANDLE_BASE) as usize;
    Some(unsafe { (array as *const StoredHandle).add(index).read_unaligned() })
}

pub unsafe fn handle_reference_count(game_state: usize, handle: i32) -> i32 {
    unsafe { stored_handle(game_state, handle) }
        .map(|stored| stored.ref_count)
        .unwrap_or(0)
}

const _: [(); SIZE] = [(); core::mem::size_of::<CGameState>()];
