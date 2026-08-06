use wc3::game::damage::{DamageData, UnitFlags1};

use crate::addresses;
use crate::hooks as hook_manager;
use crate::logging;

use super::{hooks, natives, trigger_events, DamageEventData, DamageEventGuard};

type DealDamageFn = hooks::DealDamageHandler;
type DispatchDamagedEventFn = hooks::DispatchDamagedEventHandler;

const UNIT_FLAGS_1_OFFSET: usize = 0x164;

unsafe extern "thiscall" fn deal_damage(
    unit: usize,
    damage: *mut f32,
    data: *mut DamageData,
    a4: i32,
    a5: i32,
) -> *mut f32 {
    if unit != 0 {
        let flags = UnitFlags1(unsafe {
            ((unit + UNIT_FLAGS_1_OFFSET) as *const u32).read_unaligned()
        });
        if flags.contains(UnitFlags1::INVULNERABLE) {
            if !damage.is_null() {
                unsafe { damage.write(0.0) };
            }
            return damage;
        }
    }

    let _guard = DamageEventGuard::push(DamageEventData {
        target: unit,
        data,
    });

    unsafe { trigger_events::dispatch_damaging(unit) };

    let trampoline = hook_manager::trampoline(addresses::get().damage.deal_damage)
        .expect("damage deal trampoline missing");
    let original: DealDamageFn = unsafe { core::mem::transmute(trampoline) };
    unsafe { original(unit, damage, data, a4, a5) }
}

unsafe extern "thiscall" fn dispatch_damaged_event(
    unit: usize,
    damage: *mut f32,
    source: usize,
) {
    if let Some(event) = super::current_event() {
        let has_player = unsafe { trigger_events::dispatch_damaged(unit) };
        if has_player && !damage.is_null() && !event.data.is_null() {
            unsafe { damage.write((*event.data).amount) };
        }
    }

    let trampoline =
        hook_manager::trampoline(addresses::get().damage.dispatch_damaged_event)
            .expect("damage dispatch trampoline missing");
    let original: DispatchDamagedEventFn =
        unsafe { core::mem::transmute(trampoline) };
    unsafe { original(unit, damage, source) };
}

pub fn install() -> crate::error::Result<()> {
    hook_manager::install(hooks::deal_damage(deal_damage))?;
    hook_manager::install(hooks::dispatch_damaged_event(
        dispatch_damaged_event,
    ))?;
    hook_manager::install(hooks::get_event_damage(
        natives::get_event_damage,
    ))?;
    hook_manager::install(hooks::get_event_damage_source(
        natives::get_event_damage_source,
    ))?;
    hook_manager::install(hooks::set_event_damage(
        natives::set_event_damage,
    ))?;
    hook_manager::install(hooks::trigger_register_unit_event(
        trigger_events::trigger_register_unit_event,
    ))?;
    hook_manager::install(hooks::trigger_register_player_unit_event(
        trigger_events::trigger_register_player_unit_event,
    ))?;

    logging::info("natives::damage: hooks installed");
    Ok(())
}
