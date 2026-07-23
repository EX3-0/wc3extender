use core::ffi::c_void;

use crate::{addresses, memory};

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct CGameWar3 {
    pub virtual_functions: usize,
    pub field_0004: usize,
    pub field_0008: i32,
    pub field_000c: i32,
    pub field_0010: i32,
    pub field_0014: i32,
    pub field_0018: i32,
    pub field_001c: i32,
}

pub type GetHashTableManagerFn = unsafe extern "thiscall" fn(game: usize) -> usize;
pub type GetGameStateFn = unsafe extern "thiscall" fn(game: usize) -> usize;
pub type GetPlayerFromIdFn = unsafe extern "thiscall" fn(game: usize, id: i32) -> usize;
pub type UpdateVariableFn = unsafe extern "C" fn(variable: *mut c_void, raw_value: i32, game_state: usize);

pub unsafe fn current() -> usize {
    unsafe { memory::read_usize(addresses::get().game_war3.current) }
}

pub unsafe fn hash_table_manager(game: usize) -> usize {
    if game == 0 {
        return 0;
    }

    let f: GetHashTableManagerFn =
        unsafe { core::mem::transmute(addresses::get().game_war3.get_hash_table_manager) };
    unsafe { f(game) }
}

pub unsafe fn game_state(game: usize) -> usize {
    if game == 0 {
        return 0;
    }

    let f: GetGameStateFn = unsafe { core::mem::transmute(addresses::get().game_war3.get_game_state) };
    unsafe { f(game) }
}

pub unsafe fn current_game_state() -> usize {
    let game = unsafe { current() };
    unsafe { game_state(game) }
}

pub unsafe fn player_from_id(game: usize, id: i32) -> usize {
    if game == 0 {
        return 0;
    }

    let f: GetPlayerFromIdFn =
        unsafe { core::mem::transmute(addresses::get().game_war3.get_player_from_id) };
    unsafe { f(game, id) }
}

pub unsafe fn update_variable<T>(game: usize, variable: *mut c_void, value: T)
where
    T: Copy,
{
    if variable.is_null() || game == 0 || core::mem::size_of::<T>() != 4 {
        return;
    }

    let raw_value = unsafe { (&value as *const T as *const i32).read_unaligned() };
    let game_state = game + 0x1c;
    let f: UpdateVariableFn = unsafe { core::mem::transmute(addresses::get().game_war3.update_variable) };
    unsafe { f(variable, raw_value, game_state) };
}
