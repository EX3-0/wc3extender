use core::ffi::c_void;

use wc3::events::{
    LifecycleCallbackFn, LIFECYCLE_CONFIG_FINISHED, LIFECYCLE_CONFIG_REBUILD,
    LIFECYCLE_CONFIG_STARTED, LIFECYCLE_JASS_FUNCTION_CALLED, LIFECYCLE_MAIN_STARTED,
    LIFECYCLE_NATIVE_REGISTRATION, LIFECYCLE_SYNC_PACKET_RECEIVED,
    LIFECYCLE_WAR3_MPQ_ARCHIVES_FAILED, LIFECYCLE_WAR3_MPQ_ARCHIVES_INITIALIZED,
    LIFECYCLE_WAR3_MPQ_ARCHIVES_INITIALIZING,
};

use super::{
    ConfigFinished, ConfigRebuild, ConfigStarted, JassFunctionCalled, MainStarted,
    NativeRegistration, SyncPacketReceived, War3MpqArchivesFailed,
    War3MpqArchivesInitialized, War3MpqArchivesInitializing,
};

pub fn subscribe(event: u8, callback: LifecycleCallbackFn) -> bool {
    match event {
        LIFECYCLE_CONFIG_STARTED => on_config_started(callback),
        LIFECYCLE_CONFIG_REBUILD => on_config_rebuild(callback),
        LIFECYCLE_CONFIG_FINISHED => on_config_finished(callback),
        LIFECYCLE_MAIN_STARTED => on_main_started(callback),
        LIFECYCLE_JASS_FUNCTION_CALLED => on_jass_function_called(callback),
        LIFECYCLE_NATIVE_REGISTRATION => on_native_registration(callback),
        LIFECYCLE_WAR3_MPQ_ARCHIVES_INITIALIZING => {
            on_war3_mpq_archives_initializing(callback)
        }
        LIFECYCLE_WAR3_MPQ_ARCHIVES_INITIALIZED => {
            on_war3_mpq_archives_initialized(callback)
        }
        LIFECYCLE_WAR3_MPQ_ARCHIVES_FAILED => on_war3_mpq_archives_failed(callback),
        LIFECYCLE_SYNC_PACKET_RECEIVED => on_sync_packet_received(callback),
        _ => return false,
    }

    true
}

fn emit<T>(kind: u8, event: &T, callback: LifecycleCallbackFn) {
    unsafe {
        callback(kind, event as *const T as *const c_void);
    }
}

fn emit_unit(kind: u8, callback: LifecycleCallbackFn) {
    unsafe {
        callback(kind, core::ptr::null());
    }
}

fn on_config_started(callback: LifecycleCallbackFn) {
    super::on(move |event: &ConfigStarted| {
        emit(LIFECYCLE_CONFIG_STARTED, event, callback);
    });
}

fn on_config_rebuild(callback: LifecycleCallbackFn) {
    super::on(move |event: &ConfigRebuild| {
        emit(LIFECYCLE_CONFIG_REBUILD, event, callback);
    });
}

fn on_config_finished(callback: LifecycleCallbackFn) {
    super::on(move |event: &ConfigFinished| {
        emit(LIFECYCLE_CONFIG_FINISHED, event, callback);
    });
}

fn on_main_started(callback: LifecycleCallbackFn) {
    super::on(move |_: &MainStarted| {
        emit_unit(LIFECYCLE_MAIN_STARTED, callback);
    });
}

fn on_jass_function_called(callback: LifecycleCallbackFn) {
    super::on(move |event: &JassFunctionCalled| {
        let event = event.as_abi();
        emit(LIFECYCLE_JASS_FUNCTION_CALLED, &event, callback);
    });
}

fn on_native_registration(callback: LifecycleCallbackFn) {
    super::on(move |_: &NativeRegistration| {
        emit_unit(LIFECYCLE_NATIVE_REGISTRATION, callback);
    });
}

fn on_war3_mpq_archives_initializing(callback: LifecycleCallbackFn) {
    super::on(move |_: &War3MpqArchivesInitializing| {
        emit_unit(LIFECYCLE_WAR3_MPQ_ARCHIVES_INITIALIZING, callback);
    });
}

fn on_war3_mpq_archives_initialized(callback: LifecycleCallbackFn) {
    super::on(move |_: &War3MpqArchivesInitialized| {
        emit_unit(LIFECYCLE_WAR3_MPQ_ARCHIVES_INITIALIZED, callback);
    });
}

fn on_war3_mpq_archives_failed(callback: LifecycleCallbackFn) {
    super::on(move |_: &War3MpqArchivesFailed| {
        emit_unit(LIFECYCLE_WAR3_MPQ_ARCHIVES_FAILED, callback);
    });
}

fn on_sync_packet_received(callback: LifecycleCallbackFn) {
    super::on(move |event: &SyncPacketReceived| {
        let event = event.as_abi();
        emit(LIFECYCLE_SYNC_PACKET_RECEIVED, &event, callback);
    });
}
