use core::ffi::c_void;
use std::ffi::CString;

use crate::{addresses, engines, logging};

const VT_CONFIG: usize = 0x32C;
const VT_BASE_BIND: usize = 0x328;
const VISUAL_REFRESH_STATIC: usize = 0x6F6C30;

use crate::game::raw::{unit_handle_to_cunit, RawUnit};
type RawEffect = usize;

type UnitFindEffectFn = unsafe extern "thiscall" fn(
    unit: RawUnit,
    rawcode: u32,
    alias_match: i32,
    compare_stored_rawcode: i32,
    include_normal: i32,
    include_hidden: i32,
) -> RawEffect;

type CreateCbufEffectFn = unsafe extern "thiscall" fn(
    out_slot: *mut RawEffect,
    a2: i32,
    a3: i32,
    a4: i32,
) -> *mut RawEffect;

type NotifyEffectChangedFn = unsafe extern "thiscall" fn(unit: RawUnit, effect: RawEffect) -> i32;

type EffectConfigFn = unsafe extern "thiscall" fn(
    effect: RawEffect,
    config: *const u8,
) -> i32;

type EffectBaseBindFn = unsafe extern "thiscall" fn(
    effect: RawEffect,
    target: RawUnit,
    duration: *const f32,
    show_art: i32,
) -> i32;


type EffectVisualRefreshFn = unsafe extern "thiscall" fn(
    effect: RawEffect,
    config: *const u8,
    duration: *const f32,
) -> i32;

unsafe fn vfunc<T>(object: usize, offset: usize) -> T {
    let vtable = unsafe { (object as *const usize).read_unaligned() };
    let target = unsafe { ((vtable + offset) as *const usize).read_unaligned() };
    unsafe { core::mem::transmute_copy::<usize, T>(&target) }
}



unsafe fn find_effect_by_stored_rawcode(unit: RawUnit, rawcode: u32) -> RawEffect {
    let f: UnitFindEffectFn = unsafe {
        core::mem::transmute(addresses::get().buffs.unit_find_effect)
    };

    unsafe { f(unit, rawcode, 0, 1, 1, 1) }
}

unsafe fn create_effect_with_factory(create_addr: usize) -> RawEffect {
    let create: CreateCbufEffectFn = unsafe {
        core::mem::transmute(create_addr)
    };

    let mut slot: RawEffect = 0;
    unsafe {
        create(&mut slot as *mut RawEffect, 0, 0, 0);
    }

    let effect = slot;
    if effect == 0 {
        return 0;
    }

    unsafe {
        let refcount = (effect + 4) as *mut u32;
        let cur = refcount.read_unaligned();
        refcount.write_unaligned(cur.wrapping_sub(1));
        if cur == 1 {
            let dtor: unsafe extern "thiscall" fn(RawEffect) = vfunc(effect, 0);
            dtor(effect);
            return 0;
        }
    }

    effect
}

unsafe fn bind_apply_buff(
    effect: RawEffect,
    target: RawUnit,
    duration: f32,
    config: *const u8,
) -> bool {
    if effect == 0 || target == 0 || duration <= 0.0 {
        return false;
    }

    let cfg: EffectConfigFn = unsafe { vfunc(effect, VT_CONFIG) };
    let bind: EffectBaseBindFn = unsafe { vfunc(effect, VT_BASE_BIND) };

    unsafe {
        cfg(effect, config);
        bind(effect, target, &duration, 1);
    }

    true
}


unsafe fn refresh_apply_buff_visual(
    effect: RawEffect,
    duration: f32,
    config: *const u8,
) -> bool {
    if effect == 0 || duration <= 0.0 {
        return false;
    }

    let refresh_addr = addresses::rebase(addresses::get().base, VISUAL_REFRESH_STATIC);
    let refresh: EffectVisualRefreshFn = unsafe { core::mem::transmute(refresh_addr) };

    unsafe {
        refresh(effect, config, &duration);
    }

    true
}



unsafe fn apply_buff_to_unit(target: RawUnit, rawcode: u32, duration: f32) -> bool {
    if target == 0 || rawcode == 0 || duration <= 0.0 {
        return false;
    }

    let mut config = [0u8; 32];
    config[0..4].copy_from_slice(&rawcode.to_le_bytes());

    let existing = unsafe { find_effect_by_stored_rawcode(target, rawcode) };
    if existing != 0 {
        return unsafe { refresh_apply_buff_visual(existing, duration, config.as_ptr()) };
    }

    let effect = unsafe { create_effect_with_factory(addresses::get().buffs.create_bslo_effect) };
    if effect == 0 {
        return false;
    }

    if !unsafe { bind_apply_buff(effect, target, duration, config.as_ptr()) } {
        return false;
    }

    // historically named attach_effect_to_unit is 0x6D4880:
    // CUnit_NotifyEffectChanged    // vf+0x328 performs the target bind and duration setup. The address
    // (target, effect), which indexes and refreshes UI.
    let notify: NotifyEffectChangedFn = unsafe {
        core::mem::transmute(addresses::get().buffs.attach_effect_to_unit)
    };

    unsafe {
        notify(target, effect);
    }

    true
}

pub unsafe extern "C" fn apply_buff_native(
    target_handle: u32,
    rawcode: u32,
    duration_ptr: u32,
) -> u32 {
    if duration_ptr == 0 || rawcode == 0 {
        return 0;
    }

    let duration = unsafe { (duration_ptr as *const f32).read_unaligned() };
    let target = unit_handle_to_cunit(target_handle);

    if unsafe { apply_buff_to_unit(target, rawcode, duration) } {
        1
    } else {
        0
    }
}

pub fn register_custom_natives() {
    let natives = [
        ("ApplyBuff", "(Hunit;IR)B", apply_buff_native as *const c_void),
    ];

    for (name, sig, func) in natives {
        let c_name = CString::new(name).unwrap();
        let c_sig = CString::new(sig).unwrap();

        match engines::request_plugin_native(c_name, c_sig, func) {
            Ok(_) => crate::log_native_registration!("status: queued {} for registration", name),
            Err(e) => logging::error(&format!("status: failed to queue {}: {}", name, e)),
        }
    }
}
