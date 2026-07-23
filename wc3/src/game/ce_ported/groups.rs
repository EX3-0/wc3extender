use core::ffi::c_void;

use crate::addresses;

use super::{game_state, game_war3, key::Key};

pub const SIZE: usize = 0x50;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct CGroupVirtualFunctionTable {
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
    pub method_30: usize,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct CGroup {
    pub virtual_functions: *const CGroupVirtualFunctionTable,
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
}

pub type GroupEnumerateFn = unsafe extern "system" fn(unit: usize, state: *mut c_void) -> i32;

pub type FromHandleFn = unsafe extern "C" fn(handle: u32) -> *mut CGroup;
pub type AddUnitFn = unsafe extern "thiscall" fn(group: *mut CGroup, unit: usize) -> i32;
pub type ClearFn = unsafe extern "thiscall" fn(group: *mut CGroup) -> i32;
pub type EnumerateFn = unsafe extern "thiscall" fn(
    group: *mut CGroup,
    callback: GroupEnumerateFn,
    limit: u32,
    state: *mut c_void,
) -> i32;
pub type RemoveUnitFn = unsafe extern "thiscall" fn(group: *mut CGroup, unit: usize) -> i32;
pub type DecrementReferenceCountFn = unsafe extern "thiscall" fn(group: *mut CGroup);
pub type IsEventEnabledFn = unsafe extern "thiscall" fn(group: *mut CGroup, event_id: i32) -> i32;

pub unsafe fn from_handle_ptr(handle: u32) -> *mut CGroup {
    if handle == 0 {
        return core::ptr::null_mut();
    }

    let f: FromHandleFn = unsafe { core::mem::transmute(addresses::get().groups.from_handle) };
    unsafe { f(handle) }
}

pub unsafe fn from_handle(handle: u32) -> usize {
    unsafe { from_handle_ptr(handle) as usize }
}

pub unsafe fn add_unit(group: usize, unit: usize) -> bool {
    if group == 0 || unit == 0 {
        return false;
    }

    let f: AddUnitFn = unsafe { core::mem::transmute(addresses::get().groups.add_unit) };
    unsafe { f(group as *mut CGroup, unit) != 0 }
}

pub unsafe fn clear(group: usize) {
    if group == 0 {
        return;
    }

    let f: ClearFn = unsafe { core::mem::transmute(addresses::get().groups.clear) };
    unsafe { f(group as *mut CGroup) };
}

pub unsafe fn enumerate(
    group: usize,
    callback: GroupEnumerateFn,
    limit: u32,
    state: *mut c_void,
) -> i32 {
    if group == 0 {
        return 0;
    }

    let f: EnumerateFn = unsafe { core::mem::transmute(addresses::get().groups.enumerate) };
    unsafe { f(group as *mut CGroup, callback, limit, state) }
}

pub unsafe fn remove_unit(group: usize, unit: usize) -> bool {
    if group == 0 || unit == 0 {
        return false;
    }

    let f: RemoveUnitFn = unsafe { core::mem::transmute(addresses::get().groups.remove_unit) };
    unsafe { f(group as *mut CGroup, unit) != 0 }
}

pub unsafe fn decrement_reference_count(group: usize) {
    if group == 0 {
        return;
    }

    let f: DecrementReferenceCountFn =
        unsafe { core::mem::transmute(addresses::get().groups.decrement_reference_count) };
    unsafe { f(group as *mut CGroup) };
}

pub unsafe fn is_event_enabled(group: usize, event_id: i32) -> bool {
    if group == 0 {
        return false;
    }

    let f: IsEventEnabledFn = unsafe { core::mem::transmute(addresses::get().groups.is_event_enabled) };
    unsafe { f(group as *mut CGroup, event_id) != 0 }
}

pub unsafe fn as_ref<'a>(group: usize) -> Option<&'a CGroup> {
    if group == 0 {
        None
    } else {
        Some(unsafe { &*(group as *const CGroup) })
    }
}

unsafe extern "system" fn count_callback(_unit: usize, state: *mut c_void) -> i32 {
    if !state.is_null() {
        unsafe { *(state as *mut i32) += 1 };
    }
    1
}

pub unsafe fn size(group_handle: u32) -> i32 {
    let group = unsafe { from_handle(group_handle) };
    if group == 0 {
        return 0;
    }

    let mut count = 0i32;
    unsafe { enumerate(group, count_callback, u32::MAX, &mut count as *mut i32 as *mut c_void) };
    count
}

struct GroupCopyState {
    group: usize,
    count: i32,
}

unsafe extern "system" fn add_group_callback(unit: usize, state: *mut c_void) -> i32 {
    if !state.is_null() {
        let state = unsafe { &mut *(state as *mut GroupCopyState) };
        if unsafe { add_unit(state.group, unit) } {
            state.count += 1;
        }
    }
    1
}

unsafe extern "system" fn remove_group_callback(unit: usize, state: *mut c_void) -> i32 {
    if !state.is_null() {
        let state = unsafe { &mut *(state as *mut GroupCopyState) };
        if unsafe { remove_unit(state.group, unit) } {
            state.count += 1;
        }
    }
    1
}

pub unsafe fn add_group_fast(group_handle: u32, add_handle: u32) -> i32 {
    let group = unsafe { from_handle(group_handle) };
    let add = unsafe { from_handle(add_handle) };
    if group == 0 || add == 0 {
        return 0;
    }

    let mut state = GroupCopyState { group, count: 0 };
    unsafe {
        enumerate(
            add,
            add_group_callback,
            u32::MAX,
            &mut state as *mut GroupCopyState as *mut c_void,
        )
    };
    state.count
}

pub unsafe fn remove_group_fast(group_handle: u32, remove_handle: u32) -> i32 {
    let group = unsafe { from_handle(group_handle) };
    let remove = unsafe { from_handle(remove_handle) };
    if group == 0 || remove == 0 {
        return 0;
    }

    let mut state = GroupCopyState { group, count: 0 };
    unsafe {
        enumerate(
            remove,
            remove_group_callback,
            u32::MAX,
            &mut state as *mut GroupCopyState as *mut c_void,
        )
    };
    state.count
}

struct UnitAtState {
    index: i32,
    count: i32,
    result: usize,
}

unsafe extern "system" fn unit_at_callback(unit: usize, state: *mut c_void) -> i32 {
    if state.is_null() {
        return 0;
    }

    let state = unsafe { &mut *(state as *mut UnitAtState) };
    if state.count == state.index {
        state.result = unit;
        return 0;
    }

    state.count += 1;
    1
}

pub unsafe fn unit_at(group_handle: u32, index: i32) -> u32 {
    if index < 0 {
        return 0;
    }

    let group = unsafe { from_handle(group_handle) };
    if group == 0 {
        return 0;
    }

    let game_state = unsafe { game_war3::current_game_state() };
    if game_state == 0 {
        return 0;
    }

    let mut state = UnitAtState {
        index,
        count: 0,
        result: 0,
    };

    unsafe {
        enumerate(
            group,
            unit_at_callback,
            u32::MAX,
            &mut state as *mut UnitAtState as *mut c_void,
        )
    };

    if state.result == 0 {
        0
    } else {
        unsafe { game_state::create_handle(game_state, state.result, 0) }
    }
}

const _: [(); SIZE] = [(); core::mem::size_of::<CGroup>()];
