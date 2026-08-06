//! Receive-side hook for `ReadCNetCommandSyncStoreInteger`.
//!
//! Blizzard delivers every synced-store-integer command to this function on
//! every client (including the sender). We observe every packet matching
//! Blizzard's sync-store event/command pair and emit a `SyncPacketReceived`
//! on the lifecycle bus. We deliberately do not filter by namespace here —
//! that's the consumer's job. This keeps the sync module a pure transport
//! and lets any module subscribe to whichever wire namespaces it cares
//! about (`w3ce::Sync`, `w3ce::Frame`, extender-defined, …).
//!
//! Struct layout of `CNetCommandSyncStoreInteger`, cross-referenced from
//! `W3CE.Warcraft3.Net.CNetCommandSyncStoreInteger`:
//!
//!     0x000  IntPtr  VirtualFunctions
//!     0x004  IntPtr  field4
//!     0x008  int     EventId          <-- filter on 655467
//!     0x00C  IntPtr  fieldC
//!     0x010  IntPtr  field10
//!     0x014  byte    CommandId        <-- filter on 107
//!     0x015  byte    Sender           <-- player index who broadcast
//!     0x018  char    fileName[256]    <-- packet namespace
//!     0x118  char    missionKey[256]  <-- prefix
//!     0x218  char    key[256]         <-- data
//!     0x318  IntPtr  DataStore
//!     ... six 4-byte fields ...
//!     0x330  int     Value            <-- namespace-defined int payload

use core::ffi::{c_void, CStr};

use wc3::InlineHook;

use crate::addresses;
use crate::engines;
use crate::hooks as hook_manager;
use crate::jass::raw;
use crate::lifecycle::{self, events::SyncPacketReceived};
use crate::logging;

type ReadSyncStoreIntegerFn = unsafe extern "C" fn(i32, *mut c_void);

const OFF_EVENT_ID:    usize = 0x008;
const OFF_COMMAND_ID:  usize = 0x014;
const OFF_SENDER:      usize = 0x015;
const OFF_FILE_NAME:   usize = 0x018;
const OFF_MISSION_KEY: usize = 0x118;
const OFF_KEY:         usize = 0x218;
const OFF_VALUE:       usize = 0x330;

const SYNC_EVENT_ID:   i32 = 655467;
const SYNC_COMMAND_ID: u8  = 107;

unsafe fn read_cstr_at(base: usize, offset: usize) -> Option<String> {
    let ptr = (base + offset) as *const i8;
    unsafe { CStr::from_ptr(ptr) }.to_str().ok().map(|s| s.to_owned())
}

unsafe extern "C" fn read_sync_store_integer_hook(a1: i32, message: *mut c_void) {
    // Always let the engine finish its own parsing first — we only observe.
    let tramp = hook_manager::trampoline(addresses::get().sync.read_sync_store_integer)
        .expect("ReadCNetCommandSyncStoreInteger trampoline missing");
    let original: ReadSyncStoreIntegerFn = unsafe { core::mem::transmute(tramp) };
    unsafe { original(a1, message) };

    if message.is_null() {
        return;
    }
    let base = message as usize;

    let event_id   = ((base + OFF_EVENT_ID)   as *const i32).read_unaligned_via();
    let command_id = ((base + OFF_COMMAND_ID) as *const u8 ).read_unaligned_via();
    if event_id != SYNC_EVENT_ID || command_id != SYNC_COMMAND_ID {
        return;
    }

    let Some(namespace) = (unsafe { read_cstr_at(base, OFF_FILE_NAME) }) else {
        return;
    };
    let prefix = unsafe { read_cstr_at(base, OFF_MISSION_KEY) }.unwrap_or_default();
    let data   = unsafe { read_cstr_at(base, OFF_KEY) }.unwrap_or_default();
    let value  = ((base + OFF_VALUE)  as *const i32).read_unaligned_via();
    let sender_byte = ((base + OFF_SENDER) as *const u8).read_unaligned_via();

    // Blizzard's engine populates Sender natively regardless of namespace;
    // this is more reliable than decoding it out of `value` (which is a
    // namespace-defined field). Clamp defensively before resolving.
    let sender_index = (sender_byte as u32).min(27);
    let player_fn: raw::PlayerFn =
        unsafe { core::mem::transmute(addresses::get().jass.player) };
    let sender = unsafe { player_fn(sender_index) };

    crate::log_native_registration!(
        "[sync] recv ns={namespace:?} prefix={prefix:?} data_len={} sender_idx={sender_index} value={value}",
        data.len(),
    );

    // Plugin lifecycle callbacks are the only path into map-visible code that
    // the engine does not dispatch itself. Trigger-based consumers are fine:
    // triggers::emit -> TriggerExecute -> the action's minted code handle ->
    // invoke_code_by_id -> invoke_code_handler -> enter_jass_instance_index.
    // A plugin callback skips all of that, so CURRENT is never set and any
    // string-taking native it calls marshals against a remembered index that
    // is stale by definition on this path.
    //
    // Establish it here instead of leaving it to a fallback: take the index the
    // VM currently reports and keep it only if the engine still resolves it to
    // a live instance.
    let _instance_guard = live_jass_instance().map(engines::enter_jass_instance_index);

    lifecycle::emit(SyncPacketReceived {
        namespace,
        prefix,
        data,
        sender,
        value,
    });
}

// Small helper so the hook body reads naturally. `read_unaligned` on a raw
// pointer requires the pointer to be typed; this trait keeps the call site
// tidy without adding a full utility module for one line.
trait ReadUnalignedVia<T> { fn read_unaligned_via(self) -> T; }
impl<T: Copy> ReadUnalignedVia<T> for *const T {
    #[inline] fn read_unaligned_via(self) -> T { unsafe { self.read_unaligned() } }
}

/// The instance index the JASS VM currently reports as active, or `None` when
/// there isn't a live one.
///
/// `[vm+8]` is the slot `invoke_code_handler` writes the executing instance
/// index into (saving and restoring the engine's own value), so it is the
/// engine's notion of "current instance". `jass_instance_from_index` is the
/// engine's own validity check: it returns null for an index that no longer
/// maps to an instance. Anything that fails either test is not usable, and
/// reporting `None` is the whole point -- a stale index resolves far enough to
/// mint a string arg into a dead heap and fault later inside the exe.
fn live_jass_instance() -> Option<u32> {
    let vm_global = addresses::get().jass.jass_vm_global;
    let vm = unsafe { (vm_global as *const usize).read_unaligned() };
    if vm == 0 {
        return None;
    }

    let index = unsafe { ((vm + 8) as *const u32).read_unaligned() };
    unsafe { raw::jass_instance_from_index(index) }.map(|_| index)
}

pub fn install() -> crate::error::Result<()> {
    let addr = addresses::get().sync.read_sync_store_integer;
    hook_manager::install(InlineHook::new(
        "sync_read_cnet_command_sync_store_integer",
        addr,
        read_sync_store_integer_hook as *const () as usize,
    ))?;
    logging::info("natives::sync: receive hook installed");
    Ok(())
}
