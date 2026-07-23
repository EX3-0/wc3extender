//! Pure frame query/mutation logic ported out of the wc3sys `ce_ported/frames.rs`
//! godfile. Everything here needs only an engine base address plus a frame
//! pointer: struct-field reads/writes, `FrameType` matching, origin-frame
//! traversal, layout resolution, and mouse-coordinate math.
//!
//! The wc3sys natives are thin `extern "C"` wrappers that marshal JASS args and
//! delegate here. Nothing in this module touches JASS, hooks, events, or native
//! registration.

#![allow(dead_code)]

use core::ffi::c_void;

use crate::addresses;
use crate::memory::{read_f32, read_i32, read_u32, read_usize, write_f32, write_i32};

use super::frame_registry;
use super::frame_type::FrameType;
use super::offsets;

type CGameUIGetOrCreateFn = unsafe extern "C" fn(i32, i32) -> *mut c_void;
type FrameRegistryGetEntryFn = unsafe extern "C" fn(*const i8, i32) -> usize;
type CLayoutFrameUpdateFn = unsafe extern "thiscall" fn(usize, i32) -> i32;
type CLayoutFrameCageMouseFn = unsafe extern "thiscall" fn(usize, bool) -> i32;
type CSimpleFrameSetLayoutScaleFn = unsafe extern "thiscall" fn(usize, f32) -> i32;
type CSimpleFontStringSetLayoutScaleFn = unsafe extern "thiscall" fn(usize, f32) -> i32;
type CSimpleGlueFrameSetLayoutScaleFn = unsafe extern "thiscall" fn(usize, f32) -> i32;
type CSpriteFrameSetLayoutScaleFn = unsafe extern "thiscall" fn(usize, f32) -> i32;
type CControlDispatchClickFn = unsafe extern "thiscall" fn(usize, i32) -> i32;
type CControlEnableFn = unsafe extern "thiscall" fn(usize, i32) -> i32;
type CControlCheckStateFn = unsafe extern "thiscall" fn(usize, i32) -> bool;
type CSimpleButtonSetEnableFn = unsafe extern "thiscall" fn(usize, bool) -> i32;
type CTextFrameSetJustificationFn = unsafe extern "thiscall" fn(usize, i32) -> i32;
type CTextFrameUpdateControlFn = unsafe extern "thiscall" fn(usize) -> i32;
type CEditBoxSetFocusFn = unsafe extern "thiscall" fn(usize, bool) -> bool;
type CSliderSetValueFn = unsafe extern "thiscall" fn(usize, f32) -> i32;
type SimpleVTableVoidFn = unsafe extern "thiscall" fn(usize);
type CEditBoxSetTextSizeLimitFn = unsafe extern "thiscall" fn(usize, i32) -> i32;
type CFrameSetFontFn = unsafe extern "C" fn(usize, *const i8, f32, i32) -> i32;
type CEditBoxSetFontFn = unsafe extern "thiscall" fn(usize, *const i8, f32, i32) -> i32;
type CSimpleFrameSetFontFn = unsafe extern "thiscall" fn(usize, *const i8, f32, i32) -> i32;
type CSimpleStatusBarSetValueFn = unsafe extern "thiscall" fn(usize, f32) -> bool;
type CSimpleStatusBarSetMinMaxValueFn = unsafe extern "thiscall" fn(usize, f32, f32) -> bool;
type CStatusBarSetValueFn = unsafe extern "thiscall" fn(usize, f32, i32) -> bool;
type CStatusBarSetMinMaxValueFn = unsafe extern "thiscall" fn(usize, f32, f32) -> bool;
type CStatusBarSetArtFn = unsafe extern "thiscall" fn(usize, *const i8, i32) -> i32;
type CModelFrameAddModelFn = unsafe extern "thiscall" fn(usize, *const i8, i32) -> i32;
type CSpriteFrameSetArtFn = unsafe extern "thiscall" fn(usize, *const i8, i32, i32) -> i32;
type CSpriteFrameGetSpriteFn = unsafe extern "thiscall" fn(usize) -> usize;
type CSpriteUberSetAnimationFn = unsafe extern "thiscall" fn(usize, *const i32, i32, i32) -> i32;
type CLayoutFrameSetAllPointsFn = unsafe extern "thiscall" fn(usize, usize, i32) -> i32;
type CLayoutFrameClearAllPointsFn = unsafe extern "thiscall" fn(usize, i32) -> i32;
type CLayoutFrameSetPointAbsFn = unsafe extern "thiscall" fn(usize, i32, f32, f32, i32) -> i32;
type CLayoutFrameSetPointFn = unsafe extern "thiscall" fn(usize, i32, usize, i32, f32, f32, i32) -> i32;
type CFrameDestroyFn = unsafe extern "thiscall" fn(usize, i32) -> i32;
type CLayerSetAlphaFn = unsafe extern "thiscall" fn(usize, i32, i32);
type CSimpleFrameSetAlphaFn = unsafe extern "thiscall" fn(usize, i32) -> i32;
type CTextFrameSetTextColorFn = unsafe extern "thiscall" fn(usize, *const u32) -> i32;
type CSimpleFontStringSetTextFn = unsafe extern "thiscall" fn(usize, *const i8) -> i32;
type CTextFrameSetTextFn = unsafe extern "thiscall" fn(usize, *const i8) -> i32;

type CBackdropSetTextureFn = unsafe extern "thiscall" fn(*mut c_void, u32, u32, u32, u32, u32);
type CSimpleTextureSetTextureFn = unsafe extern "thiscall" fn(usize, u32, u32);
type CSimpleStatusBarSetTextureFn = unsafe extern "thiscall" fn(usize, u32, u32);
type SimpleVTableShowHideFn = unsafe extern "thiscall" fn(usize);
type CLayerShowHideFn = unsafe extern "thiscall" fn(usize);

pub const C_FRAME_LAYER_STYLE: usize = 0x0C;
const C_FRAME_NAME_LAYOUT: usize = 0x7C;
const C_FRAME_NAME_NORMAL: usize = 0x16C;
const C_FRAME_CREATE_CONTEXT: usize = 0x170;
pub const C_CONTROL_STYLE: usize = 0x1DC;
const C_SIMPLE_NAME: usize = 0x80;
const C_SIMPLE_CREATE_CONTEXT: usize = 0x84;
const C_SIMPLE_FONT_NAME: usize = 0x88;
const C_SIMPLE_FONT_CREATE_CONTEXT: usize = 0x8C;

const CGAME_UI_CURSOR_FRAME: usize = 0x178;
const CGAME_UI_WORLD_FRAME: usize = 0x3FC;
pub const CGAME_UI_MINIMAP: usize = 0x400;
const CGAME_UI_INFO_BAR: usize = 0x404;
const CGAME_UI_COMMAND_BAR: usize = 0x408;
pub const CGAME_UI_RESOURCE_BAR: usize = 0x40C;
pub const CGAME_UI_UPPER_BUTTON_BAR: usize = 0x410;
const CGAME_UI_SIMPLE_FRAME: usize = 0x414;
const CGAME_UI_HERO_BAR: usize = 0x41C;
const CGAME_UI_PEON_BAR: usize = 0x420;
const CGAME_UI_ERROR_MESSAGE: usize = 0x424;
const CGAME_UI_UNIT_MESSAGE: usize = 0x428;
const CGAME_UI_CHAT_MESSAGE: usize = 0x42C;
const CGAME_UI_TOP_MESSAGE: usize = 0x430;
pub const CGAME_UI_PORTRAIT_BUTTON: usize = 0x434;
pub const CGAME_UI_TIME_OF_DAY_INDICATOR: usize = 0x438;
const CGAME_UI_CINEMATIC_PANEL: usize = 0x440;
const CGAME_UI_MINIMAP_BUTTON_SIGNAL: usize = 0x448;
const CGAME_UI_MINIMAP_BUTTON_TERRAIN: usize = 0x44C;
const CGAME_UI_MINIMAP_BUTTON_ALLY: usize = 0x450;
const CGAME_UI_MINIMAP_BUTTON_CREEP: usize = 0x454;
const CGAME_UI_MINIMAP_BUTTON_FORMATION: usize = 0x458;

