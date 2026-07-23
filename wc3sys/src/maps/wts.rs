use wc3::archives;
use wc3::archives::storm;
use wc3::mapfmt::{TriggerString, TriggerStrings};

use crate::addresses;
use crate::hooks;
use crate::logging;

use super::hooks as map_hooks;
use super::state;

#[repr(C)]
struct NativeTriggerString {
    id1: u32,
    field4: i32,
    length: i32,
    value: *mut u8,
    id2: u32,
}

type CreateTriggerStringFn =
    unsafe extern "thiscall" fn(this: usize) -> *mut NativeTriggerString;

const WTS_NAME: &str = "war3map.wts";

pub unsafe extern "thiscall" fn sub_479700(
    this: usize,
    str1: usize,
    a3: i32,
    a4: i32,
    a5: i32,
) -> i32 {
    if a4 == -1 {
        state::set_skip_wts(true);
    }

    let tramp = hooks::trampoline(addresses::get().map_format.sub_479700)
        .expect("sub_479700 trampoline missing");
    let original: map_hooks::Sub479700Fn = unsafe { core::mem::transmute(tramp) };
    let result = unsafe { original(this, str1, a3, a4, a5) };

    state::set_skip_wts(false);
    result
}

pub unsafe extern "thiscall" fn parse_wts(this: usize, a2: i32) -> i32 {
    if state::skip_wts() {
        return 0;
    }

    match feed_wts(this) {
        Ok(()) => 1,
        Err(e) => {
            logging::error(&format!("maps: failed feeding war3map.wts: {e}"));
            let tramp = hooks::trampoline(addresses::get().map_format.parse_wts)
                .expect("parse_wts trampoline missing");
            let original: map_hooks::ParseWtsFn = unsafe { core::mem::transmute(tramp) };
            unsafe { original(this, a2) }
        }
    }
}

fn feed_wts(this: usize) -> Result<(), String> {
    let bytes = archives::read_mpq_file_str(WTS_NAME)
        .ok_or_else(|| format!("failed to load {WTS_NAME}"))?;

    let text = String::from_utf8_lossy(&bytes);
    let strings = TriggerStrings::parse(&text).map_err(|e| e.to_string())?;

    let selected = if state::shallow_wts() {
        let ids = state::take_required_trigger_string_ids();
        state::set_shallow_wts(false);

        ids.into_iter()
            .filter_map(|id| strings.from_id(id).cloned())
            .collect::<Vec<_>>()
    } else {
        strings.strings.clone()
    };

    for string in selected {
        feed_trigger_string(this, &string)?;
    }

    Ok(())
}

fn feed_trigger_string(this: usize, string: &TriggerString) -> Result<(), String> {
    let create = create_trigger_string();
    let native = unsafe { create(this) };

    if native.is_null() || native as usize == 1 {
        return Ok(());
    }

    unsafe {
        (*native).id1 = string.key;
        (*native).id2 = string.key;
    }

    let Some(value) = string.value.as_deref() else {
        return Ok(());
    };

    let (ptr, length) = allocate_game_string(value)?;

    unsafe {
        (*native).length = length;
        (*native).value = ptr;
    }

    Ok(())
}

fn create_trigger_string() -> CreateTriggerStringFn {
    unsafe { core::mem::transmute(addresses::get().map_format.create_trigger_string) }
}

fn allocate_game_string(value: &str) -> Result<(*mut u8, i32), String> {
    let mut bytes = value.as_bytes().to_vec();
    bytes.push(0);

    let ptr = storm::mem_alloc(bytes.len() as u32);
    if ptr.is_null() {
        return Err("SMemAlloc returned null".to_string());
    }

    unsafe {
        core::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len());
    }

    Ok((ptr, bytes.len() as i32))
}
