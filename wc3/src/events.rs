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