const CINFO_BAR_UNIT_DETAIL: usize = 0x134;
const CINFO_BAR_CARGO_DETAIL: usize = 0x13C;
const CINFO_BAR_GROUP: usize = 0x140;
const CINFO_BAR_INVENTORY_BAR: usize = 0x14C;
const CINFO_BAR_INVENTORY_COVER: usize = 0x150;
const CINFO_BAR_INVENTORY_TEXT: usize = 0x154;

const CCOMMAND_BAR_BUTTONS: usize = 0x154;
const CINVENTORY_BAR_BUTTONS: usize = 0x130;
const CHERO_BAR_HERO_BUTTONS: usize = 0x154;
const CHERO_BAR_BUTTON_BAR1: usize = 0x1D4;
const CHERO_BAR_BUTTON_BAR2: usize = 0x1D8;
const CHERO_BAR_BUTTON_SPRITE: usize = 0x1E0;
const CPEON_BAR_PEON_BUTTON: usize = 0x138;
const CINFO_PANEL_UNIT_DETAIL_BUFF_BAR: usize = 0x170;
const CBUFF_BAR_BUFF_BAR_LABEL: usize = 0x160;
const CCARGO_BUTTON_BAR1: usize = 0x138;
const CCARGO_BUTTON_BAR2: usize = 0x13C;
const CGROUP_BUTTON_BAR1: usize = 0x13C;
const CGROUP_BUTTON_BAR2: usize = 0x140;
const CPORTRAIT_BUTTON_TEXT_LIFE: usize = 0x258;
const CPORTRAIT_BUTTON_TEXT_MANA: usize = 0x25C;
const CUBER_TIP_STRING0: usize = 0x12C;
const CUBER_TIP_ICON0: usize = 0x13C;
const CUBER_TIP_STRING6: usize = 0x184;
const CRESOURCE_BAR_FPS: usize = 0x14C;
const CRESOURCE_BAR_APM: usize = 0x158;
const CRESOURCE_BAR_PING: usize = 0x160;

const C_FRAME_COLOR: usize = 0xB4;
const C_FRAME_VISIBILITY_FLAG: usize = 0xB8;
const C_LAYOUT_SCALE: usize = 0x60;
const C_LAYOUT_MOUSE_CAGED: usize = 0x64;
const C_SIMPLE_COLOR: usize = 0x8C;
const C_SIMPLE_VISIBILITY_FLAG: usize = 0x98;
const C_SIMPLE_BUTTON_ENABLED: usize = 0x13C;
const C_SIMPLE_FONT_ALPHA: usize = 0x70;
const C_SIMPLE_FONT_PARENT: usize = 0x78;
const CUPPER_BUTTON_BAR_MENU: usize = 0x134;
const CUPPER_BUTTON_BAR_ALLIES: usize = 0x138;
const CUPPER_BUTTON_BAR_LOG: usize = 0x13C;
const CUPPER_BUTTON_BAR_QUESTS: usize = 0x164;

pub const CGAME_UI_SIMPLE_CONSOLE_2: usize = 0x468;
const CCOMMAND_BUTTON_DATA: usize = 0x194;
const CCOMMAND_BUTTON_DATA_A: usize = 0x04;
const CCOMMAND_BUTTON_DATA_B: usize = 0x08;
const CCOMMAND_BUTTON_DATA_C: usize = 0x0C;

pub fn get_game_ui() -> usize {
    unsafe {
        let get_or_create: CGameUIGetOrCreateFn =
            core::mem::transmute(addresses::get().frames.c_game_ui_get_or_create);
        get_or_create(1, 0) as usize
    }
}

pub unsafe fn ui_field(ui: usize, offset: usize) -> usize {
    unsafe { read_usize(ui + offset) }
}

unsafe fn info_bar_field(ui: usize, offset: usize) -> usize {
    let info_bar = unsafe { ui_field(ui, CGAME_UI_INFO_BAR) };
    if info_bar == 0 { 0 } else { unsafe { read_usize(info_bar + offset) } }
}

pub unsafe fn c_frame_from_name(name: *const i8, create_context: i32) -> usize {
    if name.is_null() {
        return 0;
    }

    let addrs = addresses::get();
    let normal: FrameRegistryGetEntryFn = unsafe { core::mem::transmute(addrs.frames.c_frame_registry_get_entry) };
    let frame = unsafe { normal(name, create_context) };
    if frame != 0 {
        return frame;
    }

    for addr in [
        addrs.frames.c_simple_frame_registry_get_entry_a,
        addrs.frames.c_simple_frame_registry_get_entry_b,
        addrs.frames.c_simple_frame_registry_get_entry_c,
    ] {
        let lookup: FrameRegistryGetEntryFn = unsafe { core::mem::transmute(addr) };
        let frame = unsafe { lookup(name, create_context) };
        if frame != 0 {
            return frame;
        }
    }

    0
}

pub fn parse_suffix_index(name: &str, prefix: &str) -> Option<i32> {
    name.strip_prefix(prefix)?.parse::<i32>().ok()
}

unsafe fn cargo_button(ui: usize, index: i32) -> usize {
    let cargo_detail = unsafe { info_bar_field(ui, CINFO_BAR_CARGO_DETAIL) };
    if cargo_detail == 0 {
        return 0;
    }

    let children = unsafe { read_usize(cargo_detail + 0x124) };
    let offset = match index {
        0 => 44,
        1 => 92,
        2 => 188,
        3 => 284,
        4 => 380,
        5 => 476,
        6 => 608,
        7 => 668,
        _ => return 0,
    };

    if children == 0 { 0 } else { unsafe { read_usize(children + offset) } }
}

unsafe fn group_button(ui: usize, index: i32) -> usize {
    let group = unsafe { info_bar_field(ui, CINFO_BAR_GROUP) };
    if group == 0 {
        return 0;
    }

    let children = unsafe { read_usize(group + 0x124) };
    let offset = match index {
        0 => 152,
        1 => 188,
        2 => 344,
        3 => 500,
        4 => 656,
        5 => 812,
        6 => 968,
        7 => 1124,
        8 => 1296,
        9 => 1416,
        10 => 1608,
        11 => 1764,
        _ => return 0,
    };

    if children == 0 { 0 } else { unsafe { read_usize(children + offset) } }
}

