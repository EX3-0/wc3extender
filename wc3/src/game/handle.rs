//! Agent <-> JASS handle conversions.
//!
//! Every agent-backed JASS type (units, items, destructables, ...) needs
//! `CAgent* -> handle` for returning values to script, and the reverse
//! `handle -> CAgent*` for resolving arguments.  Both paths are
//! thin wrappers around engine functions kept in the address table.

use crate::addresses;

use super::ce_ported::game_state;
use super::ce_ported::game_war3;

// -- signature of the engine's GetAgentFromHandle (v1.29) --------------

type GetAgentFromHandleFn = unsafe extern "cdecl" fn(handle: u32) -> usize;

/// Convert a JASS handle into its backing `CAgent*` (or `null` if invalid /
/// not an agent-backed handle).
#[inline]
pub unsafe fn agent_from_handle(handle: u32) -> usize {
    if handle == 0 {
        return 0;
    }

    let f: GetAgentFromHandleFn =
        unsafe { core::mem::transmute(addresses::get().agent.get_agent_from_handle) };
    unsafe { f(handle) }
}

/// Convert a `CAgent*` into a JASS handle.  Returns 0 if the agent pointer
/// or the current game-state pointer is null.
#[inline]
pub unsafe fn agent_to_handle(agent: usize) -> u32 {
    let gs = unsafe { game_war3::current_game_state() };
    unsafe { game_state::create_handle(gs, agent, 0) }
}
