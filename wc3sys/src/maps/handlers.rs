use core::ffi::CStr;

use wc3::game::data_store::DataStore;
use wc3::mapfmt::{MapDoodads, MapInfo, MapInfoFormatVersion};

use crate::addresses;
use crate::hooks;
use crate::logging;

use super::hooks as map_hooks;
use super::state;

pub unsafe extern "C" fn load_w3i(data: usize, a2: i32, a3: i32) -> i32 {
    if let Some(store) = unsafe { DataStore::from_raw(data) } {
        match MapInfo::from_bytes(&unsafe { store.bytes() }) {
            Ok(mut info) => {
                state::set_current_editor_version(info.editor_version);

                let mut required = Vec::new();
                collect_trigger_string_ids(&info, &mut required);
                state::set_required_trigger_string_ids(required);
                state::set_shallow_wts(true);

                if info.format_version > MapInfoFormatVersion::TFT {
                    state::set_current_format_version(info.format_version);
                    info.format_version = MapInfoFormatVersion::TFT;

                    match info.to_bytes() {
                        Ok(downgraded) => unsafe { store.replace(&downgraded) },
                        Err(e) => logging::error(&format!("maps: w3i downgrade failed: {e}")),
                    }
                }
            }
            Err(e) => logging::error(&format!("maps: failed to parse war3map.w3i: {e}")),
        }
    }

    let tramp = hooks::trampoline(addresses::get().map_format.load_w3i)
        .expect("load_w3i trampoline missing");
    let original: map_hooks::LoadWar3mapFileFn = unsafe { core::mem::transmute(tramp) };
    unsafe { original(data, a2, a3) }
}

pub unsafe extern "C" fn load_doo(data: usize, a2: i32, a3: i32) -> i32 {
    if let Some(store) = unsafe { DataStore::from_raw(data) } {
        match MapDoodads::from_bytes(&unsafe { store.bytes() }) {
            Ok(mut doodads) => {
                if doodads.use_new_format {
                    doodads.use_new_format = false;

                    match doodads.to_bytes() {
                        Ok(downgraded) => unsafe { store.replace(&downgraded) },
                        Err(e) => logging::error(&format!("maps: doo downgrade failed: {e}")),
                    }
                }
            }
            Err(e) => logging::error(&format!("maps: failed to parse war3map.doo: {e}")),
        }
    }

    let tramp = hooks::trampoline(addresses::get().map_format.load_doo)
        .expect("load_doo trampoline missing");
    let original: map_hooks::LoadWar3mapFileFn = unsafe { core::mem::transmute(tramp) };
    unsafe { original(data, a2, a3) }
}

pub unsafe extern "C" fn load_map(path: *const u8, a2: i32) -> i32 {
    if !path.is_null() {
        if let Ok(s) = unsafe { CStr::from_ptr(path as *const i8) }.to_str() {
            state::set_current_map(s);
        }
    }

    let tramp = hooks::trampoline(addresses::get().map_format.load_map)
        .expect("load_map trampoline missing");
    let original: map_hooks::LoadMapFn = unsafe { core::mem::transmute(tramp) };
    unsafe { original(path, a2) }
}

pub unsafe extern "C" fn get_current_editor_build(_value: usize) -> i32 {
    state::current_editor_version()
}

fn collect_trigger_string_ids(info: &MapInfo, out: &mut Vec<u32>) {
    let mut consider = |value: &Option<String>| {
        if let Some(text) = value {
            if let Some(id) = parse_trigstr_id(text) {
                out.push(id);
            }
        }
    };

    consider(&info.map_name);
    consider(&info.map_description);
    consider(&info.recommended_players);
    consider(&info.map_author);
    consider(&info.loading_screen_title);
    consider(&info.loading_screen_text);
    consider(&info.loading_screen_subtitle);

    for force in &info.forces {
        if let Some(id) = parse_trigstr_id(&force.name) {
            out.push(id);
        }
    }

    for player in &info.players {
        if let Some(id) = parse_trigstr_id(&player.name) {
            out.push(id);
        }
    }
}

fn parse_trigstr_id(value: &str) -> Option<u32> {
    value
        .strip_prefix("TRIGSTR_")
        .and_then(|rest| rest.parse::<u32>().ok())
}
