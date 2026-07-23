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
