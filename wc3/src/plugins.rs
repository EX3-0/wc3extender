#[doc(hidden)]
#[macro_export]
macro_rules! __wc3_lifecycle_subscription {
    (on_config_started, $callback:path) => {
        $crate::LifecycleSubscription {
            event: $crate::LIFECYCLE_CONFIG_STARTED,
            callback: {
                unsafe extern "C" fn trampoline(
                    _kind: $crate::LifecycleEventKind,
                    data: *const core::ffi::c_void,
                ) {
                    let event = unsafe { &*(data as *const $crate::events::ConfigStarted) };
                    $callback(event.reload);
                }

                trampoline
            },
        }
    };

    (on_config_rebuild, $callback:path) => {
        $crate::LifecycleSubscription {
            event: $crate::LIFECYCLE_CONFIG_REBUILD,
            callback: {
                unsafe extern "C" fn trampoline(
                    _kind: $crate::LifecycleEventKind,
                    data: *const core::ffi::c_void,
                ) {
                    let event = unsafe { &*(data as *const $crate::events::ConfigRebuild) };
                    $callback(event.reload);
                }

                trampoline
            },
        }
    };

    (on_config_finished, $callback:path) => {
        $crate::LifecycleSubscription {
            event: $crate::LIFECYCLE_CONFIG_FINISHED,
            callback: {
                unsafe extern "C" fn trampoline(
                    _kind: $crate::LifecycleEventKind,
                    data: *const core::ffi::c_void,
                ) {
                    let event = unsafe { &*(data as *const $crate::events::ConfigFinished) };
                    $callback(event.reload);
                }

                trampoline
            },
        }
    };

    (on_main_started, $callback:path) => {
        $crate::LifecycleSubscription {
            event: $crate::LIFECYCLE_MAIN_STARTED,
            callback: {
                unsafe extern "C" fn trampoline(
                    _kind: $crate::LifecycleEventKind,
                    _data: *const core::ffi::c_void,
                ) {
                    $callback();
                }

                trampoline
            },
        }
    };

    (on_jass_function_called, $callback:path) => {
        $crate::LifecycleSubscription {
            event: $crate::LIFECYCLE_JASS_FUNCTION_CALLED,
            callback: {
                unsafe extern "C" fn trampoline(
                    _kind: $crate::LifecycleEventKind,
                    data: *const core::ffi::c_void,
                ) {
                    let event = unsafe { &*(data as *const $crate::events::JassFunctionCalled) };
                    let name = if event.name_ptr.is_null() {
                        ""
                    } else {
                        let bytes = unsafe {
                            core::slice::from_raw_parts(event.name_ptr, event.name_len)
                        };
                        core::str::from_utf8(bytes).unwrap_or("")
                    };

                    $callback(name);
                }

                trampoline
            },
        }
    };

    (on_native_registration, $callback:path) => {
        $crate::LifecycleSubscription {
            event: $crate::LIFECYCLE_NATIVE_REGISTRATION,
            callback: {
                unsafe extern "C" fn trampoline(
                    _kind: $crate::LifecycleEventKind,
                    _data: *const core::ffi::c_void,
                ) {
                    $callback();
                }

                trampoline
            },
        }
    };

    (on_war3_mpq_archives_initializing, $callback:path) => {
        $crate::LifecycleSubscription {
            event: $crate::LIFECYCLE_WAR3_MPQ_ARCHIVES_INITIALIZING,
            callback: {
                unsafe extern "C" fn trampoline(
                    _kind: $crate::LifecycleEventKind,
                    _data: *const core::ffi::c_void,
                ) {
                    $callback();
                }

                trampoline
            },
        }
    };

    (on_war3_mpq_archives_initialized, $callback:path) => {
        $crate::LifecycleSubscription {
            event: $crate::LIFECYCLE_WAR3_MPQ_ARCHIVES_INITIALIZED,
            callback: {
                unsafe extern "C" fn trampoline(
                    _kind: $crate::LifecycleEventKind,
                    _data: *const core::ffi::c_void,
                ) {
                    $callback();
                }

                trampoline
            },
        }
    };

    (on_war3_mpq_archives_failed, $callback:path) => {
        $crate::LifecycleSubscription {
            event: $crate::LIFECYCLE_WAR3_MPQ_ARCHIVES_FAILED,
            callback: {
                unsafe extern "C" fn trampoline(
                    _kind: $crate::LifecycleEventKind,
                    _data: *const core::ffi::c_void,
                ) {
                    $callback();
                }

                trampoline
            },
        }
    };

    (on_sync_packet_received, $callback:path) => {
        $crate::LifecycleSubscription {
            event: $crate::LIFECYCLE_SYNC_PACKET_RECEIVED,
            callback: {
                unsafe extern "C" fn trampoline(
                    _kind: $crate::LifecycleEventKind,
                    data: *const core::ffi::c_void,
                ) {
                    let event = unsafe { &*(data as *const $crate::events::SyncPacketReceived) };
                    let namespace = if event.namespace_ptr.is_null() {
                        ""
                    } else {
                        let bytes = unsafe {
                            core::slice::from_raw_parts(event.namespace_ptr, event.namespace_len)
                        };
                        core::str::from_utf8(bytes).unwrap_or("")
                    };
                    let prefix = if event.prefix_ptr.is_null() {
                        ""
                    } else {
                        let bytes = unsafe {
                            core::slice::from_raw_parts(event.prefix_ptr, event.prefix_len)
                        };
                        core::str::from_utf8(bytes).unwrap_or("")
                    };
                    let data_str = if event.data_ptr.is_null() {
                        ""
                    } else {
                        let bytes = unsafe {
                            core::slice::from_raw_parts(event.data_ptr, event.data_len)
                        };
                        core::str::from_utf8(bytes).unwrap_or("")
                    };

                    $callback(namespace, prefix, data_str, event.sender, event.value);
                }

                trampoline
            },
        }
    };

    ($unknown:ident, $callback:path) => {
        compile_error!(concat!(
            "unknown WC3 lifecycle callback: ",
            stringify!($unknown)
        ))
    };
}

#[macro_export]
macro_rules! wc3_plugin {
    (
        name: $name:literal,
        on_load: $on_load:path
        $(, $($rest:tt)*)?
    ) => {
        static PLUGIN_NAME: &[u8] = concat!($name, "\0").as_bytes();

        static LIFECYCLE_CALLBACKS: &[$crate::LifecycleSubscription] =
            $crate::__wc3_lifecycle_entries!($($($rest)*)?);

        static PLUGIN: $crate::Wc3Plugin = $crate::Wc3Plugin {
            version: $crate::WC3_API_VERSION,
            name: PLUGIN_NAME.as_ptr(),
            on_plugin_loaded: Some($on_load),
            lifecycle_callbacks: LIFECYCLE_CALLBACKS.as_ptr(),
            lifecycle_callback_count: LIFECYCLE_CALLBACKS.len(),
            reserved: [0; 6],
        };

        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn wc3_plugin_init() -> *const $crate::Wc3Plugin {
            &PLUGIN
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __wc3_lifecycle_entries {
    () => {
        &[]
    };
    ($($event:ident: $callback:path),* $(,)?) => {
        &[
            $($crate::__wc3_lifecycle_subscription!($event, $callback)),*
        ]
    };
}
