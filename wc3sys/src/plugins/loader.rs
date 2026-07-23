use std::fs;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

use wc3::{LifecycleSubscription, Wc3PluginInitFn, WC3_API_VERSION, WC3_PLUGIN_ENTRYPOINT};

use super::registry::{self, LoadedPlugin};
use crate::{lifecycle::plugin_bridge, logging, paths};

pub unsafe fn load_all() {
    let dlls = find_plugin_dlls();

    if dlls.is_empty() {
        logging::info("no plugins found");
        return;
    }

    for dll in dlls {
        match unsafe { load_one(&dll) } {
            Ok(plugin) => {
                logging::info(&format!("loaded {}", dll.display()));

                let descriptor = unsafe { &*plugin.descriptor };

                register_lifecycle_callbacks(descriptor.lifecycle_callbacks, descriptor.lifecycle_callback_count);

                if let Some(on_load) = descriptor.on_plugin_loaded {
                    unsafe { on_load() };
                }

                registry::add(plugin);
            }
            Err(e) => {
                logging::error(&format!("plugin {} failed: {e}", dll.display()));
            }
        }
    }
}

fn register_lifecycle_callbacks(
    callbacks: *const LifecycleSubscription,
    count: usize,
) {
    if callbacks.is_null() {
        if count != 0 {
            logging::warn("plugin provided null lifecycle callback table with nonzero count");
        }
        return;
    }

    let callbacks = unsafe { core::slice::from_raw_parts(callbacks, count) };

    for subscription in callbacks {
        if !plugin_bridge::subscribe(subscription.event, subscription.callback) {
            logging::warn(&format!(
                "plugin subscribed to unknown lifecycle event {}",
                subscription.event
            ));
        }
    }
}

unsafe fn load_one(path: &Path) -> Result<LoadedPlugin, String> {
    let mut wide: Vec<u16> = path.as_os_str().encode_wide().collect();
    if wide.contains(&0) {
        return Err("plugin path contained a null character".to_string());
    }
    wide.push(0);

    let module = unsafe { LoadLibraryW(wide.as_ptr()) };

    if module.is_null() {
        return Err("LoadLibraryW failed".into());
    }

    let proc = unsafe { GetProcAddress(module, WC3_PLUGIN_ENTRYPOINT.as_ptr()) }
        .ok_or_else(|| "missing wc3_plugin_init export".to_string())?;

    let init_fn: Wc3PluginInitFn = unsafe { core::mem::transmute(proc) };

    let descriptor = unsafe { init_fn() };

    if descriptor.is_null() {
        return Err("plugin returned null descriptor".into());
    }

    if unsafe { (*descriptor).version } != WC3_API_VERSION {
        return Err("plugin API version mismatch".into());
    }

    Ok(LoadedPlugin { module, descriptor })
}

fn find_plugin_dlls() -> Vec<PathBuf> {
    let Some(plugins_dir) = paths::plugins_dir() else {
        return Vec::new();
    };

    if !plugins_dir.is_dir() {
        return Vec::new();
    }

    let mut dlls = Vec::new();

    let Ok(entries) = fs::read_dir(&plugins_dir) else {
        return dlls;
    };

    for entry in entries.flatten() {
        let folder = entry.path();
        if !folder.is_dir() { continue; }

        let Ok(inner) = fs::read_dir(&folder) else { continue };

        for f in inner.flatten() {
            let path = f.path();
            if !path.is_file() { continue; }

            let is_dll = path
                .extension()
                .and_then(|ext| ext.to_str())
                .map(|ext| ext.eq_ignore_ascii_case("dll"))
                .unwrap_or(false);

            if is_dll {
                dlls.push(path);
            }
        }
    }

    dlls
}
