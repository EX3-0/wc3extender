//! `BlzSendSyncData` / `BlzTriggerRegisterPlayerSyncEvent` family, plus the
//! shared sync transport that other modules subscribe to.
//!
//! Ported from W3CE `Sync` (`W3CE.Natives.Ce.Sync`). We register the four
//! JASS natives under both `Blz` (Blizzard's prefix) and `Ce` (W3CE's), so
//! W3CE-authored maps run on us unchanged.
//!
//! Send goes through `CNetCommandSyncStoreInteger::Broadcast`. Receive
//! observes `ReadCNetCommandSyncStoreInteger` and emits `SyncPacketReceived`
//! on the lifecycle bus. Consumers subscribe by namespace: `trigger_events`
//! here handles `NAMESPACE_JASS_SYNC`, `natives/frames/sync.rs` handles
//! `w3ce::Frame`, and so on.
//!
//! Plugins reach this via `wc3::sync::send`, which resolves the
//! `wc3sys_sync_send` C export defined in `exports.rs`.

use std::ffi::CString;

use crate::addresses;
use crate::logging;

pub mod exports;
pub mod hooks;
pub mod natives;
pub mod trigger_events;

/// Wire namespace for the JASS sync API. W3CE-compatible; hosts running
/// W3CE will accept our packets and vice versa.
pub const NAMESPACE_JASS_SYNC: &str = "w3ce::Sync";

// `CNetCommandSyncStoreInteger::Broadcast(fileName, missionKey, key, valueObject)`.
// `valueObject` is a 7-int scratch buffer; the payload sits at index 6.
type BroadcastFn = unsafe extern "C" fn(*const i8, *const i8, *const i8, *mut i32);

/// Broadcast a sync packet to every client. Returns `false` if any of the
/// strings contain interior NULs (they can't survive the C ABI).
///
/// Every client — including this one — will observe the resulting
/// `SyncPacketReceived` on the lifecycle bus.
pub fn send(namespace: &str, prefix: &str, data: &str, value: i32) -> bool {
    let Ok(c_namespace) = CString::new(namespace) else {
        logging::warn(&format!("[sync] send: namespace contains NUL: {namespace:?}"));
        return false;
    };
    let Ok(c_prefix) = CString::new(prefix) else {
        logging::warn(&format!("[sync] send: prefix contains NUL: {prefix:?}"));
        return false;
    };
    let Ok(c_data) = CString::new(data) else {
        logging::warn(&format!("[sync] send: data contains NUL: {data:?}"));
        return false;
    };

    let mut scratch: [i32; 7] = [0; 7];
    scratch[6] = value;

    let broadcast: BroadcastFn = unsafe {
        core::mem::transmute(addresses::get().sync.broadcast_sync_store_integer)
    };
    unsafe {
        broadcast(
            c_namespace.as_ptr(),
            c_prefix.as_ptr(),
            c_data.as_ptr(),
            scratch.as_mut_ptr(),
        );
    }
    true
}

pub fn init() -> crate::error::Result<()> {
    trigger_events::init();
    natives::register_custom_natives();
    hooks::install()?;
    Ok(())
}
