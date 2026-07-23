use core::ffi::c_void;
use std::ffi::CString;

use crate::{engines, logging};

fn register_native(name: &str, signature: &str, func: *const c_void) {
    let c_name = CString::new(name).unwrap();
    let c_sig = CString::new(signature).unwrap();

    match engines::request_plugin_native(c_name, c_sig, func) {
        Ok(_) => crate::log_native_registration!("ce_ported::groups: queued {name} {signature}"),
        Err(e) => logging::error(&format!("ce_ported::groups: failed to queue {name}: {e}")),
    }
}

pub unsafe extern "C" fn blz_group_add_group_fast(group: u32, add: u32) -> i32 {
    unsafe { wc3::game::ce_ported::groups::add_group_fast(group, add) }
}

pub unsafe extern "C" fn blz_group_remove_group_fast(group: u32, remove: u32) -> i32 {
    unsafe { wc3::game::ce_ported::groups::remove_group_fast(group, remove) }
}

pub unsafe extern "C" fn blz_group_get_size(group: u32) -> i32 {
    unsafe { wc3::game::ce_ported::groups::size(group) }
}

pub unsafe extern "C" fn blz_group_unit_at(group: u32, index: i32) -> u32 {
    unsafe { wc3::game::ce_ported::groups::unit_at(group, index) }
}

pub unsafe extern "C" fn blz_force_has_player(force: u32, player: u32) -> i32 {
    if unsafe { wc3::game::ce_ported::forces::is_player_in_force(player, force) } {
        1
    } else {
        0
    }
}

pub fn register_custom_natives() {
    register_native("BlzGroupAddGroupFast", "(Hgroup;Hgroup;)I", blz_group_add_group_fast as *const c_void);
    register_native("BlzGroupRemoveGroupFast", "(Hgroup;Hgroup;)I", blz_group_remove_group_fast as *const c_void);
    register_native("BlzGroupGetSize", "(Hgroup;)I", blz_group_get_size as *const c_void);
    register_native("BlzGroupUnitAt", "(Hgroup;I)Hunit;", blz_group_unit_at as *const c_void);
    register_native("BlzForceHasPlayer", "(Hforce;Hplayer;)B", blz_force_has_player as *const c_void);
}
