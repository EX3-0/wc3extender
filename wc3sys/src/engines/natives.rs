use core::ffi::c_void;
use std::collections::HashMap;
use std::ffi::CString;
use std::sync::{Mutex, OnceLock};

use crate::jass::raw as jass_raw;

#[derive(Debug, Clone)]
pub struct NativeRecord {
    pub name: String,
    pub signature: String,
    pub func: usize,
}

struct PendingNative {
    name: CString,
    signature: CString,
    func: *const c_void,
}

unsafe impl Send for PendingNative {}

static NATIVES: OnceLock<Mutex<HashMap<String, NativeRecord>>> = OnceLock::new();

/// Plugin-supplied natives, kept for the lifetime of the process.
///
/// The game destroys and recreates JASS subsystem 5 on every map load
/// (`sub_8CC030` -> `RegisterNatives` inside `LoadAndParseMap`), which wipes
/// every registered native. Our entries therefore have to be re-registered on
/// each pass, so this list is never drained.
static PLUGIN_NATIVES: Mutex<Vec<PendingNative>> = Mutex::new(Vec::new());

fn map() -> &'static Mutex<HashMap<String, NativeRecord>> {
    NATIVES.get_or_init(|| Mutex::new(HashMap::new()))
}

pub fn init() {
    let _ = map();
}

pub fn observe_registered(name: &str, signature: &str, func: *const c_void) {
    map().lock().unwrap().insert(
        name.to_owned(),
        NativeRecord {
            name: name.to_owned(),
            signature: signature.to_owned(),
            func: func as usize,
        },
    );
}

pub fn request_plugin_native(
    name: CString,
    signature: CString,
    func: *const c_void,
) -> Result<(), String> {
    if func.is_null() {
        return Err("null function".to_string());
    }

    PLUGIN_NATIVES.lock().unwrap().push(PendingNative {
        name,
        signature,
        func,
    });

    Ok(())
}

/// Re-register every plugin native into the current JASS native table.
///
/// Called from the `NativeRegistration` lifecycle event, which fires right
/// after the game's own `RegisterNatives` batch. The table is fresh at that
/// point, so we must push our full set again rather than a pending delta:
/// anything missing here fails to bind when `common.j` is compiled, and an
/// unbound `native` declaration kills the whole compile unit (common.j +
/// blizzard.j + war3map.j), so *every* map fails to load.
pub fn flush_pending() {
    let queue = PLUGIN_NATIVES.lock().unwrap();

    for n in queue.iter() {
        let ret = jass_raw::register_native(&n.name, &n.signature, n.func);

        crate::log_native_registration!(
            "registered plugin native {} {} ret={ret}",
            n.name.to_string_lossy(),
            n.signature.to_string_lossy()
        );
    }

    crate::log_native_registration!("re-registered {} plugin natives", queue.len());
}

#[allow(dead_code)]
pub fn contains(name: &str) -> bool {
    map().lock().unwrap().contains_key(name)
}

#[allow(dead_code)]
pub fn get(name: &str) -> Option<NativeRecord> {
    map().lock().unwrap().get(name).cloned()
}

pub fn snapshot() -> Vec<NativeRecord> {
    map().lock().unwrap().values().cloned().collect()
}
