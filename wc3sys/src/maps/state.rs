use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::{Mutex, OnceLock};

use wc3::mapfmt::MapInfoFormatVersion;

struct MapCompatState {
    current_map: String,
    current_format_version: MapInfoFormatVersion,
    required_trigger_string_ids: Vec<u32>,
}

impl Default for MapCompatState {
    fn default() -> Self {
        Self {
            current_map: String::new(),
            current_format_version: MapInfoFormatVersion::TFT,
            required_trigger_string_ids: Vec::new(),
        }
    }
}

static STATE: OnceLock<Mutex<MapCompatState>> = OnceLock::new();
static CURRENT_EDITOR_VERSION: AtomicI32 = AtomicI32::new(0);
static SKIP_WTS: AtomicBool = AtomicBool::new(false);
static SHALLOW_WTS: AtomicBool = AtomicBool::new(false);

fn state() -> &'static Mutex<MapCompatState> {
    STATE.get_or_init(|| Mutex::new(MapCompatState::default()))
}

pub fn set_current_map(path: &str) {
    state().lock().unwrap().current_map = path.to_string();
}

pub fn current_map() -> String {
    state().lock().unwrap().current_map.clone()
}

pub fn set_current_format_version(version: MapInfoFormatVersion) {
    state().lock().unwrap().current_format_version = version;
}

pub fn current_format_version() -> MapInfoFormatVersion {
    state().lock().unwrap().current_format_version
}

pub fn set_current_editor_version(version: i32) {
    CURRENT_EDITOR_VERSION.store(version, Ordering::Relaxed);
}

pub fn current_editor_version() -> i32 {
    CURRENT_EDITOR_VERSION.load(Ordering::Relaxed)
}

pub fn set_required_trigger_string_ids(ids: Vec<u32>) {
    state().lock().unwrap().required_trigger_string_ids = ids;
}

pub fn take_required_trigger_string_ids() -> Vec<u32> {
    std::mem::take(&mut state().lock().unwrap().required_trigger_string_ids)
}

pub fn set_skip_wts(value: bool) {
    SKIP_WTS.store(value, Ordering::Relaxed);
}

pub fn skip_wts() -> bool {
    SKIP_WTS.load(Ordering::Relaxed)
}

pub fn set_shallow_wts(value: bool) {
    SHALLOW_WTS.store(value, Ordering::Relaxed);
}

pub fn shallow_wts() -> bool {
    SHALLOW_WTS.load(Ordering::Relaxed)
}
