use wc3::game::ce_ported::game_war3;
use wc3::game::ce_ported::key::Key;
use wc3::{memory, patch};

use crate::addresses;
use crate::hooks as hook_manager;

pub const EVENT_PLAYER_UNIT_DAMAGED: i32 = 308;
pub const EVENT_UNIT_DAMAGING: i32 = 314;
pub const EVENT_PLAYER_UNIT_DAMAGING: i32 = 315;

const SCRIPT_EVENT_BASE: i32 = 524_800;
const AGENT_LIST_ID: u32 = 0x2B61_676C;
const AGENT_KEY_OFFSET: usize = 0x0C;
const AGENT_BASE_ID_OFFSET: usize = 0x0C;
const AGENT_BASE_KEY_OFFSET: usize = 0x14;
const UNIT_EVENT_UNIT_KEY_OFFSET: usize = 0x20;
const PLAYER_UNIT_EVENT_PLAYER_KEY_OFFSET: usize = 0x20;
const PLAYER_UNIT_EVENT_UNIT_KEY_OFFSET: usize = 0x38;
const OWNER_VTABLE_SLOT: usize = 59;

type TriggerRegisterUnitEventFn =
    unsafe extern "C" fn(u32, u32, i32) -> u32;
type TriggerRegisterPlayerUnitEventFn =
    unsafe extern "C" fn(u32, u32, i32, u32) -> u32;
type CreateEventDataFn =
    unsafe extern "thiscall" fn(*mut usize, i32, i32, i32) -> usize;
type DispatchUnitEventFn =
    unsafe extern "thiscall" fn(usize, i32, usize);
type DispatchPlayerEventFn =
    unsafe extern "thiscall" fn(usize, i32, usize);
type GetOwnerIdFn = unsafe extern "thiscall" fn(usize) -> i32;

unsafe fn with_validation_bypass<const N: usize>(
    sites: [usize; N],
    call: impl FnOnce() -> u32,
) -> u32 {
    let start = *sites.iter().min().expect("validation sites cannot be empty");
    let end = *sites.iter().max().expect("validation sites cannot be empty");
    let mut call = Some(call);

    let result = patch::with_writable(start, end - start + 1, || {
        let original: Vec<u8> = sites
            .iter()
            .map(|site| unsafe { memory::read_u8(*site) })
            .collect();

        for site in sites {
            unsafe { memory::write_u8(site, u8::MAX) };
        }

        let result = call.take().expect("registration call already consumed")();

        for (site, byte) in sites.into_iter().zip(original) {
            unsafe { memory::write_u8(site, byte) };
        }

        result
    });

    match result {
        Ok(result) => result,
        Err(_) => call.expect("registration call already consumed")(),
    }
}

pub unsafe extern "C" fn trigger_register_unit_event(
    trigger: u32,
    unit: u32,
    event: i32,
) -> u32 {
    let trampoline =
        hook_manager::trampoline(addresses::get().damage.trigger_register_unit_event)
            .expect("TriggerRegisterUnitEvent trampoline missing");
    let original: TriggerRegisterUnitEventFn =
        unsafe { core::mem::transmute(trampoline) };

    if event != EVENT_UNIT_DAMAGING {
        return unsafe { original(trigger, unit, event) };
    }

    let damage = addresses::get().damage;
    unsafe {
        with_validation_bypass(
            [
                damage.unit_event_check_0,
                damage.unit_event_check_1,
                damage.unit_event_check_2,
                damage.unit_event_check_3,
            ],
            || original(trigger, unit, event),
        )
    }
}

pub unsafe extern "C" fn trigger_register_player_unit_event(
    trigger: u32,
    player: u32,
    event: i32,
    filter: u32,
) -> u32 {
    let trampoline = hook_manager::trampoline(
        addresses::get().damage.trigger_register_player_unit_event,
    )
    .expect("TriggerRegisterPlayerUnitEvent trampoline missing");
    let original: TriggerRegisterPlayerUnitEventFn =
        unsafe { core::mem::transmute(trampoline) };

    if !matches!(
        event,
        EVENT_PLAYER_UNIT_DAMAGED | EVENT_PLAYER_UNIT_DAMAGING
    ) {
        return unsafe { original(trigger, player, event, filter) };
    }

    let damage = addresses::get().damage;
    unsafe {
        with_validation_bypass(
            [
                damage.player_unit_event_check_0,
                damage.player_unit_event_check_1,
            ],
            || original(trigger, player, event, filter),
        )
    }
}