pub unsafe fn origin_frame(frame_type: u32, index: i32) -> usize {
    let ui = get_game_ui();
    if ui == 0 {
        return 0;
    }

    match frame_type {
        0 => ui,
        1 => {
            if !(0..=11).contains(&index) {
                return 0;
            }
            let command_bar = unsafe { ui_field(ui, CGAME_UI_COMMAND_BAR) };
            if command_bar == 0 {
                return 0;
            }
            let buttons = unsafe { read_usize(command_bar + CCOMMAND_BAR_BUTTONS) };
            if buttons == 0 {
                return 0;
            }
            let row = index / 4;
            let col = index % 4;
            let row_ptr = unsafe { read_usize(buttons + 4 + row as usize * 16) };
            if row_ptr == 0 { 0 } else { unsafe { read_usize(row_ptr + col as usize * 4) } }
        }
        2 => unsafe { ui_field(ui, CGAME_UI_HERO_BAR) },
        3 => {
            let hero_bar = unsafe { ui_field(ui, CGAME_UI_HERO_BAR) };
            if hero_bar == 0 {
                return 0;
            }
            if (0..6).contains(&index) {
                let list = unsafe { read_usize(hero_bar + CHERO_BAR_HERO_BUTTONS) };
                if list == 0 {
                    return 0;
                }
                let node = unsafe { read_usize(list + 20 + 16 * index as usize) };
                if node == 0 { 0 } else { unsafe { read_usize(node + 16) } }
            } else if index == 6 {
                unsafe { super::ops::child(hero_bar, index).unwrap_or(0) }
            } else {
                0
            }
        }
        4 => {
            let button = unsafe { origin_frame(3, index) };
            if button == 0 { 0 } else { unsafe { read_usize(button + CHERO_BAR_BUTTON_BAR1) } }
        }
        5 => {
            let button = unsafe { origin_frame(3, index) };
            if button == 0 { 0 } else { unsafe { read_usize(button + CHERO_BAR_BUTTON_BAR2) } }
        }
        6 => {
            let button = unsafe { origin_frame(3, index) };
            if button == 0 { 0 } else { unsafe { read_usize(button + CHERO_BAR_BUTTON_SPRITE) } }
        }
        7 => {
            if !(0..=5).contains(&index) {
                return 0;
            }
            let inv_bar = unsafe { info_bar_field(ui, CINFO_BAR_INVENTORY_BAR) };
            if inv_bar == 0 {
                return 0;
            }
            let buttons = unsafe { read_usize(inv_bar + CINVENTORY_BAR_BUTTONS) };
            if buttons == 0 { 0 } else { unsafe { read_usize(buttons + 4 + 8 * index as usize) } }
        }
        8 => unsafe { ui_field(ui, CGAME_UI_MINIMAP) },
        9 => match index {
            0 => unsafe { ui_field(ui, CGAME_UI_MINIMAP_BUTTON_SIGNAL) },
            1 => unsafe { ui_field(ui, CGAME_UI_MINIMAP_BUTTON_ALLY) },
            2 => unsafe { ui_field(ui, CGAME_UI_MINIMAP_BUTTON_CREEP) },
            3 => unsafe { ui_field(ui, CGAME_UI_MINIMAP_BUTTON_TERRAIN) },
            4 => unsafe { ui_field(ui, CGAME_UI_MINIMAP_BUTTON_FORMATION) },
            _ => 0,
        },
        10 => {
            let upper = unsafe { ui_field(ui, CGAME_UI_UPPER_BUTTON_BAR) };
            if upper == 0 {
                return 0;
            }
            match index {
                0 => unsafe { read_usize(upper + CUPPER_BUTTON_BAR_MENU) },
                1 => unsafe { read_usize(upper + CUPPER_BUTTON_BAR_ALLIES) },
                2 => unsafe { read_usize(upper + CUPPER_BUTTON_BAR_LOG) },
                3 => unsafe { read_usize(upper + CUPPER_BUTTON_BAR_QUESTS) },
                _ => 0,
            }
        }
        11 => unsafe { ui_field(ui, 0x1D8) },
        12 => unsafe { ui_field(ui, 0x1DC) },
        13 => unsafe { ui_field(ui, CGAME_UI_CHAT_MESSAGE) },
        14 => unsafe { ui_field(ui, CGAME_UI_UNIT_MESSAGE) },
        15 => unsafe { ui_field(ui, CGAME_UI_TOP_MESSAGE) },
        16 => unsafe { ui_field(ui, CGAME_UI_PORTRAIT_BUTTON) },
        17 => unsafe { ui_field(ui, CGAME_UI_WORLD_FRAME) },
        18 => unsafe { ui_field(ui, CGAME_UI_SIMPLE_FRAME) },
        19 => {
            let portrait = unsafe { ui_field(ui, CGAME_UI_PORTRAIT_BUTTON) };
            if portrait == 0 { 0 } else { unsafe { read_usize(portrait + CPORTRAIT_BUTTON_TEXT_LIFE) } }
        }
        20 => {
            let portrait = unsafe { ui_field(ui, CGAME_UI_PORTRAIT_BUTTON) };
            if portrait == 0 { 0 } else { unsafe { read_usize(portrait + CPORTRAIT_BUTTON_TEXT_MANA) } }
        }
        21 => {
            let unit_detail = unsafe { info_bar_field(ui, CINFO_BAR_UNIT_DETAIL) };
            if unit_detail == 0 { 0 } else { unsafe { read_usize(unit_detail + CINFO_PANEL_UNIT_DETAIL_BUFF_BAR) } }
        }
        22 => {
            let buff_bar = unsafe { origin_frame(21, 0) };
            if buff_bar == 0 { 0 } else { unsafe { read_usize(buff_bar + CBUFF_BAR_BUFF_BAR_LABEL) } }
        }
        23 => unsafe { ui_field(ui, CGAME_UI_TIME_OF_DAY_INDICATOR) },
        24 => unsafe { ui_field(ui, CGAME_UI_CINEMATIC_PANEL) },
        25 => unsafe { ui_field(ui, CGAME_UI_ERROR_MESSAGE) },
        26 => {
            let peon_bar = unsafe { ui_field(ui, CGAME_UI_PEON_BAR) };
            if peon_bar == 0 { 0 } else { unsafe { read_usize(peon_bar + CPEON_BAR_PEON_BUTTON) } }
        }
        27 => unsafe { group_button(ui, index) },
        28 => {
            let button = unsafe { group_button(ui, index) };
            if button == 0 { 0 } else { unsafe { read_usize(button + CGROUP_BUTTON_BAR1) } }
        }
        29 => {
            let button = unsafe { group_button(ui, index) };
            if button == 0 { 0 } else { unsafe { read_usize(button + CGROUP_BUTTON_BAR2) } }
        }
        30 => unsafe { cargo_button(ui, index) },
        31 => {
            let button = unsafe { cargo_button(ui, index) };
            if button == 0 { 0 } else { unsafe { read_usize(button + CCARGO_BUTTON_BAR1) } }
        }
        32 => {
            let button = unsafe { cargo_button(ui, index) };
            if button == 0 { 0 } else { unsafe { read_usize(button + CCARGO_BUTTON_BAR2) } }
        }
        33 => {
            let uber = unsafe { ui_field(ui, 0x1DC) };
            if uber == 0 {
                return 0;
            }
            match index {
                0..=5 => unsafe { read_usize(uber + CUBER_TIP_STRING0 + index as usize * 4) },
                6 => unsafe { read_usize(uber + CUBER_TIP_STRING6) },
                _ => 0,
            }
        }
        34 => {
            let uber = unsafe { ui_field(ui, 0x1DC) };
            if uber == 0 || !(0..=3).contains(&index) {
                0
            } else {
                unsafe { read_usize(uber + CUBER_TIP_ICON0 + index as usize * 4) }
            }
        }
        35 => unsafe { ui_field(ui, CGAME_UI_CURSOR_FRAME) },
        36 => {
            let resource = unsafe { ui_field(ui, CGAME_UI_RESOURCE_BAR) };
            if resource == 0 { 0 } else { unsafe { read_usize(resource + CRESOURCE_BAR_FPS) } }
        }
        37 => {
            let resource = unsafe { ui_field(ui, CGAME_UI_RESOURCE_BAR) };
            if resource == 0 { 0 } else { unsafe { read_usize(resource + CRESOURCE_BAR_APM) } }
        }
        38 => {
            let resource = unsafe { ui_field(ui, CGAME_UI_RESOURCE_BAR) };
            if resource == 0 { 0 } else { unsafe { read_usize(resource + CRESOURCE_BAR_PING) } }
        }
        _ => 0,
    }
}


