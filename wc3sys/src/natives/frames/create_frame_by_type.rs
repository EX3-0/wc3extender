//! `BlzCreateFrameByType` â€” create a frame from an explicit engine frame-type
//! name (e.g. "BACKDROP", "TEXT", "BUTTON") plus an optional inherits-from
//! template, instead of looking a template up by name in the FDF registry.
//!
//! Ported from W3CE `CFrame.CreateFrameByType` (Frame.cs:1897). Kept as its own
//! module deliberately â€” it does NOT live in the `ce_ported/frames.rs` godfile,
//! so the eventual un-godfiling has a clean seam here already.
//!
//! JASS ABI: `(SSHframehandle;SI)Hframehandle;`
//!   arg0 typeName  : string  (engine frame-type name, case-insensitive)
//!   arg1 name      : string  (frame name, may be empty)
//!   arg2 owner     : framehandle (parent; 0/invalid => no parent)
//!   arg3 inherits  : string  (template to inherit from, may be empty)
//!   arg4 createCtx : int

use core::ffi::c_void;
use std::ffi::CString;

use crate::addresses;
use crate::engines;
use crate::logging;

use super::frame_registry;
use super::structs::CFrame;

use wc3::frames::create_by_type as create_by_type_logic;

// ---- engine call signatures -------------------------------------------------

// Mints a fresh template node for a frame type. The per-type factory address is
// the W3CE `HandlerOffset`; calling it returns an IntPtr to a template node.
type FrameTypeHandlerFn = unsafe extern "C" fn() -> usize;

// Raw.CFrame__Create(node, parent, a3=0, a4=0, createContext, scratch[10]) -> CFrame*
type CFrameCreateFn =
    unsafe extern "C" fn(usize, *mut CFrame, i32, i32, i32, *mut i32) -> *mut CFrame;

// Raw.CSimpleFrame__Create(node, parent, createContext) -> CSimpleFrame*
type CSimpleFrameCreateFn = unsafe extern "C" fn(usize, *mut c_void, i32) -> *mut c_void;

// BASEFRAMEHASHNODE_HASHKEY_STR__Ptr(table, str) -> node ptr
type BaseFrameHashNodeHashKeyStrFn =
    unsafe extern "thiscall" fn(usize, *const i8) -> usize;

// BASEFRAMEHASHNODE_Inherit(node, inheritsNode)
type BaseFrameHashNodeInheritFn =
    unsafe extern "thiscall" fn(usize, usize) -> usize;

// ---- helpers ----------------------------------------------------------------


/// Resolve a JASS string arg (native-string handle, passed as u32) to an owned
/// String. Returns None for null/empty.
fn string_arg(handle: u32) -> Option<String> {
    let s = crate::jass::raw::native_string_to_str(handle as usize)?;
    if s.is_empty() { None } else { Some(s) }
}

// ---- native -----------------------------------------------------------------

