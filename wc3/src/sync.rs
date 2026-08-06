//! Plugin-facing wrapper around `wc3sys`'s sync-send primitive.
//!
//! Plugins call [`send`] to broadcast a sync packet on the lockstep channel;
//! every client (including the caller) will observe a matching
//! `SyncPacketReceived` on the lifecycle bus.
//!
//! The three string arguments must not contain interior NULs. Namespace
//! convention: `plugin_name::Category` (e.g. `dm::Http`). The prefix is
//! caller-defined and gets matched against JASS-side trigger
//! registrations (`BlzTriggerRegisterPlayerSyncEvent`).

use std::ffi::CString;

use crate::sys::wc3sys_sync_send;

/// Broadcast a sync packet. Returns `false` on NUL-containing inputs or
/// when wc3sys hasn't finished initializing the sync transport.
///
/// Every client — including this one — will observe the resulting
/// packet on the lifecycle bus on the same lockstep tick.
pub fn send(namespace: &str, prefix: &str, data: &str, value: i32) -> bool {
    let Ok(c_namespace) = CString::new(namespace) else {
        return false;
    };
    let Ok(c_prefix) = CString::new(prefix) else {
        return false;
    };
    let Ok(c_data) = CString::new(data) else {
        return false;
    };

    wc3sys_sync_send()(
        c_namespace.as_ptr() as *const u8,
        c_prefix.as_ptr() as *const u8,
        c_data.as_ptr() as *const u8,
        value,
    )
}