pub unsafe fn frame_type_of(frame: usize) -> FrameType {
    unsafe { frame_registry::frame_type(frame) }
}

pub unsafe fn is_valid_frame(frame: usize) -> bool {
    unsafe { frame_registry::is_valid(frame) }
}

pub unsafe fn is_simple_frame(frame: usize) -> bool {
    unsafe { frame_registry::is_simple(frame) }
}

pub unsafe fn frame_name_ptr(frame: usize) -> usize {
    if !unsafe { frame_registry::is_valid(frame) } {
        return 0;
    }

    let ft = unsafe { frame_registry::frame_type(frame) };
    if unsafe { frame_registry::is_simple(frame) } {
        let offset = if ft == FrameType::CSimpleFontString || ft == FrameType::CSimpleTexture {
            C_SIMPLE_FONT_NAME
        } else {
            C_SIMPLE_NAME
        };
        return unsafe { read_usize(frame + offset) };
    }

    let offset = if unsafe { frame_registry::get_layout(frame) } == Some(frame) {
        C_FRAME_NAME_LAYOUT
    } else {
        C_FRAME_NAME_NORMAL
    };
    unsafe { read_usize(frame + offset) }
}

pub unsafe fn create_context_offset(frame: usize) -> Option<usize> {
    if !unsafe { frame_registry::is_valid(frame) } {
        return None;
    }

    let ft = unsafe { frame_registry::frame_type(frame) };
    if ft == FrameType::CSimpleTexture || ft == FrameType::CSimpleFontString {
        Some(C_SIMPLE_FONT_CREATE_CONTEXT)
    } else if unsafe { frame_registry::is_simple(frame) } {
        Some(C_SIMPLE_CREATE_CONTEXT)
    } else {
        Some(C_FRAME_CREATE_CONTEXT)
    }
}

pub unsafe fn frame_alpha(frame: usize) -> i32 {
    if !unsafe { frame_registry::is_valid(frame) } {
        return 0;
    }
    if unsafe { frame_registry::is_simple(frame) } {
        let ft = unsafe { frame_registry::frame_type(frame) };
        if ft == FrameType::CSimpleFontString || ft == FrameType::CSimpleTexture {
            return unsafe { read_u32(frame + C_SIMPLE_FONT_ALPHA) as u8 as i32 };
        }
        return unsafe { read_u32(frame + C_SIMPLE_COLOR) as u8 as i32 };
    }
    unsafe { read_u32(frame + C_FRAME_COLOR) as u8 as i32 }
}

pub unsafe fn frame_is_visible(frame: usize) -> bool {
    if !unsafe { frame_registry::is_valid(frame) } {
        return false;
    }
    if unsafe { frame_registry::is_simple(frame) } {
        let ft = unsafe { frame_registry::frame_type(frame) };
        if ft == FrameType::CSimpleFontString || ft == FrameType::CSimpleTexture {
            let parent = unsafe { read_usize(frame + C_SIMPLE_FONT_PARENT) };
            if unsafe { frame_registry::is_valid(parent) } {
                if unsafe { frame_is_visible(parent) } {
                    return unsafe { read_i32(frame + 128) != 0 };
                }
                return false;
            }
            return true;
        }
        return unsafe { read_i32(frame + C_SIMPLE_VISIBILITY_FLAG) & 1 == 1 };
    }
    unsafe { read_i32(frame + C_FRAME_VISIBILITY_FLAG) & 1 == 0 }
}

pub unsafe fn frame_get_scale(frame: usize) -> f32 {
    let Some(layout) = (unsafe { frame_registry::get_layout(frame) }) else {
        return 0.0;
    };
    unsafe { read_f32(layout + C_LAYOUT_SCALE) }
}

pub unsafe fn frame_set_scale(frame: usize, scale: f32) -> bool {
    if !unsafe { frame_registry::is_valid(frame) } {
        return false;
    }
    let ft = unsafe { frame_registry::frame_type(frame) };
    match ft {
        FrameType::CSimpleFontString => {
            let f: CSimpleFontStringSetLayoutScaleFn =
                unsafe { core::mem::transmute(addresses::get().frames.c_simple_font_string_set_layout_scale) };
            unsafe { f(frame, scale) };
            true
        }
        FrameType::CSimpleGlueFrame => {
            let f: CSimpleGlueFrameSetLayoutScaleFn =
                unsafe { core::mem::transmute(addresses::get().frames.c_simple_glue_frame_set_layout_scale) };
            unsafe { f(frame, scale) };
            true
        }
        FrameType::CSimpleMessageFrame | FrameType::CSimpleStatusBar => {
            let f: CSimpleFrameSetLayoutScaleFn =
                unsafe { core::mem::transmute(addresses::get().frames.c_simple_frame_set_layout_scale) };
            unsafe { f(frame, scale) };
            true
        }
        FrameType::CSpriteFrame => {
            let Some(layout) = (unsafe { frame_registry::get_layout(frame) }) else {
                return false;
            };
            let f: CSpriteFrameSetLayoutScaleFn =
                unsafe { core::mem::transmute(addresses::get().frames.c_sprite_frame_set_layout_scale) };
            unsafe { f(layout, scale) };
            true
        }
        _ => {
            let Some(layout) = (unsafe { frame_registry::get_layout(frame) }) else {
                return false;
            };
            unsafe { write_f32(layout + C_LAYOUT_SCALE, scale) };
            let update: CLayoutFrameUpdateFn =
                unsafe { core::mem::transmute(addresses::get().frames.c_layout_frame_update) };
            unsafe { update(layout, 1) };
            true
        }
    }
}

pub unsafe fn frame_get_enable(frame: usize) -> bool {
    if !unsafe { frame_registry::is_valid(frame) } {
        return false;
    }
    let ft = unsafe { frame_registry::frame_type(frame) };
    if unsafe { frame_registry::is_simple(frame) } {
        if ft == FrameType::CSimpleButton {
            return unsafe { read_i32(frame + C_SIMPLE_BUTTON_ENABLED) & 1 == 1 };
        }
        return false;
    }
    if super::frame_inherits_from_control(ft, false) {
        let f: CControlCheckStateFn =
            unsafe { core::mem::transmute(addresses::get().frames.c_control_check_state) };
        return unsafe { f(frame, 1) };
    }
    true
}

pub unsafe fn frame_set_enable(frame: usize, enabled: bool) -> bool {
    if !unsafe { frame_registry::is_valid(frame) } {
        return false;
    }
    let ft = unsafe { frame_registry::frame_type(frame) };
    if unsafe { frame_registry::is_simple(frame) } {
        if ft == FrameType::CSimpleButton {
            let f: CSimpleButtonSetEnableFn =
                unsafe { core::mem::transmute(addresses::get().frames.c_simple_button_set_enable) };
            unsafe { f(frame, enabled) };
            return true;
        }
        return false;
    }
    if super::frame_inherits_from_control(ft, false) {
        let f: CControlEnableFn =
            unsafe { core::mem::transmute(addresses::get().frames.c_control_enable) };
        unsafe { f(frame, if enabled { 1 } else { 0 }) };
        return true;
    }
    false
}

