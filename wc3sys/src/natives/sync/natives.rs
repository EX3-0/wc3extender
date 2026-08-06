//! JASS-facing thunks for the four Blz/Ce sync natives.
//!
//! We register each native twice — once under the `Blz` bucket (Blizzard's
//! own naming) and once under `Ce` (W3CE's) — pointing at the same Rust
//! implementations. That makes W3CE-authored maps run on us unchanged.
//!
//! `BlzSendSyncData` round-trips through the shared `sync::send` primitive
//! which calls `CNetCommandSyncStoreInteger::Broadcast`. The value field is
//! W3CE-encoded as `senderPlayerId + 1` for interop; consumers on the
//! receive side use the packet's native `sender` field anyway.
//!
//! `BlzGetTriggerSyncPrefix` and `BlzGetTriggerSyncData` read the currently
//! active trigger override from `crate::triggers::resolve` — populated by
//! `sync::trigger_events::fire` while a sync trigger is running.

use core::ffi::c_void;
use std::ffi::CString;

use crate::addresses;
use crate::jass::raw;
use crate::{engines, logging};

use super::trigger_events;
use super::{send, NAMESPACE_JASS_SYNC};

fn read_string(handle: u32) -> Option<String> {
    if handle == 0 {
        return None;
    }
    raw::native_string_to_str(handle as usize)
}

fn write_string(s: String) -> u32 {
    let Ok(c) = CString::new(s) else {
        return 0;
    };
    raw::make_jass_string(c.as_ptr() as *const u8) as u32
}

/// `BlzTriggerRegisterPlayerSyncEvent(trigger, player, prefix, prefixOnly) -> event`
pub unsafe extern "C" fn trigger_register_player_sync_event(
    trigger: u32,
    player: u32,
    prefix_handle: u32,
    prefix_only: u32,
) -> u32 {
    let Some(prefix) = read_string(prefix_handle) else {
        return 0;
    };

    if !trigger_events::register(trigger, player, prefix, prefix_only != 0) {
        return 0;
    }

    trigger
}

/// `BlzSendSyncData(prefix, data) -> bool`
pub unsafe extern "C" fn send_sync_data(prefix_handle: u32, data_handle: u32) -> u32 {
    let Some(prefix) = read_string(prefix_handle) else {
        return 0;
    };
    let data = read_string(data_handle).unwrap_or_default();

    // Resolve local sender for W3CE-compatible encoding in the value field.
    // The receive-side handler ignores this and uses the packet's native
    // `sender` byte, but keeping the encoding matches W3CE traffic on the
    // wire in case another implementation relies on it.
    let sender_index: i32 = unsafe {
        let addrs = addresses::get();
        let get_local: raw::GetLocalPlayerFn =
            core::mem::transmute(addrs.jass.get_local_player);
        let get_id: raw::GetPlayerIdFn =
            core::mem::transmute(addrs.jass.get_player_id);
        get_id(get_local())
    };

    if send(NAMESPACE_JASS_SYNC, &prefix, &data, sender_index + 1) {
        crate::log_native_registration!(
            "[sync] send prefix={prefix:?} data_len={}",
            data.len(),
        );
        1
    } else {
        0
    }
}

/// `BlzGetTriggerSyncPrefix() -> string`
pub unsafe extern "C" fn get_trigger_sync_prefix() -> u32 {
    let Some(prefix) = crate::triggers::resolve(|o| o.trigger_sync_prefix()) else {
        return 0;
    };
    write_string(prefix)
}

/// `BlzGetTriggerSyncData() -> string`
pub unsafe extern "C" fn get_trigger_sync_data() -> u32 {
    let Some(data) = crate::triggers::resolve(|o| o.trigger_sync_data()) else {
        return 0;
    };
    write_string(data)
}

pub fn register_custom_natives() {
    // Register each native under both the `Blz` bucket (Blizzard's naming)
    // and the `Ce` bucket (W3CE's naming). Same Rust impl behind each pair.
    let variants: [(&str, &str, *const c_void); 4] = [
        (
            "TriggerRegisterPlayerSyncEvent",
            "(Htrigger;Hplayer;SB)Hevent;",
            trigger_register_player_sync_event as *const c_void,
        ),
        (
            "SendSyncData",
            "(SS)B",
            send_sync_data as *const c_void,
        ),
        (
            "GetTriggerSyncPrefix",
            "()S",
            get_trigger_sync_prefix as *const c_void,
        ),
        (
            "GetTriggerSyncData",
            "()S",
            get_trigger_sync_data as *const c_void,
        ),
    ];

    for (base_name, sig, func) in variants {
        for prefix in ["Blz", "Ce"] {
            let full = format!("{prefix}{base_name}");
            let c_name = CString::new(full.clone()).unwrap();
            let c_sig = CString::new(sig).unwrap();

            match engines::request_plugin_native(c_name, c_sig, func) {
                Ok(_) => crate::log_native_registration!(
                    "sync: queued {full} for registration"
                ),
                Err(e) => logging::error(&format!(
                    "sync: failed to queue {full}: {e}"
                )),
            }
        }
    }
}
