use wc3::archives;
use wc3::mapfmt::{MapInfo, TriggerStrings};
use wc3::memory;

use crate::addresses;
use crate::hooks;
use crate::logging;

use super::hooks as map_hooks;
use super::state;

pub const HEADER_MPQA: i32 = 0x1A51504D;
pub const HEADER_HM3W: i32 = 0x57334D48;

const DESTINATION_OFFSET: usize = 4;

const CONTROLLER_USER: i32 = 1;

const W3I_NAME: &str = "war3map.w3i";
const WTS_NAME: &str = "war3map.wts";

pub unsafe extern "C" fn populate_map_list(a1: *mut i32, a2: *mut i32) -> i32 {
    if !a1.is_null() {
        let destination = unsafe { memory::read_usize(a1 as usize + DESTINATION_OFFSET) };

        if destination != 0 && unsafe { memory::read_i32(destination) } == HEADER_MPQA {
            let map_path = state::current_map();

            if !write_hm3w_header(&map_path, destination) {
                logging::error(&format!(
                    "maps: failed to generate map entry for \"{map_path}\""
                ));
                return 0;
            }
        }
    }

    let tramp = hooks::trampoline(addresses::get().map_format.populate_map_list)
        .expect("populate_map_list trampoline missing");
    let original: map_hooks::PopulateMapListFn = unsafe { core::mem::transmute(tramp) };
    unsafe { original(a1, a2) }
}

fn write_hm3w_header(map_path: &str, destination: usize) -> bool {
    if map_path.is_empty() {
        return false;
    }

    let w3i = match archives::read_file_from_archive_path(map_path, W3I_NAME) {
        Ok(bytes) => bytes,
        Err(e) => {
            logging::error(&format!("maps: failed to read {W3I_NAME} from \"{map_path}\": {e}"));
            return false;
        }
    };

    let info = match MapInfo::from_bytes(&w3i) {
        Ok(info) => info,
        Err(e) => {
            logging::error(&format!("maps: failed to parse {W3I_NAME} for \"{map_path}\": {e}"));
            return false;
        }
    };

    let raw_name = info.map_name.as_deref().unwrap_or("");
    let resolved_name = resolve_map_name(map_path, raw_name);
    let name_bytes = resolved_name.as_bytes();

    let user_player_count = info
        .players
        .iter()
        .filter(|player| player.controller == CONTROLLER_USER)
        .count() as i32;

    unsafe {
        memory::write_i32(destination, HEADER_HM3W);
        memory::write_i32(destination + 4, 0);

        core::ptr::copy_nonoverlapping(
            name_bytes.as_ptr(),
            (destination + 8) as *mut u8,
            name_bytes.len(),
        );

        let after_name = destination + 8 + name_bytes.len();
        memory::write_u8(after_name, 0);
        memory::write_i32(after_name + 1, info.map_flags);
        memory::write_i32(after_name + 5, user_player_count);
    }

    true
}

fn resolve_map_name(map_path: &str, raw_name: &str) -> String {
    if !raw_name.starts_with("TRIGSTR_") {
        return raw_name.to_string();
    }

    let wts = match archives::read_file_from_archive_path(map_path, WTS_NAME) {
        Ok(bytes) => bytes,
        Err(_) => return raw_name.to_string(),
    };

    let text = String::from_utf8_lossy(&wts);

    match TriggerStrings::parse(&text) {
        Ok(strings) => strings
            .read(raw_name)
            .unwrap_or_else(|_| raw_name.to_string()),
        Err(_) => raw_name.to_string(),
    }
}