pub unsafe fn frame_set_focus(frame: usize, flag: bool) -> bool {
    if !unsafe { frame_registry::is_valid(frame) } {
        return false;
    }
    if unsafe { frame_registry::frame_type(frame) } != FrameType::CEditBox {
        return false;
    }
    let f: CEditBoxSetFocusFn =
        unsafe { core::mem::transmute(addresses::get().frames.c_edit_box_set_focus) };
    unsafe { f(frame, flag) };
    true
}

unsafe fn ansi_string_value(addr: usize) -> Option<String> {
    let p = unsafe { read_usize(addr) };
    if p == 0 {
        return None;
    }

    unsafe { std::ffi::CStr::from_ptr(p as *const i8) }
        .to_str()
        .ok()
        .map(str::to_owned)
}

pub unsafe fn text_value(frame: usize) -> Option<String> {
    if !unsafe { frame_registry::is_valid(frame) } {
        return None;
    }

    match unsafe { frame_registry::frame_type(frame) } {
        FrameType::CEditBox => unsafe { ansi_string_value(frame + offsets::C_EDIT_BOX_TEXT) },
        FrameType::CTextArea => unsafe { ansi_string_value(frame + offsets::C_TEXT_AREA_TEXT) },
        FrameType::CSimpleFontString => unsafe { ansi_string_value(frame + offsets::C_SIMPLE_FONT_STRING_TEXT) },
        FrameType::CTextFrame | FrameType::CTimerTextFrame | FrameType::CListBoxItem => {
            unsafe { ansi_string_value(frame + offsets::C_TEXT_FRAME_TEXT) }
        }
        FrameType::CGlueTextButtonWar3 => {
            let text_frame = unsafe { read_usize(frame + offsets::C_TEXT_BUTTON_TEXT_FRAME) };
            if text_frame == 0 {
                None
            } else {
                unsafe { text_value(text_frame) }
            }
        }
        _ => None,
    }
}

pub unsafe fn call_vtable_void(frame: usize, index: usize) -> bool {
    let Some(vtable) = (unsafe { frame_registry::vtable(frame) }) else {
        return false;
    };
    let fn_ptr = unsafe { read_usize(vtable + index * 4) };
    if fn_ptr == 0 {
        return false;
    }
    let f: SimpleVTableVoidFn = unsafe { core::mem::transmute(fn_ptr) };
    unsafe { f(frame) };
    true
}

pub unsafe fn control_is_checked(frame: usize) -> bool {
    let f: CControlCheckStateFn =
        unsafe { core::mem::transmute(addresses::get().frames.c_control_check_state) };
    unsafe { f(frame, 2) }
}

pub unsafe fn set_slider_value(frame: usize, value: f32) {
    let f: CSliderSetValueFn = unsafe { core::mem::transmute(addresses::get().frames.c_slider_set_current_value) };
    unsafe { f(frame, value) };
}

pub unsafe fn frame_set_text_alignment(frame: usize, mut vert: i32, mut horz: i32) -> bool {
    if !unsafe { frame_registry::is_valid(frame) } {
        return false;
    }
    if vert == 3 {
        vert = 0;
    } else if vert == 4 {
        vert = 1;
    } else if vert == 5 {
        vert = 2;
    }
    if horz == 3 {
        horz = 0;
    } else if horz == 4 {
        horz = 1;
    } else if horz == 5 {
        horz = 2;
    }
    if unsafe { frame_registry::frame_type(frame) } != FrameType::CTextFrame {
        return false;
    }
    let set_h: CTextFrameSetJustificationFn =
        unsafe { core::mem::transmute(addresses::get().frames.c_text_frame_set_horizontal_justification) };
    let set_v: CTextFrameSetJustificationFn =
        unsafe { core::mem::transmute(addresses::get().frames.c_text_frame_set_vertical_justification) };
    let update: CTextFrameUpdateControlFn =
        unsafe { core::mem::transmute(addresses::get().frames.c_text_frame_update_control) };
    unsafe {
        set_h(frame, horz);
        set_v(frame, vert);
        update(frame);
    }
    true
}

pub unsafe fn frame_cage_mouse(frame: usize, enable: bool) -> bool {
    let Some(layout) = (unsafe { frame_registry::get_layout(frame) }) else {
        return false;
    };
    unsafe { write_i32(layout + C_LAYOUT_MOUSE_CAGED, if enable { 1 } else { 0 }) };
    if !enable {
        let f: CLayoutFrameCageMouseFn =
            unsafe { core::mem::transmute(addresses::get().frames.c_layout_frame_cage_mouse) };
        unsafe { f(layout, enable) };
    }
    true
}


pub unsafe fn frame_layout(frame: u32) -> Option<usize> {
    let frame = frame as usize;
    if frame == 0 {
        return None;
    }

    if let Some(layout) = unsafe { frame_registry::get_layout(frame) } {
        return Some(layout);
    }

    Some(frame + 188)
}

unsafe fn show_simple_frame(frame: usize, show: bool) {
    let Some(vtable) = (unsafe { frame_registry::vtable(frame) }) else {
        return;
    };
    let index = if show { 27usize } else { 26usize };
    let fn_ptr = unsafe { ((vtable + index * 4) as *const usize).read_unaligned() };
    if fn_ptr == 0 {
        return;
    }
    let f: SimpleVTableShowHideFn = unsafe { core::mem::transmute(fn_ptr) };
    unsafe { f(frame) };
}

pub unsafe fn frame_show_hide(frame: usize, show: bool) {
    if unsafe { frame_registry::is_simple(frame) } {
        unsafe { show_simple_frame(frame, show) };
        return;
    }

    let addrs = addresses::get();
    let f: CLayerShowHideFn = unsafe {
        core::mem::transmute(if show { addrs.frames.c_layer_show } else { addrs.frames.c_layer_hide })
    };
    unsafe { f(frame) };
}

pub unsafe fn additional_screen_width() -> f32 {
    let ui = get_game_ui();
    if ui == 0 {
        return 0.0;
    }

    let cursor = unsafe { ui_field(ui, CGAME_UI_CURSOR_FRAME) };
    if cursor == 0 {
        return 0.0;
    }

    0.0 - unsafe { read_f32(cursor + offsets::C_CURSOR_FRAME_ADDITIONAL_SCREEN_WIDTH) }
}

pub unsafe fn mouse_x_frame() -> f32 {
    let ui = get_game_ui();
    if ui == 0 {
        return 0.0;
    }

    let hero_bar = unsafe { ui_field(ui, CGAME_UI_HERO_BAR) };
    if hero_bar == 0 {
        return 0.0;
    }

    let simple_top = unsafe { read_usize(hero_bar + offsets::C_SIMPLE_LAYER_MASTER) };
    if simple_top == 0 {
        return 0.0;
    }

    let extra = unsafe { additional_screen_width() };
    let left = 0.0 - extra;
    let right = 0.8 + extra;
    let t = unsafe { read_f32(simple_top + offsets::C_SIMPLE_TOP_MOUSE_X_NORM) };
    left + (right - left) * t
}

pub unsafe fn mouse_y_frame() -> f32 {
    let ui = get_game_ui();
    if ui == 0 {
        return 0.0;
    }

    let hero_bar = unsafe { ui_field(ui, CGAME_UI_HERO_BAR) };
    if hero_bar == 0 {
        return 0.0;
    }

    let simple_top = unsafe { read_usize(hero_bar + offsets::C_SIMPLE_LAYER_MASTER) };
    if simple_top == 0 {
        return 0.0;
    }

    unsafe { read_f32(simple_top + offsets::C_SIMPLE_TOP_MOUSE_Y_NORM) * 0.6 }
}