unsafe fn event_key(agent: usize) -> Key {
    if agent == 0 {
        return Key::NONE;
    }

    let key =
        unsafe { ((agent + AGENT_KEY_OFFSET) as *const Key).read_unaligned() };
    let base = unsafe { key.lookup() };
    if base == 0 {
        return Key::NONE;
    }

    let id = unsafe {
        ((base + AGENT_BASE_ID_OFFSET) as *const u32).read_unaligned()
    };
    if id != AGENT_LIST_ID {
        return Key::NONE;
    }

    unsafe {
        ((base + AGENT_BASE_KEY_OFFSET) as *const Key).read_unaligned()
    }
}

unsafe fn owner_player(unit: usize) -> usize {
    if unit == 0 {
        return 0;
    }

    let vtable = unsafe { (unit as *const usize).read_unaligned() };
    if vtable == 0 {
        return 0;
    }

    let owner_function = unsafe {
        ((vtable + OWNER_VTABLE_SLOT * core::mem::size_of::<usize>())
            as *const usize)
            .read_unaligned()
    };
    if owner_function == 0 {
        return 0;
    }

    let get_owner: GetOwnerIdFn =
        unsafe { core::mem::transmute(owner_function) };
    let owner = unsafe { get_owner(unit) };

    let game = unsafe { game_war3::current() };
    unsafe { game_war3::player_from_id(game, owner) }
}

unsafe fn dispatch_unit_event(unit: usize, event: i32) {
    if unit == 0 {
        return;
    }

    let mut data = 0usize;
    let create: CreateEventDataFn = unsafe {
        core::mem::transmute(addresses::get().damage.create_unit_event_data)
    };
    unsafe { create(&mut data, 0, 0, 0) };
    if data == 0 {
        return;
    }

    unsafe {
        ((data + UNIT_EVENT_UNIT_KEY_OFFSET) as *mut Key)
            .write_unaligned(event_key(unit));
    }

    let dispatch: DispatchUnitEventFn = unsafe {
        core::mem::transmute(addresses::get().damage.unit_dispatch_event)
    };
    unsafe { dispatch(unit, SCRIPT_EVENT_BASE + event, data) };
}

unsafe fn dispatch_player_unit_event(player: usize, unit: usize, event: i32) {
    if player == 0 || unit == 0 {
        return;
    }

    let mut data = 0usize;
    let create: CreateEventDataFn = unsafe {
        core::mem::transmute(
            addresses::get().damage.create_player_unit_event_data,
        )
    };
    unsafe { create(&mut data, 0, 0, 0) };
    if data == 0 {
        return;
    }

    unsafe {
        ((data + PLAYER_UNIT_EVENT_PLAYER_KEY_OFFSET) as *mut Key)
            .write_unaligned(event_key(player));
        ((data + PLAYER_UNIT_EVENT_UNIT_KEY_OFFSET) as *mut Key)
            .write_unaligned(event_key(unit));
    }

    let dispatch: DispatchPlayerEventFn = unsafe {
        core::mem::transmute(addresses::get().damage.player_dispatch_event)
    };
    unsafe { dispatch(player, SCRIPT_EVENT_BASE + event, data) };
}

pub unsafe fn dispatch_damaging(unit: usize) {
    let player = unsafe { owner_player(unit) };
    if player != 0 {
        unsafe {
            dispatch_player_unit_event(player, unit, EVENT_PLAYER_UNIT_DAMAGING)
        };
    }
    unsafe { dispatch_unit_event(unit, EVENT_UNIT_DAMAGING) };
}

pub unsafe fn dispatch_damaged(unit: usize) -> bool {
    let player = unsafe { owner_player(unit) };
    if player == 0 {
        return false;
    }

    unsafe {
        dispatch_player_unit_event(player, unit, EVENT_PLAYER_UNIT_DAMAGED)
    };
    true
}
