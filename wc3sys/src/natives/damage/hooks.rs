use wc3::game::damage::DamageData;
use wc3::InlineHook;

use crate::addresses;

pub type DealDamageHandler = unsafe extern "thiscall" fn(
    usize,
    *mut f32,
    *mut DamageData,
    i32,
    i32,
) -> *mut f32;
pub type DispatchDamagedEventHandler =
    unsafe extern "thiscall" fn(usize, *mut f32, usize);
pub type GetEventDamageHandler = unsafe extern "C" fn() -> u32;
pub type GetEventDamageSourceHandler = unsafe extern "C" fn() -> u32;
pub type SetEventDamageHandler = unsafe extern "C" fn(*const f32);
pub type TriggerRegisterUnitEventHandler =
    unsafe extern "C" fn(u32, u32, i32) -> u32;
pub type TriggerRegisterPlayerUnitEventHandler =
    unsafe extern "C" fn(u32, u32, i32, u32) -> u32;

fn hook(name: &'static str, target: usize, handler: usize) -> InlineHook {
    InlineHook::new(name, target, handler)
}

pub fn deal_damage(handler: DealDamageHandler) -> InlineHook {
    hook(
        "damage_deal_damage",
        addresses::get().damage.deal_damage,
        handler as *const () as usize,
    )
}

pub fn dispatch_damaged_event(handler: DispatchDamagedEventHandler) -> InlineHook {
    hook(
        "damage_dispatch_damaged_event",
        addresses::get().damage.dispatch_damaged_event,
        handler as *const () as usize,
    )
}

pub fn get_event_damage(handler: GetEventDamageHandler) -> InlineHook {
    hook(
        "damage_get_event_damage",
        addresses::get().damage.get_event_damage,
        handler as *const () as usize,
    )
}

pub fn get_event_damage_source(handler: GetEventDamageSourceHandler) -> InlineHook {
    hook(
        "damage_get_event_damage_source",
        addresses::get().damage.get_event_damage_source,
        handler as *const () as usize,
    )
}

pub fn set_event_damage(handler: SetEventDamageHandler) -> InlineHook {
    hook(
        "damage_set_event_damage",
        addresses::get().damage.blz_set_event_damage,
        handler as *const () as usize,
    )
}

pub fn trigger_register_unit_event(
    handler: TriggerRegisterUnitEventHandler,
) -> InlineHook {
    hook(
        "damage_trigger_register_unit_event",
        addresses::get().damage.trigger_register_unit_event,
        handler as *const () as usize,
    )
}

pub fn trigger_register_player_unit_event(
    handler: TriggerRegisterPlayerUnitEventHandler,
) -> InlineHook {
    hook(
        "damage_trigger_register_player_unit_event",
        addresses::get().damage.trigger_register_player_unit_event,
        handler as *const () as usize,
    )
}