#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameTextureResult {
    Applied { frame_type: FrameType },
    UnknownFallback { vtable: usize, static_key: usize },
    Unsupported { frame_type: FrameType },
    Invalid,
}

pub unsafe fn set_frame_texture(frame: usize, texture: *const i8, flag: u32, blend: u32) -> FrameTextureResult {
    if frame == 0 || texture.is_null() {
        return FrameTextureResult::Invalid;
    }

    let known = unsafe { frame_registry::is_valid(frame) };
    let ft = unsafe { frame_registry::frame_type(frame) };
    let addrs = addresses::get();
    let texture = texture as u32;

    unsafe {
        match ft {
            FrameType::Unknown if !known => {
                let vtable = frame_registry::vtable(frame).unwrap_or(0);
                let static_key = frame_registry::vtable_static_key(frame).unwrap_or(0);
                let set_texture: CBackdropSetTextureFn =
                    core::mem::transmute(addrs.frames.c_backdrop_set_texture);
                set_texture(frame as *mut c_void, texture, 0, flag, 0, blend);
                FrameTextureResult::UnknownFallback { vtable, static_key }
            }
            FrameType::CBackdropFrame => {
                let set_texture: CBackdropSetTextureFn =
                    core::mem::transmute(addrs.frames.c_backdrop_set_texture);
                set_texture(frame as *mut c_void, texture, 0, flag, 0, blend);
                FrameTextureResult::Applied { frame_type: ft }
            }
            FrameType::CStatBar
            | FrameType::CSimpleStatusBar
            | FrameType::CProgressIndicator
            | FrameType::CHeroLevelBar
            | FrameType::CBuildTimeIndicator => {
                let set_texture: CSimpleStatusBarSetTextureFn =
                    core::mem::transmute(addrs.frames.c_simple_status_bar_set_texture);
                set_texture(frame, texture, blend);
                FrameTextureResult::Applied { frame_type: ft }
            }
            FrameType::CSimpleFrame | FrameType::CSimpleTexture => {
                let set_texture: CSimpleTextureSetTextureFn =
                    core::mem::transmute(addrs.frames.c_simple_texture_set_texture);
                set_texture(frame, texture, blend);
                FrameTextureResult::Applied { frame_type: ft }
            }
            _ => FrameTextureResult::Unsupported { frame_type: ft },
        }
    }
}

pub unsafe fn show_frame(frame: usize, show: bool) -> bool {
    if frame == 0 || !unsafe { frame_registry::is_valid(frame) } || frame == get_game_ui() {
        return false;
    }
    unsafe { frame_show_hide(frame, show) };
    true
}

pub unsafe fn frame_create_context(frame: usize) -> Option<i32> {
    let offset = unsafe { create_context_offset(frame)? };
    Some(unsafe { read_i32(frame + offset) })
}

pub unsafe fn set_frame_create_context(frame: usize, context: i32) -> bool {
    let Some(offset) = (unsafe { create_context_offset(frame) }) else {
        return false;
    };
    unsafe { write_i32(frame + offset, context) };
    true
}

pub unsafe fn frame_layer_style(frame: usize) -> Option<i32> {
    if frame == 0 || !unsafe { frame_registry::is_valid(frame) } || unsafe { frame_registry::is_simple(frame) } {
        return None;
    }
    Some(unsafe { read_i32(frame + C_FRAME_LAYER_STYLE) })
}

pub unsafe fn set_frame_layer_style(frame: usize, value: i32) -> bool {
    if frame == 0 || !unsafe { frame_registry::is_valid(frame) } || unsafe { frame_registry::is_simple(frame) } {
        return false;
    }
    unsafe { write_i32(frame + C_FRAME_LAYER_STYLE, value) };
    true
}

pub unsafe fn frame_control_style(frame: usize) -> Option<i32> {
    if frame == 0 || !unsafe { frame_registry::is_valid(frame) } {
        return None;
    }

    let simple = unsafe { frame_registry::is_simple(frame) };
    let ft = unsafe { frame_registry::frame_type(frame) };
    if !super::frame_inherits_from_control(ft, simple) {
        return None;
    }

    Some(unsafe { read_i32(frame + C_CONTROL_STYLE) })
}

pub unsafe fn set_frame_control_style(frame: usize, value: i32) -> bool {
    if frame == 0 || !unsafe { frame_registry::is_valid(frame) } {
        return false;
    }

    let simple = unsafe { frame_registry::is_simple(frame) };
    let ft = unsafe { frame_registry::frame_type(frame) };
    if !super::frame_inherits_from_control(ft, simple) {
        return false;
    }

    unsafe { write_i32(frame + C_CONTROL_STYLE, value) };
    true
}

pub unsafe fn set_frame_font(frame: usize, filename: *const i8, height: f32, flags: i32) -> bool {
    if frame == 0 || filename.is_null() || !unsafe { frame_registry::is_valid(frame) } {
        return false;
    }

    let ft = unsafe { frame_registry::frame_type(frame) };
    unsafe {
        match ft {
            FrameType::CEditBox => {
                let f: CEditBoxSetFontFn = core::mem::transmute(addresses::get().frames.c_edit_box_set_font);
                f(frame, filename, height, flags);
                true
            }
            FrameType::CSimpleMessageFrame => {
                let f: CSimpleFrameSetFontFn =
                    core::mem::transmute(addresses::get().frames.c_simple_message_frame_set_font);
                f(frame, filename, height, flags);
                true
            }
            FrameType::CSimpleFontString => {
                let f: CSimpleFrameSetFontFn =
                    core::mem::transmute(addresses::get().frames.c_simple_font_string_set_font);
                f(frame, filename, height, flags);
                true
            }
            _ if !frame_registry::is_simple(frame) => {
                let f: CFrameSetFontFn = core::mem::transmute(addresses::get().frames.c_frame_set_font);
                f(frame, filename, height, flags);
                true
            }
            _ => false,
        }
    }
}

pub unsafe fn frame_text_size_limit(frame: usize) -> Option<i32> {
    if frame == 0 || unsafe { frame_registry::frame_type(frame) } != FrameType::CEditBox {
        return None;
    }
    Some(unsafe { read_i32(frame + offsets::C_EDIT_BOX_TEXT_SIZE_LIMIT) })
}

pub unsafe fn set_frame_text_size_limit(frame: usize, size: i32) -> bool {
    if frame == 0 || unsafe { frame_registry::frame_type(frame) } != FrameType::CEditBox {
        return false;
    }
    let f: CEditBoxSetTextSizeLimitFn =
        unsafe { core::mem::transmute(addresses::get().frames.c_edit_box_set_text_size_limit) };
    unsafe { f(frame, size) };
    true
}

pub unsafe fn frame_click(frame: usize) -> bool {
    if frame == 0 || !unsafe { frame_registry::is_valid(frame) } {
        return false;
    }

    let ft = unsafe { frame_registry::frame_type(frame) };
    if unsafe { frame_registry::is_simple(frame) } {
        if matches!(
            ft,
            FrameType::CCommandButton
                | FrameType::CHeroBarButton
                | FrameType::CSimpleButton
                | FrameType::CTrainableButton
                | FrameType::CShrinkingButton
                | FrameType::CReplayButton
                | FrameType::CSimpleCheckbox
        ) {
            return unsafe { call_vtable_void(frame, 28) };
        }
        return false;
    }

    if super::frame_inherits_from_control(ft, false) {
        let f: CControlDispatchClickFn =
            unsafe { core::mem::transmute(addresses::get().frames.c_control_dispatch_click) };
        unsafe { f(frame, 1) };
        return true;
    }

    false
}

