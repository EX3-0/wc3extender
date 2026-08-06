use core::ffi::c_void;

pub type LifecycleEventKind = u8;

pub const LIFECYCLE_CONFIG_STARTED: LifecycleEventKind = 1;
pub const LIFECYCLE_CONFIG_REBUILD: LifecycleEventKind = 2;
pub const LIFECYCLE_CONFIG_FINISHED: LifecycleEventKind = 3;
pub const LIFECYCLE_MAIN_STARTED: LifecycleEventKind = 4;
pub const LIFECYCLE_JASS_FUNCTION_CALLED: LifecycleEventKind = 5;
pub const LIFECYCLE_NATIVE_REGISTRATION: LifecycleEventKind = 6;
pub const LIFECYCLE_WAR3_MPQ_ARCHIVES_INITIALIZING: LifecycleEventKind = 7;
pub const LIFECYCLE_WAR3_MPQ_ARCHIVES_INITIALIZED: LifecycleEventKind = 8;
pub const LIFECYCLE_WAR3_MPQ_ARCHIVES_FAILED: LifecycleEventKind = 9;
pub const LIFECYCLE_SYNC_PACKET_RECEIVED: LifecycleEventKind = 10;

pub type LifecycleCallbackFn = unsafe extern "C" fn(
    kind: LifecycleEventKind,
    data: *const c_void,
);

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ConfigStarted {
    pub reload: bool,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ConfigRebuild {
    pub reload: bool,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ConfigFinished {
    pub reload: bool,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct MainStarted;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct JassFunctionCalled {
    pub name_ptr: *const u8,
    pub name_len: usize,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct NativeRegistration;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct War3MpqArchivesInitializing;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct War3MpqArchivesInitialized;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct War3MpqArchivesFailed;

/// A `CNetCommandSyncStoreInteger` matching Blizzard's sync-store event/command
/// pair has been delivered to this client by the engine. Emitted for every
/// such packet regardless of namespace; consumers filter on `namespace`
/// (the packet's `fileName` — WC3's wire term for the sync channel).
///
/// The `value` field carries the packet's raw integer payload. Its meaning is
/// namespace-defined: for `w3ce::Sync` it's `senderPlayerId + 1` (W3CE
/// convention, redundant with `sender`); for `w3ce::Frame` it's the frame id;
/// for other namespaces it's whatever that channel agreed on.
///
/// Strings are borrowed slices for the lifetime of the dispatch; plugins
/// must copy anything they need to retain.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct SyncPacketReceived {
    pub namespace_ptr: *const u8,
    pub namespace_len: usize,
    pub prefix_ptr: *const u8,
    pub prefix_len: usize,
    pub data_ptr: *const u8,
    pub data_len: usize,
    /// JASS `player` handle of the client that broadcast the packet,
    /// resolved from the packet's native `Sender` byte via `Player(index)`.
    pub sender: u32,
    /// Raw packet value. Interpretation depends on `namespace`.
    pub value: i32,
}
