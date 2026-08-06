//! JASS getter-inline hooks that delegate to `crate::triggers::resolve`.
//!
//! We hook Blizzard's own `GetTriggerPlayer` / `GetTriggeringTrigger` /
//! `GetTriggerEventId` natives. Each hook body asks the shared trigger
//! override stack (in the `wc3` crate) whether any active override answers
//! the getter; on `None` we tail-call the trampoline so the game returns
//! its usual value.
//!
//! Extender-invented getters (`BlzGetTriggerSyncPrefix`, `BlzGetTriggerFrame`,
//! …) live in their own modules and consult the same stack directly — they
//! don't hook, they *are* the native.

use crate::addresses;
use crate::hooks as hook_manager;
use crate::logging;

use crate::triggers as triggers;

type GetTriggerPlayerFn = unsafe extern "C" fn() -> u32;
type GetTriggeringTriggerFn = unsafe extern "C" fn() -> u32;
type GetTriggerEventIdFn = unsafe extern "C" fn() -> i32;

unsafe extern "C" fn get_trigger_player_hook() -> u32 {
    if let Some(p) = triggers::resolve(|o| o.triggering_player()) {
        return p;
    }

    let tramp = hook_manager::trampoline(addresses::get().jass.get_trigger_player)
        .expect("GetTriggerPlayer trampoline missing");
    let original: GetTriggerPlayerFn = unsafe { core::mem::transmute(tramp) };
    unsafe { original() }
}

unsafe extern "C" fn get_triggering_trigger_hook() -> u32 {
    if let Some(t) = triggers::resolve(|o| o.triggering_trigger()) {
        return t;
    }

    let tramp = hook_manager::trampoline(addresses::get().jass.get_triggering_trigger)
        .expect("GetTriggeringTrigger trampoline missing");
    let original: GetTriggeringTriggerFn = unsafe { core::mem::transmute(tramp) };
    unsafe { original() }
}

unsafe extern "C" fn get_trigger_event_id_hook() -> i32 {
    if let Some(id) = triggers::resolve(|o| o.trigger_event_id()) {
        return id;
    }

    let tramp = hook_manager::trampoline(addresses::get().jass.get_trigger_event_id)
        .expect("GetTriggerEventId trampoline missing");
    let original: GetTriggerEventIdFn = unsafe { core::mem::transmute(tramp) };
    unsafe { original() }
}

pub fn install() -> crate::error::Result<()> {
    use wc3::InlineHook;

    let addrs = addresses::get();
    hook_manager::install(InlineHook::new(
        "custom_get_trigger_player",
        addrs.jass.get_trigger_player,
        get_trigger_player_hook as *const () as usize,
    ))?;

    hook_manager::install(InlineHook::new(
        "custom_get_triggering_trigger",
        addrs.jass.get_triggering_trigger,
        get_triggering_trigger_hook as *const () as usize,
    ))?;

    hook_manager::install(InlineHook::new(
        "custom_get_trigger_event_id",
        addrs.jass.get_trigger_event_id,
        get_trigger_event_id_hook as *const () as usize,
    ))?;

    logging::info("jass::custom_triggers: hooks installed");
    Ok(())
}
