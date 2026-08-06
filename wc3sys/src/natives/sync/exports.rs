//! C ABI export of the sync-send primitive, for plugins that link against
//! the `wc3` crate. Plugins never call this directly; they go through
//! `wc3::sync::send` which resolves this symbol from `wc3sys.dll` at
//! runtime, exactly like every other plugin-facing wc3sys export.

use crate::c_abi::borrowed_str_from_ptr;

/// Broadcast a sync packet. Returns `false` on NUL-containing inputs or
/// when any of the three string pointers is null.
///
/// Delivery is lockstep: every client (including the caller) observes the
/// resulting `SyncPacketReceived` on the lifecycle bus.
#[unsafe(no_mangle)]
pub extern "C" fn wc3sys_sync_send(
    namespace: *const u8,
    prefix: *const u8,
    data: *const u8,
    value: i32,
) -> bool {
    let Some(namespace) = (unsafe { borrowed_str_from_ptr(namespace) }) else {
        return false;
    };
    let Some(prefix) = (unsafe { borrowed_str_from_ptr(prefix) }) else {
        return false;
    };
    let Some(data) = (unsafe { borrowed_str_from_ptr(data) }) else {
        return false;
    };

    super::send(namespace, prefix, data, value)
}
