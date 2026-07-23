use crate::addresses;

pub type IsPlayerInForceFn = unsafe extern "C" fn(player: u32, force: u32) -> i32;

pub unsafe fn is_player_in_force(player: u32, force: u32) -> bool {
    if player == 0 || force == 0 {
        return false;
    }

    let f: IsPlayerInForceFn = unsafe { core::mem::transmute(addresses::get().forces.is_player_in_force) };
    unsafe { f(player, force) != 0 }
}
