use core::ffi::c_void;
use std::ffi::CString;

use wc3::game::damage::{
    AttackFlags, AttackType, DamageType, DamageTypeIndex, WeaponSound,
};
use wc3::game::handle;

use crate::addresses;
use crate::hooks as hook_manager;
use crate::{engines, logging};

const EVENT_UNIT_DAMAGED: i32 = 52;
const EVENT_PLAYER_UNIT_DAMAGED: i32 = 308;
const EVENT_UNIT_DAMAGING: i32 = 314;
const EVENT_PLAYER_UNIT_DAMAGING: i32 = 315;

type GetEventIdFn = unsafe extern "C" fn() -> i32;
type GetEventDamageFn = unsafe extern "C" fn() -> u32;
type GetEventDamageSourceFn = unsafe extern "C" fn() -> u32;
type SetEventDamageFn = unsafe extern "C" fn(*const f32);

#[inline]
fn event_id() -> i32 {
    let function: GetEventIdFn =
        unsafe { core::mem::transmute(addresses::get().jass.get_trigger_event_id) };
    unsafe { function() }
}

#[inline]
fn is_custom_damage_event(id: i32) -> bool {
    matches!(
        id,
        EVENT_PLAYER_UNIT_DAMAGED
            | EVENT_UNIT_DAMAGING
            | EVENT_PLAYER_UNIT_DAMAGING
    )
}

#[inline]
fn is_damage_read_event(id: i32) -> bool {
    id == EVENT_UNIT_DAMAGED || is_custom_damage_event(id)
}

#[inline]
fn is_damage_write_event(id: i32) -> bool {
    matches!(id, EVENT_UNIT_DAMAGING | EVENT_PLAYER_UNIT_DAMAGING)
}

#[inline]
fn data() -> Option<*mut wc3::game::damage::DamageData> {
    let data = super::current_event()?.data;
    (!data.is_null()).then_some(data)
}

pub unsafe extern "C" fn get_event_damage() -> u32 {
    if is_custom_damage_event(event_id()) {
        if let Some(data) = data() {
            return unsafe { (*data).amount.to_bits() };
        }
    }

    let trampoline = hook_manager::trampoline(addresses::get().damage.get_event_damage)
        .expect("GetEventDamage trampoline missing");
    let original: GetEventDamageFn = unsafe { core::mem::transmute(trampoline) };
    unsafe { original() }
}

pub unsafe extern "C" fn get_event_damage_source() -> u32 {
    if is_custom_damage_event(event_id()) {
        if let Some(data) = data() {
            let source = unsafe { (*data).source };
            if source != 0 {
                return unsafe { handle::agent_to_handle(source) };
            }
        }
    }

    let trampoline =
        hook_manager::trampoline(addresses::get().damage.get_event_damage_source)
            .expect("GetEventDamageSource trampoline missing");
    let original: GetEventDamageSourceFn =
        unsafe { core::mem::transmute(trampoline) };
    unsafe { original() }
}

pub unsafe extern "C" fn set_event_damage(amount: *const f32) {
    if is_custom_damage_event(event_id()) {
        if let (Some(data), Some(amount)) = (data(), unsafe { amount.as_ref() }) {
            unsafe { (*data).amount = *amount };
            return;
        }
    }

    let trampoline =
        hook_manager::trampoline(addresses::get().damage.blz_set_event_damage)
            .expect("BlzSetEventDamage trampoline missing");
    let original: SetEventDamageFn = unsafe { core::mem::transmute(trampoline) };
    unsafe { original(amount) };
}

pub unsafe extern "C" fn get_event_damage_target() -> u32 {
    if !is_damage_read_event(event_id()) {
        return 0;
    }

    let Some(event) = super::current_event() else {
        return 0;
    };

    if event.target == 0 {
        0
    } else {
        unsafe { handle::agent_to_handle(event.target) }
    }
}

pub unsafe extern "C" fn get_event_attack_type() -> u32 {
    if !is_damage_read_event(event_id()) {
        return AttackType::NONE.0;
    }

    data()
        .map(|data| unsafe { (*data).attack_type.0 })
        .unwrap_or(AttackType::NONE.0)
}

pub unsafe extern "C" fn get_event_damage_type() -> u32 {
    if !is_damage_read_event(event_id()) {
        return DamageTypeIndex::UNKNOWN.0;
    }

    data()
        .map(|data| unsafe { (*data).damage_types.0.trailing_zeros() })
        .unwrap_or(DamageTypeIndex::UNKNOWN.0)
}

pub unsafe extern "C" fn get_event_weapon_type() -> u32 {
    if !is_damage_read_event(event_id()) {
        return WeaponSound::UNKNOWN.0;
    }

    data()
        .map(|data| unsafe { (*data).weapon_sound.0 })
        .unwrap_or(WeaponSound::UNKNOWN.0)
}

pub unsafe extern "C" fn get_event_is_attack() -> u32 {
    if !is_damage_read_event(event_id()) {
        return 0;
    }

    data()
        .map(|data| unsafe {
            (*data).attack_flags.contains(AttackFlags::ATTACK) as u32
        })
        .unwrap_or(0)
}

pub unsafe extern "C" fn set_event_attack_type(value: u32) -> u32 {
    if !is_damage_write_event(event_id()) {
        return 0;
    }

    let Some(data) = data() else {
        return 0;
    };

    unsafe { (*data).attack_type = AttackType(value) };
    1
}

pub unsafe extern "C" fn set_event_damage_type(value: u32) -> u32 {
    if !is_damage_write_event(event_id()) {
        return 0;
    }

    let Some(data) = data() else {
        return 0;
    };

    unsafe { (*data).damage_types = DamageType(1u32.wrapping_shl(value)) };
    1
}

pub unsafe extern "C" fn set_event_weapon_type(value: u32) -> u32 {
    if !is_damage_write_event(event_id()) {
        return 0;
    }

    let Some(data) = data() else {
        return 0;
    };

    unsafe { (*data).weapon_sound = WeaponSound(value) };
    1
}

fn register(name: &str, signature: &str, function: *const c_void) {
    let name = CString::new(name).expect("static native name contains NUL");
    let signature =
        CString::new(signature).expect("static native signature contains NUL");

    if let Err(error) = engines::request_plugin_native(name, signature, function) {
        logging::error(&format!("damage: native registration failed: {error}"));
    }
}

pub fn register_natives() {
    let natives = [
        (
            "BlzSetEventDamage",
            "(R)V",
            set_event_damage as *const c_void,
        ),
        (
            "BlzGetEventDamageTarget",
            "()Hunit;",
            get_event_damage_target as *const c_void,
        ),
        (
            "BlzGetEventAttackType",
            "()Hattacktype;",
            get_event_attack_type as *const c_void,
        ),
        (
            "BlzGetEventDamageType",
            "()Hdamagetype;",
            get_event_damage_type as *const c_void,
        ),
        (
            "BlzGetEventWeaponType",
            "()Hweapontype;",
            get_event_weapon_type as *const c_void,
        ),
        (
            "BlzSetEventAttackType",
            "(Hattacktype;)B",
            set_event_attack_type as *const c_void,
        ),
        (
            "BlzSetEventDamageType",
            "(Hdamagetype;)B",
            set_event_damage_type as *const c_void,
        ),
        (
            "BlzSetEventWeaponType",
            "(Hweapontype;)B",
            set_event_weapon_type as *const c_void,
        ),
        (
            "BlzGetEventIsAttack",
            "()B",
            get_event_is_attack as *const c_void,
        ),
    ];

    for (name, signature, function) in natives {
        register(name, signature, function);
    }
}
