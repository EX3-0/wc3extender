//! Addresses for Blizzard's cross-player sync path, ported from W3CE.
//!
//! Two symbols make up the entire sync surface:
//!
//! * `broadcast_sync_store_integer` — `CNetCommandSyncStoreInteger::Broadcast`
//!   (cdecl). Pushes a (fileName, missionKey, key, value) tuple through
//!   Blizzard's lockstep so every client eventually observes it. Source:
//!   `W3CE.Warcraft3.Net.CNetCommandSyncStoreInteger.Addresses.Broadcast`
//!   (`Module.ToModule(5079808)`).
//!
//!     C signature:
//!         void Broadcast(
//!             const char* fileName,
//!             const char* missionKey,
//!             const char* key,
//!             int*        valueObject); // 7-int scratch; payload at [6]
//!
//! * `read_sync_store_integer` — `ReadCNetCommandSyncStoreInteger` (cdecl).
//!   The engine's per-message receive callback. Source: W3CE `Sync.cs`
//!   (`Module.ToModule(5975792)`). Hook target for the sync-receive path.
//!
//!     C signature:
//!         void ReadCNetCommandSyncStoreInteger(
//!             int                              a1,
//!             CNetCommandSyncStoreInteger*     message);

address_group! {
    pub struct SyncAddrs {
        broadcast_sync_store_integer: 0x4D8300,
        read_sync_store_integer:      0x5B2EF0,
    }
}