pub unsafe fn set_frame_value(frame: usize, value: f32) -> bool {
    if frame == 0 || !unsafe { frame_registry::is_valid(frame) } {
        return false;
    }

    let ft = unsafe { frame_registry::frame_type(frame) };
    unsafe {
        match ft {
            FrameType::CGlueCheckBoxWar3 | FrameType::CCheckBox => {
                if (value >= 1.0) != control_is_checked(frame) {
                    let _ = call_vtable_void(frame, 61);
                }
                true
            }
            FrameType::CSlider | FrameType::CScrollBar => {
                set_slider_value(frame, value);
                true
            }
            FrameType::CSimpleStatusBar => {
                let f: CSimpleStatusBarSetValueFn =
                    core::mem::transmute(addresses::get().frames.c_simple_status_bar_set_value);
                f(frame, value);
                true
            }
            FrameType::CStatusBar => {
                let f: CStatusBarSetValueFn = core::mem::transmute(addresses::get().frames.c_status_bar_set_value);
                f(frame, value, 0);
                true
            }
            FrameType::CTextArea => {
                let scroll_bar = read_usize(frame + offsets::C_TEXT_AREA_SCROLL_BAR);
                if scroll_bar != 0 {
                    set_slider_value(scroll_bar, value);
                }
                true
            }
            _ => false,
        }
    }
}

pub unsafe fn frame_value(frame: usize) -> Option<f32> {
    if frame == 0 || !unsafe { frame_registry::is_valid(frame) } {
        return None;
    }

    let value = unsafe {
        match frame_registry::frame_type(frame) {
            FrameType::CSlider | FrameType::CScrollBar => read_f32(frame + offsets::C_SLIDER_VALUE_CURRENT),
            FrameType::CTextArea => {
                let scroll_bar = read_usize(frame + offsets::C_TEXT_AREA_SCROLL_BAR);
                if scroll_bar == 0 {
                    0.0
                } else {
                    read_f32(scroll_bar + offsets::C_SLIDER_VALUE_CURRENT)
                }
            }
            FrameType::CGlueCheckBoxWar3 | FrameType::CCheckBox => {
                if control_is_checked(frame) { 1.0 } else { 0.0 }
            }
            FrameType::CStatBar
            | FrameType::CSimpleStatusBar
            | FrameType::CProgressIndicator
            | FrameType::CHeroLevelBar
            | FrameType::CBuildTimeIndicator => {
                read_f32(frame + offsets::C_SIMPLE_STATUS_BAR_VALUE_CURRENT)
            }
            FrameType::CStatusBar => read_f32(frame + offsets::C_STATUS_BAR_VALUE_CURRENT),
            FrameType::CPopupMenu => read_i32(frame + offsets::C_POPUP_MENU_VALUE) as f32,
            _ => return None,
        }
    };
    Some(value)
}

pub unsafe fn set_frame_min_max_value(frame: usize, min: f32, max: f32) -> bool {
    if frame == 0 || !unsafe { frame_registry::is_valid(frame) } {
        return false;
    }

    let ft = unsafe { frame_registry::frame_type(frame) };
    unsafe {
        match ft {
            FrameType::CSlider | FrameType::CScrollBar => {
                write_f32(frame + offsets::C_SLIDER_VALUE_MIN, min);
                write_f32(frame + offsets::C_SLIDER_VALUE_MAX, max);
                let cur = read_f32(frame + offsets::C_SLIDER_VALUE_CURRENT);
                set_slider_value(frame, cur.clamp(min, max));
                true
            }
            FrameType::CSimpleStatusBar => {
                let f: CSimpleStatusBarSetMinMaxValueFn =
                    core::mem::transmute(addresses::get().frames.c_simple_status_bar_set_min_max_value);
                f(frame, min, max);
                true
            }
            FrameType::CStatusBar => {
                let f: CStatusBarSetMinMaxValueFn =
                    core::mem::transmute(addresses::get().frames.c_status_bar_set_min_max_value);
                f(frame, min, max);
                true
            }
            _ => false,
        }
    }
}

pub unsafe fn set_frame_step_size(frame: usize, step: f32) -> bool {
    if frame == 0 || unsafe { frame_registry::frame_type(frame) } != FrameType::CSlider {
        return false;
    }

    let flags = unsafe { read_i32(frame + offsets::C_CONTROL_STYLE_FLAGS) };
    unsafe {
        write_i32(frame + offsets::C_CONTROL_STYLE_FLAGS, flags & !0x400);
        write_f32(frame + offsets::C_SLIDER_STEP_SIZE, step);
    }
    true
}

pub unsafe fn set_frame_model(frame: usize, model: *const i8, model_type: i32, flag: i32) -> bool {
    if frame == 0 || model.is_null() || !unsafe { frame_registry::is_valid(frame) } {
        return false;
    }

    let ft = unsafe { frame_registry::frame_type(frame) };
    unsafe {
        match ft {
            FrameType::CModelFrame => {
                let f: CModelFrameAddModelFn = core::mem::transmute(addresses::get().frames.c_model_frame_add_model);
                f(frame, model, model_type);
                true
            }
            FrameType::CSpriteFrame => {
                let f: CSpriteFrameSetArtFn = core::mem::transmute(addresses::get().frames.c_sprite_frame_set_art);
                f(frame, model, model_type, flag);
                true
            }
            FrameType::CStatusBar => {
                let f: CStatusBarSetArtFn = core::mem::transmute(addresses::get().frames.c_status_bar_set_art);
                f(frame, model, model_type);
                true
            }
            _ => false,
        }
    }
}

pub unsafe fn set_frame_sprite_animate(frame: usize, primary_prop: i32, flags: i32) -> bool {
    if frame == 0 || unsafe { frame_registry::frame_type(frame) } != FrameType::CSpriteFrame {
        return false;
    }

    let get_sprite: CSpriteFrameGetSpriteFn =
        unsafe { core::mem::transmute(addresses::get().frames.c_sprite_frame_get_sprite) };
    let sprite = unsafe { get_sprite(frame) };
    if sprite == 0 {
        return false;
    }

    let prop = primary_prop;
    let set_anim: CSpriteUberSetAnimationFn =
        unsafe { core::mem::transmute(addresses::get().frames.c_sprite_uber_set_animation) };
    unsafe { set_anim(sprite, &prop as *const i32, 1, flags) };
    true
}

pub unsafe fn set_frame_all_points(frame: u32, relative: u32) -> bool {
    let Some(layout_frame) = (unsafe { frame_layout(frame) }) else {
        return false;
    };
    let Some(relative_layout) = (unsafe { frame_layout(relative) }) else {
        return false;
    };
    let f: CLayoutFrameSetAllPointsFn =
        unsafe { core::mem::transmute(addresses::get().frames.c_layout_frame_set_all_points) };
    unsafe { f(layout_frame, relative_layout, 1) };
    true
}

pub unsafe fn clear_frame_all_points(frame: u32) -> bool {
    let Some(layout_frame) = (unsafe { frame_layout(frame) }) else {
        return false;
    };
    let f: CLayoutFrameClearAllPointsFn =
        unsafe { core::mem::transmute(addresses::get().frames.c_layout_frame_clear_all_points) };
    unsafe { f(layout_frame, 1) };
    true
}

pub unsafe fn set_frame_abs_point(frame: u32, point: i32, x: f32, y: f32) -> bool {
    let Some(layout_frame) = (unsafe { frame_layout(frame) }) else {
        return false;
    };
    let f: CLayoutFrameSetPointAbsFn =
        unsafe { core::mem::transmute(addresses::get().frames.c_layout_frame_set_point_abs) };
    unsafe { f(layout_frame, point, x, y, 1) };
    true
}

