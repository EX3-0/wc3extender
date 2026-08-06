use std::any::Any;

pub use wc3::events::{
    ConfigFinished, ConfigRebuild, ConfigStarted, MainStarted, NativeRegistration,
    War3MpqArchivesFailed, War3MpqArchivesInitialized, War3MpqArchivesInitializing,
};

pub trait Event: Any + Send + Sync + 'static {}

impl<T> Event for T where T: Any + Send + Sync + 'static {}

#[derive(Debug, Clone)]
pub struct JassFunctionCalled {
    pub name: Box<str>,
}

impl JassFunctionCalled {
    pub fn as_abi(&self) -> wc3::events::JassFunctionCalled {
        wc3::events::JassFunctionCalled {
            name_ptr: self.name.as_ptr(),
            name_len: self.name.len(),
        }
    }
}

/// A `CNetCommandSyncStoreInteger` matching Blizzard's sync-store event/command
/// pair has been delivered to this client by the engine. Emitted for every
/// such packet regardless of namespace; consumers filter on `namespace`
/// (the packet's `fileName`).
#[derive(Debug, Clone)]
pub struct SyncPacketReceived {
    pub namespace: String,
    pub prefix: String,
    pub data: String,
    /// JASS `player` handle of the client that broadcast the packet.
    pub sender: u32,
    /// Raw packet value. Namespace-defined semantics.
    pub value: i32,
}

impl SyncPacketReceived {
    pub fn as_abi(&self) -> wc3::events::SyncPacketReceived {
        wc3::events::SyncPacketReceived {
            namespace_ptr: self.namespace.as_ptr(),
            namespace_len: self.namespace.len(),
            prefix_ptr: self.prefix.as_ptr(),
            prefix_len: self.prefix.len(),
            data_ptr: self.data.as_ptr(),
            data_len: self.data.len(),
            sender: self.sender,
            value: self.value,
        }
    }
}
