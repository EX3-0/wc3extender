//! State-holding trigger stack and dispatch.
//!
//! Owns the active trigger override stack. `emit` pushes a context onto the
//! stack, executes the trigger through the game engine, and pops on drop.
//! JASS getter hooks consult `resolve` or `resolve_custom` which checks
//! **only the topmost (currently active) trigger context**.

use core::ffi::c_void;
use std::sync::Mutex;

use wc3::addresses;
use wc3::jass::raw;
use wc3::triggers::EngineOverride;

type BoxedOverride = Box<dyn EngineOverride + Send + Sync>;

/// Active stack of trigger contexts.
static STACK: Mutex<Vec<BoxedOverride>> = Mutex::new(Vec::new());

/// RAII handle that pops the stack on scope exit.
pub struct Guard;

impl Guard {
    pub fn push(entry: BoxedOverride) -> Self {
        STACK.lock().unwrap().push(entry);
        Guard
    }
}

impl Drop for Guard {
    fn drop(&mut self) {
        STACK.lock().unwrap().pop();
    }
}

/// Query the currently active trigger context for a Blizzard getter method.
/// Inspects **only the top of the stack** (the executing trigger).
pub fn resolve<T, F>(f: F) -> Option<T>
where
    F: FnOnce(&dyn EngineOverride) -> Option<T>,
{
    let stack = STACK.lock().unwrap();
    stack.last().and_then(|entry| f(entry.as_ref()))
}

/// Query the currently active trigger context for a custom getter by string name.
/// Inspects **only the top of the stack** (the executing trigger).
pub fn resolve_custom(name: &'static str) -> Option<*const c_void> {
    let stack = STACK.lock().unwrap();
    stack.last().and_then(|entry| entry.get_custom(name))
}

/// Fire `trigger_handle` with `ctx` as the active override context bag.
///
/// Pushes `ctx` onto the stack, executes the trigger, and pops on return.
pub fn emit<T>(trigger_handle: u32, ctx: T)
where
    T: EngineOverride + Send + Sync + 'static,
{
    let _guard = Guard::push(Box::new(ctx));

    let addrs = addresses::get();

    let is_enabled: bool = unsafe {
        let f: raw::IsTriggerEnabledFn =
            core::mem::transmute(addrs.jass.is_trigger_enabled);
        f(trigger_handle) != 0
    };
    if !is_enabled {
        return;
    }

    let evaluate_ok: bool = unsafe {
        let f: raw::TriggerEvaluateFn =
            core::mem::transmute(addrs.jass.trigger_evaluate);
        f(trigger_handle) != 0
    };
    if !evaluate_ok {
        return;
    }

    unsafe {
        let f: raw::TriggerExecuteFn =
            core::mem::transmute(addrs.jass.trigger_execute);
        f(trigger_handle);
    }
}