pub unsafe extern "C" fn blz_create_frame_by_type(
    type_name_handle: u32,
    name_handle: u32,
    owner_handle: u32,
    inherits_handle: u32,
    create_context: u32,
) -> u32 {
    let create_context = create_context as i32;

    let Some(type_name) = string_arg(type_name_handle) else {
        return 0;
    };
    let name = string_arg(name_handle);
    let inherits = string_arg(inherits_handle);

    // Invalid owner => no parent.
    let mut owner = owner_handle as usize;
    if owner != 0 && !unsafe { frame_registry::is_valid(owner) } {
        owner = 0;
    }

    // typeName -> per-type factory. Unknown / not-constructible => bail.
    let Some(handler_ea) = create_by_type_logic::handler_ea_for(&type_name) else {
        logging::warn(&format!(
            "[frames] BlzCreateFrameByType: type '{type_name}' is not constructible-by-type"
        ));
        return 0;
    };

    // Mint a fresh template node for this type.
    let node = unsafe {
        let handler: FrameTypeHandlerFn = core::mem::transmute(handler_ea);
        handler()
    };
    if node == 0 {
        return 0;
    }

    let addrs = addresses::get();

    // Inherit-from handling.
    if let Some(inherits_name) = inherits.as_deref() {
        if let Ok(c_inherits) = CString::new(inherits_name) {
            let lookup: BaseFrameHashNodeHashKeyStrFn =
                unsafe { core::mem::transmute(addrs.frames.base_frame_hashnode_hashkey_str) };
            let inherit_node = unsafe {
                lookup(addrs.frames.frame_hash_node_table, c_inherits.as_ptr())
            };
            if inherit_node != 0 {
                if unsafe { create_by_type_logic::can_inherit_from(node, inherit_node) } {
                    unsafe {
                        create_by_type_logic::mark_node_inherited(node);
                        let inherit: BaseFrameHashNodeInheritFn =
                            core::mem::transmute(addrs.frames.base_frame_hashnode_inherit);
                        inherit(node, inherit_node);
                    }
                } else {
                    logging::error(&format!(
                        "[frames] BlzCreateFrameByType: '{type_name}' cannot inherit from '{inherits_name}': conflicting types"
                    ));
                }
            }
        }
    }

    // Copy the frame name into the node (+28). The incoming JASS string arg is
    // already a native-string pointer, which CopyNativeString expects as source.
    if name.is_some() && name_handle != 0 {
        type CopyNativeStringFn = unsafe extern "thiscall" fn(usize, usize) -> i32;
        let copy: CopyNativeStringFn =
            unsafe { core::mem::transmute(addrs.frames.copy_native_string) };
        unsafe { copy(node + create_by_type_logic::NODE_NAME_NATIVE_STRING, name_handle as usize) };
    }

    // Complex vs simple branch on node flags bit 2.
    let is_complex = unsafe { create_by_type_logic::node_is_complex(node) };

    let result: usize = if is_complex {
        let parent: *mut CFrame = if owner == 0 || unsafe { create_by_type_logic::owner_is_simple(owner) } {
            core::ptr::null_mut()
        } else {
            owner as *mut CFrame
        };
        let mut scratch = [0i32; 10];
        let create: CFrameCreateFn = unsafe { core::mem::transmute(addrs.frames.c_frame_create) };
        let frame = unsafe {
            create(node, parent, 0, 0, create_context, scratch.as_mut_ptr())
        };
        // NOTE: W3CE adds frame flag 64 here when the owner is a simple frame
        // with the UNCLAMPED layer style. That fixup is intentionally omitted:
        // the exact flag offset/semantic on the created CFrame is unverified and
        // a wrong write corrupts the frame. Core creation works without it; this
        // only affects unclamped-layer parenting edge cases. TODO: verify + add.
        frame as usize
    } else {
        // Simple branch: drop owner if it's a layout or not a simple frame.
        if owner != 0 && (unsafe { create_by_type_logic::owner_is_layout(owner) } || !unsafe { create_by_type_logic::owner_is_simple(owner) }) {
            owner = 0;
        }
        let create: CSimpleFrameCreateFn =
            unsafe { core::mem::transmute(addrs.frames.c_simple_frame_create) };
        let frame = unsafe { create(node, owner as *mut c_void, create_context) };
        frame as usize
    };

    logging::info(&format!(
        "[frames] BlzCreateFrameByType: type='{type_name}' name={:?} inherits={:?} owner=0x{owner:x} complex={is_complex} -> 0x{result:x}",
        name, inherits
    ));

    result as u32
}

pub fn register_custom_natives() {
    let natives = [
        (
            "BlzCreateFrameByType",
            "(SSHframehandle;SI)Hframehandle;",
            blz_create_frame_by_type as *const c_void,
        ),
        (
            "CreateFrameByType",
            "(SSHframehandle;SI)Hframehandle;",
            blz_create_frame_by_type as *const c_void,
        ),
    ];

    for (name, sig, func) in natives {
        let c_name = CString::new(name).unwrap();
        let c_sig = CString::new(sig).unwrap();
        match engines::request_plugin_native(c_name, c_sig, func) {
            Ok(_) => logging::info(&format!("frames: queued {name} for registration")),
            Err(e) => logging::error(&format!("frames: failed to queue {name}: {e}")),
        }
    }
}
