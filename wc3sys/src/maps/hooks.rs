use wc3::InlineHook;

use crate::addresses;

pub const LOAD_W3I: &str = "maps_load_w3i";
pub const LOAD_DOO: &str = "maps_load_doo";
pub const LOAD_MAP: &str = "maps_load_map";
pub const POPULATE_MAP_LIST: &str = "maps_populate_map_list";
pub const GET_CURRENT_EDITOR_BUILD: &str = "maps_get_current_editor_build";
pub const PARSE_WTS: &str = "maps_parse_wts";
pub const SUB_479700: &str = "maps_sub_479700";
pub const PROCESS_OBJECT_DATA: &str = "maps_process_object_data";

pub type LoadWar3mapFileFn = unsafe extern "C" fn(data: usize, a2: i32, a3: i32) -> i32;
pub type LoadMapFn = unsafe extern "C" fn(path: *const u8, a2: i32) -> i32;
pub type PopulateMapListFn = unsafe extern "C" fn(a1: *mut i32, a2: *mut i32) -> i32;
pub type GetCurrentEditorBuildFn = unsafe extern "C" fn(value: usize) -> i32;
pub type ParseWtsFn = unsafe extern "thiscall" fn(this: usize, a2: i32) -> i32;
pub type ProcessObjectDataFn =
    unsafe extern "C" fn(data: usize, write: i32, owner: usize) -> i32;
pub type Sub479700Fn =
    unsafe extern "thiscall" fn(this: usize, str1: usize, a3: i32, a4: i32, a5: i32) -> i32;

pub fn load_w3i(handler: LoadWar3mapFileFn) -> InlineHook {
    InlineHook::new(
        LOAD_W3I,
        addresses::get().map_format.load_w3i,
        handler as *const () as usize,
    )
}

pub fn load_doo(handler: LoadWar3mapFileFn) -> InlineHook {
    InlineHook::new(
        LOAD_DOO,
        addresses::get().map_format.load_doo,
        handler as *const () as usize,
    )
}

pub fn load_map(handler: LoadMapFn) -> InlineHook {
    InlineHook::new(
        LOAD_MAP,
        addresses::get().map_format.load_map,
        handler as *const () as usize,
    )
}

pub fn populate_map_list(handler: PopulateMapListFn) -> InlineHook {
    InlineHook::new(
        POPULATE_MAP_LIST,
        addresses::get().map_format.populate_map_list,
        handler as *const () as usize,
    )
}

pub fn get_current_editor_build(handler: GetCurrentEditorBuildFn) -> InlineHook {
    InlineHook::new(
        GET_CURRENT_EDITOR_BUILD,
        addresses::get().map_format.get_current_editor_build,
        handler as *const () as usize,
    )
}

pub fn parse_wts(handler: ParseWtsFn) -> InlineHook {
    InlineHook::new(
        PARSE_WTS,
        addresses::get().map_format.parse_wts,
        handler as *const () as usize,
    )
}

pub fn sub_479700(handler: Sub479700Fn) -> InlineHook {
    InlineHook::new(
        SUB_479700,
        addresses::get().map_format.sub_479700,
        handler as *const () as usize,
    )
}

pub fn process_object_data(handler: ProcessObjectDataFn) -> InlineHook {
    InlineHook::new(
        PROCESS_OBJECT_DATA,
        addresses::get().map_format.process_object_data,
        handler as *const () as usize,
    )
}
