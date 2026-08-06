//! `CAgent` â€” the root of WC3's COM-like agent hierarchy.
//!
//! Every object exposed to JASS scripts (units, items, destructables,
//! triggers, â€¦) derives from `CAgent`.  The common prefix is a 32â€‘byte
//! block containing a vtable pointer, a reference count, a `Key`, and
//! three reserved fields.

use super::ce_ported::key::Key;

// ---------------------------------------------------------------------------
// Flags
// ---------------------------------------------------------------------------

/// Perâ€‘agent behavioural flags used across the agent hierarchy.
#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentWar3Flags {
    None        = 0,
    Hidden      = 1,
    Invulnerable = 8,
    PowerUp     = 0x800,
    Pawnable    = 0x2000,
}

// ---------------------------------------------------------------------------
// Virtual function table
// ---------------------------------------------------------------------------

/// `CAgent`'s virtual function table â€” 24 function pointers.
///
/// Slots are named after the C# decompilation; methods marked `Method5`
/// through `Method21` / `Method23` are of unknown purpose and kept as
/// opaque `usize` fields so the layout stays correct.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct CAgentVTable {
    pub complete_object_destructor: usize,
    pub deleting_destructor:        usize,
    pub register_event:             usize,
    pub filter_event:               usize,
    pub dispatch_event:             usize,
    pub method_5:                   usize,
    pub method_6:                   usize,
    pub get_type_id:                usize,
    pub method_8:                   usize,
    pub method_9:                   usize,
    pub method_10:                  usize,
    pub method_11:                  usize,
    pub method_12:                  usize,
    pub method_13:                  usize,
    pub method_14:                  usize,
    pub method_15:                  usize,
    pub method_16:                  usize,
    pub method_17:                  usize,
    pub method_18:                  usize,
    pub method_19:                  usize,
    pub method_20:                  usize,
    pub method_21:                  usize,
    pub get_type_name:              usize,
    pub method_23:                  usize,
}

// ---------------------------------------------------------------------------
// Core struct
// ---------------------------------------------------------------------------

/// The 32â€‘byte agent header present at the top of every scriptâ€‘visible
/// object.
///
/// `CAgent` is rarely used directly â€” concrete types (`CUnit`, `CItem`,
/// `CTriggerWar3`, â€¦) embed it as their first field so they can be cast
/// to `*mut CAgent` for handle creation and lifecycle management.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct CAgent {
    /// Pointer to the virtual function table.
    pub virtual_functions: *const CAgentVTable,

    /// Reference count managed by the engine's handle system.
    pub reference_count: i32,

    /// Reserved â€” purpose unknown.
    pub field_08: usize,

    /// Agent identity key used for lookups.
    pub key: Key,

    /// Reserved.
    pub field_14: usize,

    /// Reserved.
    pub field_18: usize,

    /// Reserved.
    pub field_1c: usize,
}

// Compileâ€‘time size sanity check.  If this fires, the struct layout
// drifted from the C# original (`LayoutKind.Sequential, Size = 32`).
const _: () = {
    if core::mem::size_of::<CAgent>() != 0x20 {
        panic!("CAgent must be 32 bytes");
    }
};
