//! Custom trigger interfaces and helpers.
//!
//! `EngineOverride` trait and `custom_trigger!` macro live here as pure,
//! stateless definitions. Runtime state (the trigger stack and `emit`) lives
//! in `wc3sys::triggers`.

pub mod overrides;
mod macros;

pub use overrides::EngineOverride;

use crate::jass::raw;

/// Create a trigger whose sole action is `action_code`.
pub fn create_with_action(action_code: u32) -> Option<u32> {
    if action_code == 0 {
        return None;
    }

    let trigger = raw::create_trigger();
    if trigger == 0 {
        return None;
    }

    if raw::trigger_add_action(trigger, action_code) == 0 {
        raw::destroy_trigger(trigger);
        return None;
    }

    Some(trigger)
}

/// Destroy a trigger created by [`create_with_action`].
pub fn destroy(trigger_handle: u32) {
    raw::destroy_trigger(trigger_handle);
}
