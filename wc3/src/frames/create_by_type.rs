//! Pure support for `BlzCreateFrameByType`.
//!
//! This module owns the template-node field offsets and the frame type name to
//! constructible engine handler table. The wc3sys native wrapper is responsible
//! for JASS marshalling, logging, and invoking engine functions.

use crate::addresses;
use crate::memory::{read_i32, write_i32};

// W3CE Frame.cs:1897 template-node offsets.
pub const NODE_NAME_NATIVE_STRING: usize = 28;
pub const NODE_TYPE_INDEX: usize = 44;
pub const NODE_INHERITED_FLAG: usize = 52;
pub const NODE_FLAGS: usize = 72;

/// Return the rebased engine factory for a constructible frame type name.
///
/// Names are matched case-insensitively. Several names share one factory.
/// Source: W3CE FrameRegistry.cs HandlerOffset column.
pub fn handler_ea_for(name: &str) -> Option<usize> {
    let static_ea = handler_static_ea_for(name)?;
    Some(addresses::rebase(addresses::get().base, static_ea))
}

pub fn handler_static_ea_for(name: &str) -> Option<usize> {
    let n = name.to_ascii_uppercase();
    let ea = match n.as_str() {
        "BACKDROP" => 0x856A70,
        "BUTTON" | "GLUEBUTTON" => 0x856860,
        "EDITBOX" | "GLUEEDITBOX" => 0x856BF0,
        "FRAME" => 0x856760,
        "HIGHLIGHT" => 0x855D00,
        "MESSAGE" => 0x856970,
        "MODEL" => 0x855DB0,
        "SIMPLEBUTTON" => 0x8562B0,
        "SIMPLEFRAME" => 0x8561B0,
        "SIMPLEMESSAGEFRAME" => 0x856430,
        "SLIDER" => 0x856C70,
        "SPRITE" => 0x8569F0,
        "TEXTAREA" => 0x856030,
        "TEXTBUTTON" | "GLUETEXTBUTTON" => 0x856AF0,
        "TEXT" | "TIMERTEXT" => 0x8568F0,
        "GLUECHECKBOX" | "CHECKBOX" => 0x856B70,
        "GLUEPOPUPMENU" | "POPUPMENU" => 0x855F30,
        "SIMPLESTATUSBAR" => 0x8563B0,
        "STATUSBAR" => 0x855C00,
        "LISTBOX" => 0x855C80,
        _ => return None,
    };
    Some(ea)
}

pub unsafe fn node_type_index(node: usize) -> i32 {
    unsafe { read_i32(node + NODE_TYPE_INDEX) }
}

pub unsafe fn node_flags(node: usize) -> i32 {
    unsafe { read_i32(node + NODE_FLAGS) }
}

pub unsafe fn mark_node_inherited(node: usize) {
    unsafe { write_i32(node + NODE_INHERITED_FLAG, 1) };
}

pub unsafe fn node_is_complex(node: usize) -> bool {
    unsafe { node_flags(node) & 2 != 0 }
}

pub unsafe fn can_inherit_from(node: usize, inherits_node: usize) -> bool {
    let type_index = unsafe { node_type_index(node) };
    let inherit_flags = unsafe { node_flags(inherits_node) };

    type_index >= 0
        && type_index < 32
        && (inherit_flags & (1 << type_index)) != 0
}


pub unsafe fn owner_is_simple(owner: usize) -> bool {
    owner != 0 && unsafe { super::frame_registry::is_simple(owner) }
}

pub unsafe fn owner_is_layout(owner: usize) -> bool {
    if owner == 0 {
        return false;
    }
    unsafe { super::frame_registry::get_layout(owner) == Some(owner) }
}

pub unsafe fn owner_is_valid_simple(owner: usize) -> bool {
    owner != 0
        && unsafe { super::frame_registry::is_valid(owner) }
        && unsafe { super::frame_registry::is_simple(owner) }
}

