use std::ffi::CString;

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
    // CE: set skip when a4==-1, call original, unconditionally reset.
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
    // CE: if skipWtsParsing == true, return 0 immediately.
    if state::skip_wts() {
        return 0;
    }

    // CE: SFileLoadFile("war3map.wts", &ptr, &size, 1, null)
    // If it returns 0, CE returns 0 (NOT the original function).
    let cname = match CString::new(WTS_NAME) {
        Ok(c) => c,
        Err(_) => return 0,
    };

    let (buffer, size) = match storm::load_file(&cname) {
        Some(result) => result,
        None => return 0,
    };

    // CE wraps everything below in a try-catch. On any exception it
    // unloads the file if still loaded and falls back to the original.
    let result = parse_and_feed(this, buffer, size);

    // Always unload ï¿½ï¿½ï¿½ CE unloads inside the try after parsing TriggerStrings.
    storm::unload_file(buffer as usize);

    match result {
        Ok(()) => 1,
        Err(e) => {
            logging::error(&format!("maps: failed parsing war3map.wts: {e}"));
            // CE catch: return ParseWTS.OriginalFunction
            let tramp = hooks::trampoline(addresses::get().map_format.parse_wts)
                .expect("parse_wts trampoline missing");
            let original: map_hooks::ParseWtsFn = unsafe { core::mem::transmute(tramp) };
            unsafe { original(this, a2) }
        }
    }
}

fn parse_and_feed(this: usize, buffer: *mut u8, size: u32) -> Result<(), String> {
    // Copy raw bytes and parse TriggerStrings.
    let data = unsafe { core::slice::from_raw_parts(buffer, size as usize) };
    let text = String::from_utf8_lossy(data);
    let strings = TriggerStrings::parse(&text).map_err(|e| e.to_string())?;

    // CE: filter to required strings when shallow, then clear flag + list.
    let selected = if state::shallow_wts() {
        let ids = state::take_required_trigger_string_ids();
        state::set_shallow_wts(false);

        ids
            .into_iter()
            .filter_map(|id| strings.from_id(id).cloned())
            .collect::<Vec<_>>()
    } else {
        strings.strings.clone()
    };

    // CE: create + populate each NativeTriggerString.
    for string in &selected {
        feed_trigger_string(this, string)?;
    }

    Ok(())
}

fn feed_trigger_string(this: usize, string: &TriggerString) -> Result<(), String> {
    let create = create_trigger_string();
    let native = unsafe { create(this) };

    // CE: skip null or sentinel value 1.
    if native.is_null() || native as usize == 1 {
        return Ok(());
    }

    // CE: ID1 is always set.
    unsafe {
        (*native).id1 = string.key;
    }

    // CE: Length, Value, ID2 only set when Value is not null.
    let Some(value) = string.value.as_deref() else {
        return Ok(());
    };

    let (ptr, length) = allocate_game_string(value)?;

    unsafe {
        (*native).length = length;
        (*native).value = ptr;
        (*native).id2 = string.key;
    }

    Ok(())
}

fn create_trigger_string() -> CreateTriggerStringFn {
    unsafe { core::mem::transmute(addresses::get().map_format.create_trigger_string) }
}

/// Allocates a Storm-managed string with null terminator, matching CE's
/// `new StormString(value + "\\0")`.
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