pub unsafe fn set_frame_point(frame: u32, point: i32, rel_frame: u32, rel_point: i32, x: f32, y: f32) -> bool {
    let Some(layout_frame) = (unsafe { frame_layout(frame) }) else {
        return false;
    };
    let Some(rel_layout_frame) = (unsafe { frame_layout(rel_frame) }) else {
        return false;
    };
    let f: CLayoutFrameSetPointFn =
        unsafe { core::mem::transmute(addresses::get().frames.c_layout_frame_set_point) };
    unsafe { f(layout_frame, point, rel_layout_frame, rel_point, x, y, 1) };
    true
}

pub unsafe fn simple_font_string_set_text(frame: usize, text: *const i8) -> bool {
    if frame == 0 || text.is_null() {
        return false;
    }
    let f: CSimpleFontStringSetTextFn =
        unsafe { core::mem::transmute(addresses::get().frames.c_simple_font_string_set_text) };
    unsafe { f(frame, text) };
    true
}

pub unsafe fn text_frame_set_text(frame: usize, text: *const i8) -> bool {
    if frame == 0 || text.is_null() {
        return false;
    }
    let f: CTextFrameSetTextFn =
        unsafe { core::mem::transmute(addresses::get().frames.c_text_frame_set_text) };
    unsafe { f(frame, text) };
    true
}

pub unsafe fn destroy_frame(frame: usize) -> bool {
    if frame == 0 || !unsafe { frame_registry::is_valid(frame) } {
        return false;
    }
    if unsafe { frame_registry::is_simple(frame) } {
        unsafe { frame_show_hide(frame, false) };
    } else {
        let destroy: CFrameDestroyFn = unsafe { core::mem::transmute(addresses::get().frames.c_frame_destroy) };
        unsafe { destroy(frame, 1) };
    }
    true
}

pub unsafe fn set_frame_alpha(frame: usize, alpha: i32) -> bool {
    if frame == 0 || !unsafe { frame_registry::is_valid(frame) } {
        return false;
    }
    if unsafe { frame_registry::is_simple(frame) } {
        let set_alpha: CSimpleFrameSetAlphaFn =
            unsafe { core::mem::transmute(addresses::get().frames.c_simple_frame_set_alpha) };
        unsafe { set_alpha(frame, alpha) };
    } else if unsafe { frame_registry::get_layout(frame) } != Some(frame) {
        let set_alpha: CLayerSetAlphaFn =
            unsafe { core::mem::transmute(addresses::get().frames.c_layer_set_alpha) };
        unsafe { set_alpha(frame, alpha, 0) };
    }
    true
}

pub unsafe fn set_frame_text_color(frame: usize, color: u32) -> bool {
    if frame == 0 || !unsafe { frame_registry::is_valid(frame) } {
        return false;
    }
    let set_color: CTextFrameSetTextColorFn =
        unsafe { core::mem::transmute(addresses::get().frames.c_text_frame_set_text_color) };
    unsafe { set_color(frame, &color as *const u32) };
    true
}

pub unsafe fn set_frame_text_color_ex(frame: usize, color: u32, state_index: u32) -> bool {
    if frame == 0 || !unsafe { frame_registry::is_valid(frame) } {
        return false;
    }

    let ft = unsafe { frame_registry::frame_type(frame) };
    match ft {
        FrameType::CTextFrame | FrameType::CTimerTextFrame | FrameType::CListBoxItem => {
            match state_index {
                1 => unsafe { write_i32(frame + offsets::C_TEXT_FRAME_COLOR_HIGHLIGHT, color as i32) },
                2 => unsafe { write_i32(frame + offsets::C_TEXT_FRAME_COLOR_DISABLED, color as i32) },
                _ => {
                    let _ = unsafe { set_frame_text_color(frame, color) };
                }
            }
            true
        }
        FrameType::CGluePopupMenuWar3 | FrameType::CPopupMenu => {
            let child = unsafe { read_usize(frame + offsets::C_POPUP_MENU_TEXT_BUTTON) };
            child != 0 && unsafe { set_frame_text_color_ex(child, color, state_index) }
        }
        FrameType::CTextButtonFrame | FrameType::CGlueTextButtonWar3 => {
            let child = unsafe { read_usize(frame + offsets::C_TEXT_BUTTON_TEXT_FRAME) };
            child != 0 && unsafe { set_frame_text_color_ex(child, color, state_index) }
        }
        FrameType::CSimpleButton => {
            let child_index = state_index.saturating_add(3);
            if let Some(child) = unsafe { super::ops::functional_child(frame, child_index as i32) } {
                let _ = unsafe { super::ops::set_vertex_color(child, color) };
                true
            } else {
                false
            }
        }
        FrameType::CSimpleFontString => unsafe { super::ops::set_vertex_color(frame, color) },
        _ => false,
    }
}

pub unsafe fn command_button_data(button_index: u32, data_index: u32) -> u32 {
    if button_index > 11 {
        return 0;
    }

    let button = unsafe { origin_frame(1, button_index as i32) };
    if button == 0 {
        return 0;
    }

    let data = unsafe { read_usize(button + CCOMMAND_BUTTON_DATA) };
    if data == 0 {
        return 0;
    }

    let offset = match data_index {
        0 => CCOMMAND_BUTTON_DATA_A,
        1 => CCOMMAND_BUTTON_DATA_B,
        2 => CCOMMAND_BUTTON_DATA_C,
        _ => return 0,
    };

    unsafe { read_i32(data + offset) as u32 }
}

pub unsafe fn frame_by_name(name: &str, c_name: *const i8, create_context: u32) -> usize {
    if let Some(index) = parse_suffix_index(name, "CommandButton_") {
        return unsafe { origin_frame(1, index) };
    }
    if let Some(index) = parse_suffix_index(name, "InventoryButton_") {
        return unsafe { origin_frame(7, index) };
    }

    let ui = get_game_ui();
    let alias = match name {
        "MinimapSignalButton" => unsafe { origin_frame(9, 0) },
        "MiniMapTerrainButton" => unsafe { origin_frame(9, 1) },
        "MiniMapAllyButton" => unsafe { origin_frame(9, 2) },
        "MiniMapCreepButton" => unsafe { origin_frame(9, 3) },
        "FormationButton" if create_context == 0 => unsafe { origin_frame(9, 4) },
        "MinimapButtonBar" => {
            let button = unsafe { origin_frame(9, 0) };
            if button == 0 { 0 } else { unsafe { frame_registry::parent(button) } }
        }
        "MiniMapFrame" => unsafe { origin_frame(8, 0) },
        "CommandBarFrame" => unsafe { ui_field(ui, CGAME_UI_COMMAND_BAR) },
        "InventoryCoverTexture" => {
            let cover = unsafe { info_bar_field(ui, CINFO_BAR_INVENTORY_COVER) };
            if cover == 0 {
                0
            } else {
                let a = unsafe { read_usize(cover + 64) };
                if a == 0 { 0 } else { unsafe { read_usize(a + 12) } }
            }
        }
        "InventoryText" => unsafe { info_bar_field(ui, CINFO_BAR_INVENTORY_TEXT) },
        "SimpleInventoryBar" => unsafe { info_bar_field(ui, CINFO_BAR_INVENTORY_BAR) },
        "SimpleInventoryCover" => unsafe { info_bar_field(ui, CINFO_BAR_INVENTORY_COVER) },
        _ => 0,
    };
    if alias != 0 {
        return alias;
    }

    unsafe { c_frame_from_name(c_name, create_context as i32) }
}
