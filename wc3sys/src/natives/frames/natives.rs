use core::ffi::c_void;
use std::ffi::CString;

use crate::addresses;
use crate::engines;
use crate::hooks as hook_manager;
use crate::logging;

use super::structs::CFrame;

use wc3::frames::queries as frame_queries;
use wc3::frames::create_by_type as create_by_type_logic;

type StringHashNodeGrowFn = unsafe extern "thiscall" fn(usize, i32);
type BaseFrameHashNodeGrowFn = unsafe extern "thiscall" fn(usize, i32);
type FdFileReadFn = unsafe extern "C" fn(*const i8, usize, usize, usize) -> i32;
type FrameDefCreateSimpleFrameFn = unsafe extern "C" fn(*const i8, *mut CFrame, i32) -> *mut CFrame;




fn native_string_cstring(native_string: u32) -> CString {
    CString::new(
        crate::jass::raw::native_string_to_str(native_string as usize).unwrap_or_default(),
    )
    .unwrap_or_default()
}

pub unsafe extern "C" fn blz_get_game_ui() -> u32 {
    let ui = frame_queries::get_game_ui();
    logging::info(&format!("[frames] BlzGetGameUI -> 0x{:x}", ui));
    ui as u32
}

pub unsafe extern "C" fn blz_convert_color(a: u32, r: u32, g: u32, b: u32) -> u32 {
    ((a & 0xFF) << 24) | ((r & 0xFF) << 16) | ((g & 0xFF) << 8) | (b & 0xFF)
}

pub unsafe extern "C" fn blz_create_frame(
    name_handle: u32,
    parent: u32,
    priority: u32,
    create_context: u32,
) -> u32 {
    let tramp = hook_manager::trampoline(addresses::get().frames.frame_def_create_frame)
        .expect("frame_def_create_frame trampoline missing");
    let original: super::hooks::FrameDefCreateFrameFn = unsafe { core::mem::transmute(tramp) };

    let parent_ptr = if parent == 0 {
        frame_queries::get_game_ui() as *mut CFrame
    } else if unsafe { create_by_type_logic::owner_is_simple(parent as usize) } {
        core::ptr::null_mut()
    } else {
        parent as *mut CFrame
    };

    let c_name = native_string_cstring(name_handle);

    logging::info(&format!(
        "[frames] BlzCreateFrame: name='{}' parent=0x{:x}",
        c_name.to_string_lossy(),
        parent_ptr as usize
    ));

    let result = unsafe {
        original(
            c_name.as_ptr(),
            parent_ptr,
            0,
            priority as i32,
            create_context as i32,
        )
    };
    logging::info(&format!("[frames] BlzCreateFrame called -> 0x{:x}", result as usize));
    result as u32
}

pub unsafe extern "C" fn blz_create_simple_frame(
    name_handle: u32,
    parent: u32,
    create_context: u32,
) -> u32 {
    let c_name = native_string_cstring(name_handle);
    let parent_ptr = if unsafe { create_by_type_logic::owner_is_valid_simple(parent as usize) } {
        parent as *mut CFrame
    } else {
        core::ptr::null_mut()
    };

    let create: FrameDefCreateSimpleFrameFn =
        unsafe { core::mem::transmute(addresses::get().frames.frame_def_create_simple_frame) };
    let result = unsafe { create(c_name.as_ptr(), parent_ptr, create_context as i32) };
    logging::info(&format!(
        "[frames] BlzCreateSimpleFrame: name='{}' parent=0x{:x} -> 0x{:x}",
        c_name.to_string_lossy(),
        parent_ptr as usize,
        result as usize
    ));
    result as u32
}

pub unsafe extern "C" fn blz_get_origin_frame(frame_type: u32, index: u32) -> u32 {
    unsafe { frame_queries::origin_frame(frame_type, index as i32) as u32 }
}

pub unsafe extern "C" fn blz_frame_get_by_name(name_handle: u32, create_context: u32) -> u32 {
    let c_name = native_string_cstring(name_handle);
    let name = c_name.to_string_lossy();
    unsafe { frame_queries::frame_by_name(&name, c_name.as_ptr(), create_context) as u32 }
}

pub unsafe extern "C" fn blz_get_mouse_hovered_frame() -> u32 {
    unsafe { wc3::frames::input::hovered_frame().unwrap_or(0) as u32 }
}

pub unsafe extern "C" fn blz_hide_origin_frames(flag: u32) {
    let hide = flag != 0;
    let ui = frame_queries::get_game_ui();
    if ui == 0 {
        return;
    }

    for frame in [
        unsafe { frame_queries::ui_field(ui, frame_queries::CGAME_UI_RESOURCE_BAR) },
        unsafe { frame_queries::ui_field(ui, frame_queries::CGAME_UI_UPPER_BUTTON_BAR) },
        unsafe { frame_queries::ui_field(ui, frame_queries::CGAME_UI_TIME_OF_DAY_INDICATOR) },
        unsafe { frame_queries::ui_field(ui, frame_queries::CGAME_UI_PORTRAIT_BUTTON) },
        unsafe { frame_queries::ui_field(ui, frame_queries::CGAME_UI_MINIMAP) },
    ] {
        if frame != 0 {
            unsafe { frame_queries::frame_show_hide(frame, !hide) };
        }
    }

    let console_name = CString::new("CeConsoleUITextures").unwrap();
    let console_textures = unsafe { frame_queries::c_frame_from_name(console_name.as_ptr(), 0) };
    if console_textures != 0 {
        unsafe { frame_queries::frame_show_hide(console_textures, !hide) };
    }

    let simple_console = unsafe { frame_queries::ui_field(ui, frame_queries::CGAME_UI_SIMPLE_CONSOLE_2) };
    let count = unsafe { super::ops::children_count(simple_console) };
    for i in 1..count {
        if let Some(child) = unsafe { super::ops::child(simple_console, i) } {
            unsafe { frame_queries::frame_show_hide(child, !hide) };
        }
    }

    logging::info(&format!("[frames] BlzHideOriginFrames hide={hide}"));
}

pub unsafe extern "C" fn ce_get_command_button_data(button_index: u32, data_index: u32) -> u32 {
    unsafe { frame_queries::command_button_data(button_index, data_index) }
}

pub unsafe extern "C" fn blz_frame_get_name(frame: u32) -> u32 {
    let name = unsafe { frame_queries::frame_name_ptr(frame as usize) };
    if name == 0 {
        return 0;
    }

    crate::jass::raw::make_jass_string(name as *const u8) as u32
}

pub unsafe extern "C" fn ce_get_frame_create_context(frame: u32) -> u32 {
    unsafe { frame_queries::frame_create_context(frame as usize).unwrap_or(0) as u32 }
}

pub unsafe extern "C" fn ce_set_frame_create_context(frame: u32, context: u32) {
    let _ = unsafe { frame_queries::set_frame_create_context(frame as usize, context as i32) };
}

pub unsafe extern "C" fn ce_get_frame_layer_style(frame: u32) -> u32 {
    unsafe { frame_queries::frame_layer_style(frame as usize).unwrap_or(0) as u32 }
}

pub unsafe extern "C" fn ce_set_frame_layer_style(frame: u32, value: u32) {
    let _ = unsafe { frame_queries::set_frame_layer_style(frame as usize, value as i32) };
}

pub unsafe extern "C" fn ce_get_frame_control_style(frame: u32) -> u32 {
    unsafe { frame_queries::frame_control_style(frame as usize).unwrap_or(0) as u32 }
}

pub unsafe extern "C" fn ce_set_frame_control_style(frame: u32, value: u32) {
    let _ = unsafe { frame_queries::set_frame_control_style(frame as usize, value as i32) };
}

pub unsafe extern "C" fn blz_frame_is_visible(frame: u32) -> u32 {
    if unsafe { frame_queries::frame_is_visible(frame as usize) } { 1 } else { 0 }
}

pub unsafe extern "C" fn blz_frame_get_alpha(frame: u32) -> u32 {
    unsafe { frame_queries::frame_alpha(frame as usize) as u32 }
}

pub unsafe extern "C" fn blz_frame_get_scale(frame: u32) -> u32 {
    unsafe { frame_queries::frame_get_scale(frame as usize).to_bits() }
}

pub unsafe extern "C" fn blz_frame_set_scale(frame: u32, scale_ptr: u32) {
    if frame == 0 || scale_ptr == 0 {
        return;
    }
    let scale = unsafe { *(scale_ptr as *const f32) };
    if !unsafe { frame_queries::frame_set_scale(frame as usize, scale) } {
        let ft = unsafe { frame_queries::frame_type_of(frame as usize) };
        logging::warn(&format!("[frames] BlzFrameSetScale failed frame=0x{frame:x} type={ft:?}"));
    }
}

pub unsafe extern "C" fn blz_frame_get_enable(frame: u32) -> u32 {
    if unsafe { frame_queries::frame_get_enable(frame as usize) } { 1 } else { 0 }
}

pub unsafe extern "C" fn blz_frame_set_enable(frame: u32, enabled: u32) {
    if !unsafe { frame_queries::frame_set_enable(frame as usize, enabled != 0) } {
        let ft = unsafe { frame_queries::frame_type_of(frame as usize) };
        logging::warn(&format!("[frames] BlzFrameSetEnable failed frame=0x{frame:x} type={ft:?}"));
    }
}

pub unsafe extern "C" fn blz_frame_set_focus(frame: u32, flag: u32) {
    if !unsafe { frame_queries::frame_set_focus(frame as usize, flag != 0) } {
        let ft = unsafe { frame_queries::frame_type_of(frame as usize) };
        logging::warn(&format!("[frames] BlzFrameSetFocus failed frame=0x{frame:x} type={ft:?}"));
    }
}

pub unsafe extern "C" fn blz_frame_set_text_alignment(frame: u32, vert: u32, horz: u32) {
    if !unsafe { frame_queries::frame_set_text_alignment(frame as usize, vert as i32, horz as i32) } {
        let ft = unsafe { frame_queries::frame_type_of(frame as usize) };
        logging::warn(&format!("[frames] BlzFrameSetTextAlignment failed frame=0x{frame:x} type={ft:?}"));
    }
}

pub unsafe extern "C" fn blz_frame_cage_mouse(frame: u32, enable: u32) {
    if !unsafe { frame_queries::frame_cage_mouse(frame as usize, enable != 0) } {
        let ft = unsafe { frame_queries::frame_type_of(frame as usize) };
        logging::warn(&format!("[frames] BlzFrameCageMouse failed frame=0x{frame:x} type={ft:?}"));
    }
}

pub unsafe extern "C" fn blz_frame_set_font(
    frame: u32,
    filename_handle: u32,
    height_ptr: u32,
    flags: u32,
) {
    if frame == 0 || height_ptr == 0 {
        return;
    }

    let height = unsafe { *(height_ptr as *const f32) };
    let filename = native_string_cstring(filename_handle);
    if !unsafe { frame_queries::set_frame_font(frame as usize, filename.as_ptr(), height, flags as i32) } {
        let ft = unsafe { frame_queries::frame_type_of(frame as usize) };
        logging::warn(&format!("[frames] BlzFrameSetFont unsupported frame=0x{frame:x} type={ft:?}"));
    }
}

pub unsafe extern "C" fn blz_frame_get_text(frame: u32) -> u32 {
    let Some(text) = (unsafe { frame_queries::text_value(frame as usize) }) else {
        return 0;
    };
    let Ok(c_text) = CString::new(text) else {
        return 0;
    };
    crate::jass::raw::make_jass_string(c_text.as_ptr() as *const u8) as u32
}

pub unsafe extern "C" fn blz_frame_get_text_size_limit(frame: u32) -> u32 {
    unsafe { frame_queries::frame_text_size_limit(frame as usize).unwrap_or(0) as u32 }
}

pub unsafe extern "C" fn blz_frame_set_text_size_limit(frame: u32, size: u32) {
    let _ = unsafe { frame_queries::set_frame_text_size_limit(frame as usize, size as i32) };
}

pub unsafe extern "C" fn blz_frame_click(frame: u32) {
    let _ = unsafe { frame_queries::frame_click(frame as usize) };
}

pub unsafe extern "C" fn blz_frame_set_value(frame: u32, value_ptr: u32) {
    if frame == 0 || value_ptr == 0 {
        return;
    }

    let value = unsafe { *(value_ptr as *const f32) };
    if !unsafe { frame_queries::set_frame_value(frame as usize, value) } {
        let ft = unsafe { frame_queries::frame_type_of(frame as usize) };
        logging::warn(&format!("[frames] BlzFrameSetValue unsupported frame=0x{frame:x} type={ft:?}"));
        return;
    }

    // Mirror W3CE Frame.cs:1678 — scripted slider mutations must propagate
    // across the network. Sliders and scroll bars are the only frame types
    // that carry a numeric value, so gate on those; other frame types with
    // a "value" concept (status bars, progress indicators) are visual-only
    // and W3CE does not sync them either.
    let ft = unsafe { super::frame_registry::frame_type(frame as usize) };
    if matches!(ft, super::frame_type::FrameType::CSlider | super::frame_type::FrameType::CScrollBar) {
        let readback = unsafe { frame_queries::frame_value(frame as usize) }.unwrap_or(value);
        let event = super::trigger_events::FrameEvent::SliderValueChanged;
        if super::trigger_events::has_registration(frame as usize, event) {
            super::sync::emit(
                frame as usize,
                event,
                Some(&format!("{readback}")),
            );
        }
    }
}

pub unsafe extern "C" fn blz_frame_get_value(frame: u32) -> u32 {
    unsafe { frame_queries::frame_value(frame as usize).unwrap_or(0.0).to_bits() }
}

pub unsafe extern "C" fn blz_frame_set_min_max_value(frame: u32, min_ptr: u32, max_ptr: u32) {
    if frame == 0 || min_ptr == 0 || max_ptr == 0 {
        return;
    }

    let min = unsafe { *(min_ptr as *const f32) };
    let max = unsafe { *(max_ptr as *const f32) };
    if !unsafe { frame_queries::set_frame_min_max_value(frame as usize, min, max) } {
        let ft = unsafe { frame_queries::frame_type_of(frame as usize) };
        logging::warn(&format!("[frames] BlzFrameSetMinMaxValue unsupported frame=0x{frame:x} type={ft:?}"));
    }
}

pub unsafe extern "C" fn blz_frame_set_step_size(frame: u32, step_ptr: u32) {
    if frame == 0 || step_ptr == 0 {
        return;
    }

    let step = unsafe { *(step_ptr as *const f32) };
    let _ = unsafe { frame_queries::set_frame_step_size(frame as usize, step) };
}

pub unsafe extern "C" fn blz_frame_set_model(
    frame: u32,
    model_handle: u32,
    model_type: u32,
    flag: u32,
) {
    if frame == 0 {
        return;
    }

    let Some(model_path) =
        wc3::jass::raw::native_string_to_cstr(model_handle as usize)
    else {
        return;
    };

    let applied = unsafe {
        wc3::frames::model::set_frame_model(
            frame as usize,
            model_path,
            model_type as i32,
            flag as i32,
        )
    };

    let ft = unsafe { frame_queries::frame_type_of(frame as usize) };
    if applied {
        let sprite = unsafe { wc3::frames::model::sprite_of(frame as usize) };
        logging::info(&format!(
            "[frames] BlzFrameSetModel: frame=0x{frame:x} type={ft:?} model_type={model_type} flag={flag} sprite=0x{sprite:x}"
        ));
    } else {
        logging::warn(&format!(
            "[frames] BlzFrameSetModel unsupported frame=0x{frame:x} type={ft:?}"
        ));
    }
}

pub unsafe extern "C" fn blz_frame_set_sprite_animate(
    frame: u32,
    primary_prop: u32,
    flags: u32,
) {
    let _ = unsafe {
        wc3::frames::model::set_frame_sprite_animate(
            frame as usize,
            primary_prop as i32,
            flags as i32,
        )
    };
}

pub unsafe extern "C" fn blz_frame_set_texture(
    frame: u32,
    texture_handle: u32,
    flag: u32,
    blend: u32,
) {
    if frame == 0 {
        return;
    }

    let tex = native_string_cstring(texture_handle);
    let result = unsafe {
        frame_queries::set_frame_texture(frame as usize, tex.as_ptr(), flag, blend)
    };

    match result {
        frame_queries::FrameTextureResult::Applied { frame_type } => {
            logging::info(&format!(
                "[frames] BlzFrameSetTexture: frame=0x{frame:x} type={frame_type:?} tex='{}'",
                tex.to_string_lossy()
            ));
        }
        frame_queries::FrameTextureResult::UnknownFallback { vtable, static_key } => {
            logging::warn(&format!(
                "[frames] BlzFrameSetTexture: unknown frame type frame=0x{frame:x} vtable=0x{vtable:x} static_key=0x{static_key:x}; tried backdrop texture fallback tex='{}'",
                tex.to_string_lossy()
            ));
        }
        frame_queries::FrameTextureResult::Unsupported { frame_type } => {
            logging::warn(&format!(
                "[frames] BlzFrameSetTexture: unsupported type {frame_type:?} on 0x{frame:x}"
            ));
        }
        frame_queries::FrameTextureResult::Invalid => {}
    }
}

pub unsafe extern "C" fn blz_load_toc_file(name_handle: u32) -> u32 {
    let c_name = native_string_cstring(name_handle);

    let addrs = addresses::get();
    let str_hash_table = addrs.frames.string_hash_node_table;
    let frame_hash_table = addrs.frames.frame_hash_node_table;
    let unk_global = addrs.frames.toc_unk_global;

    let str_hash_cap = unsafe { *((str_hash_table + 24) as *const i32) };
    if str_hash_cap < 65535 {
        let grow_fn: StringHashNodeGrowFn = unsafe { core::mem::transmute(addrs.frames.string_hash_node_grow) };
        unsafe { grow_fn(str_hash_table, 65535) };
    }

    let frame_hash_cap = unsafe { *((frame_hash_table + 24) as *const i32) };
    if frame_hash_cap < 65535 {
        let grow_fn: BaseFrameHashNodeGrowFn =
            unsafe { core::mem::transmute(addrs.frames.base_frame_hash_node_grow) };
        unsafe { grow_fn(frame_hash_table, 65535) };
    }

    let read_fn: FdFileReadFn = unsafe { core::mem::transmute(addrs.frames.frame_fd_file_read) };
    let result = unsafe { read_fn(c_name.as_ptr(), str_hash_table, frame_hash_table, unk_global) };

    logging::info(&format!(
        "[frames] BlzLoadTOCFile: '{}' -> {}",
        c_name.to_string_lossy(),
        result
    ));
    result as u32
}

pub unsafe extern "C" fn blz_frame_set_all_points(frame: u32, relative: u32) {
    if unsafe { frame_queries::set_frame_all_points(frame, relative) } {
        logging::info(&format!("[frames] BlzFrameSetAllPoints called on 0x{frame:x}"));
    }
}

pub unsafe extern "C" fn blz_frame_clear_all_points(frame: u32) {
    if unsafe { frame_queries::clear_frame_all_points(frame) } {
        logging::info(&format!("[frames] BlzFrameClearAllPoints called on 0x{frame:x}"));
    }
}

pub unsafe extern "C" fn blz_frame_show(frame: u32, show: u32) {
    if unsafe { frame_queries::show_frame(frame as usize, show != 0) } {
        logging::info(&format!("[frames] BlzFrameShow called on 0x{frame:x} show={show}"));
    }
}

pub unsafe extern "C" fn blz_frame_set_size(frame: u32, width_ptr: u32, height_ptr: u32) {
    if unsafe { frame_queries::frame_layout(frame) }.is_none() {
        return;
    }
    if width_ptr == 0 || height_ptr == 0 {
        logging::warn("[frames] BlzFrameSetSize: null width/height pointer");
        return;
    }
    let width = unsafe { *(width_ptr as *const f32) };
    let height = unsafe { *(height_ptr as *const f32) };
    unsafe {
        super::ops::set_width(frame as usize, width);
        super::ops::set_height(frame as usize, height);
    };
    logging::info(&format!(
        "[frames] BlzFrameSetSize called on 0x{frame:x} ({width}x{height})"
    ));
}

pub unsafe extern "C" fn blz_frame_set_abs_point(frame: u32, point: u32, x_ptr: u32, y_ptr: u32) {
    if x_ptr == 0 || y_ptr == 0 {
        logging::warn("[frames] BlzFrameSetAbsPoint: null x/y pointer");
        return;
    }
    let x = unsafe { *(x_ptr as *const f32) };
    let y = unsafe { *(y_ptr as *const f32) };
    if unsafe { frame_queries::set_frame_abs_point(frame, point as i32, x, y) } {
        logging::info(&format!("[frames] BlzFrameSetAbsPoint called on 0x{frame:x} point={point} x={x} y={y}"));
    }
}

pub unsafe extern "C" fn blz_frame_set_point(
    frame: u32,
    point: u32,
    rel_frame: u32,
    rel_point: u32,
    x_ptr: u32,
    y_ptr: u32,
) {
    if x_ptr == 0 || y_ptr == 0 {
        logging::warn("[frames] BlzFrameSetPoint: null x/y pointer");
        return;
    }
    let x = unsafe { *(x_ptr as *const f32) };
    let y = unsafe { *(y_ptr as *const f32) };
    if unsafe { frame_queries::set_frame_point(frame, point as i32, rel_frame, rel_point as i32, x, y) } {
        logging::info(&format!("[frames] BlzFrameSetPoint called on 0x{frame:x}"));
    }
}

pub unsafe extern "C" fn blz_frame_set_text(frame: u32, text_handle: u32) {
    if frame == 0 {
        return;
    }
    let c_text = native_string_cstring(text_handle);
    if !unsafe { super::ops::set_text(frame as usize, c_text.as_ptr()) } {
        let ft = unsafe { frame_queries::frame_type_of(frame as usize) };
        logging::warn(&format!(
            "[frames] BlzFrameSetText unsupported frame=0x{frame:x} type={ft:?}"
        ));
        return;
    }

    // Mirror W3CE Frame.cs:1394 — scripted editbox mutations must propagate
    // across the network so every client sees the same text. Only editbox
    // variants sync; static text frames (CTextFrame, CSimpleFontString, …)
    // are visual-only and don't participate in the event stream.
    let ft = unsafe { super::frame_registry::frame_type(frame as usize) };
    use super::frame_type::FrameType;
    if matches!(
        ft,
        FrameType::CEditBox
            | FrameType::CGlueEditBoxWar3
            | FrameType::CSlashChatBox
            | FrameType::CChatEditBox
            | FrameType::CChatEditBar
    ) {
        let event = super::trigger_events::FrameEvent::EditBoxTextChanged;
        if super::trigger_events::has_registration(frame as usize, event) {
            // W3CE uses a 250-byte wire budget. Preserve UTF-8 boundaries.
            let text = c_text.to_string_lossy();
            let mut boundary = text.len().min(250);
            while !text.is_char_boundary(boundary) {
                boundary -= 1;
            }
            super::sync::emit(
                frame as usize,
                event,
                Some(&text[..boundary]),
            );
        }
    }
}

pub unsafe extern "C" fn blz_frame_add_text(frame: u32, text_handle: u32) {
    if frame == 0 {
        return;
    }
    let c_text = native_string_cstring(text_handle);
    if !unsafe { super::ops::add_text(frame as usize, c_text.as_ptr()) } {
        let ft = unsafe { frame_queries::frame_type_of(frame as usize) };
        logging::warn(&format!(
            "[frames] BlzFrameAddText unsupported frame=0x{frame:x} type={ft:?}"
        ));
    }
}

pub unsafe extern "C" fn blz_simple_font_string_set_text(frame: u32, text_handle: u32) {
    if frame == 0 {
        return;
    }
    let c_text = native_string_cstring(text_handle);
    let _ = unsafe { frame_queries::simple_font_string_set_text(frame as usize, c_text.as_ptr()) };
    logging::info(&format!("[frames] BlzSimpleFontStringSetText called on 0x{frame:x}"));
}

pub unsafe extern "C" fn blz_text_frame_set_text(frame: u32, text_handle: u32) {
    if frame == 0 {
        return;
    }
    let c_text = native_string_cstring(text_handle);
    let _ = unsafe { frame_queries::text_frame_set_text(frame as usize, c_text.as_ptr()) };
    logging::info(&format!("[frames] BlzTextFrameSetText called on 0x{frame:x}"));
}

pub unsafe extern "C" fn ce_convert_type(value: u32) -> u32 {
    value
}

pub unsafe extern "C" fn ce_get_additional_screen_width() -> u32 {
    unsafe { frame_queries::additional_screen_width().to_bits() }
}

pub unsafe extern "C" fn ce_get_frame_functional_child(frame: u32, index: u32) -> u32 {
    unsafe { super::ops::functional_child(frame as usize, index as i32).unwrap_or(0) as u32 }
}

pub unsafe extern "C" fn blz_frame_get_parent(frame: u32) -> u32 {
    unsafe { super::ops::parent(frame as usize).unwrap_or(0) as u32 }
}

pub unsafe extern "C" fn blz_frame_get_child(frame: u32, index: u32) -> u32 {
    unsafe { super::ops::child(frame as usize, index as i32).unwrap_or(0) as u32 }
}

pub unsafe extern "C" fn blz_frame_get_children_count(frame: u32) -> u32 {
    unsafe { super::ops::children_count(frame as usize) as u32 }
}

pub unsafe extern "C" fn blz_frame_get_width(frame: u32) -> u32 {
    unsafe { super::ops::width(frame as usize).to_bits() }
}

pub unsafe extern "C" fn blz_frame_get_height(frame: u32) -> u32 {
    unsafe { super::ops::height(frame as usize).to_bits() }
}

pub unsafe extern "C" fn blz_frame_get_x(frame: u32) -> u32 {
    let cursor = unsafe { frame_queries::origin_frame(35, 0) as u32 };
    if frame != 0 && frame == cursor {
        return unsafe { frame_queries::mouse_x_frame().to_bits() };
    }
    unsafe { super::ops::center_x(frame as usize).to_bits() }
}

pub unsafe extern "C" fn blz_frame_get_y(frame: u32) -> u32 {
    let cursor = unsafe { frame_queries::origin_frame(35, 0) as u32 };
    if frame != 0 && frame == cursor {
        return unsafe { frame_queries::mouse_y_frame().to_bits() };
    }
    unsafe { super::ops::center_y(frame as usize).to_bits() }
}

pub unsafe extern "C" fn blz_frame_set_width(frame: u32, width_ptr: u32) {
    if frame == 0 || width_ptr == 0 {
        return;
    }
    let width = unsafe { *(width_ptr as *const f32) };
    if !unsafe { super::ops::set_width(frame as usize, width) } {
        logging::warn(&format!("[frames] BlzFrameSetWidth failed on 0x{frame:x}"));
    }
}

pub unsafe extern "C" fn blz_frame_set_height(frame: u32, height_ptr: u32) {
    if frame == 0 || height_ptr == 0 {
        return;
    }
    let height = unsafe { *(height_ptr as *const f32) };
    if !unsafe { super::ops::set_height(frame as usize, height) } {
        logging::warn(&format!("[frames] BlzFrameSetHeight failed on 0x{frame:x}"));
    }
}

pub unsafe extern "C" fn blz_frame_set_level(frame: u32, level: u32) {
    if !unsafe { super::ops::set_level(frame as usize, level as i32) } {
        logging::warn(&format!("[frames] BlzFrameSetLevel failed on 0x{frame:x}"));
    }
}

pub unsafe extern "C" fn blz_frame_set_parent(frame: u32, parent: u32) {
    if !unsafe { super::ops::set_parent(frame as usize, parent as usize) } {
        logging::warn(&format!(
            "[frames] BlzFrameSetParent failed frame=0x{frame:x} parent=0x{parent:x}"
        ));
    }
}

pub unsafe extern "C" fn blz_frame_set_tooltip(frame: u32, tooltip: u32) {
    if !unsafe { super::ops::set_tooltip(frame as usize, tooltip as usize) } {
        logging::warn(&format!(
            "[frames] BlzFrameSetTooltip failed frame=0x{frame:x} tooltip=0x{tooltip:x}"
        ));
    }
}

pub unsafe extern "C" fn frame_set_local_script(
    frame: u32,
    event_id: u32,
    callback_id: u32,
) {
    super::local_scripts::set(frame as usize, event_id as i32, callback_id);
}

pub unsafe extern "C" fn blz_destroy_frame(frame: u32) {
    super::local_scripts::remove_frame(frame as usize);
    if unsafe { frame_queries::destroy_frame(frame as usize) } {
        logging::info(&format!("[frames] BlzDestroyFrame called on 0x{frame:x}"));
    }
}

pub unsafe extern "C" fn blz_frame_set_alpha(frame: u32, alpha: u32) {
    let alpha = alpha as i32;
    if unsafe { frame_queries::set_frame_alpha(frame as usize, alpha) } {
        logging::info(&format!("[frames] BlzFrameSetAlpha called on 0x{frame:x} alpha={alpha}"));
    }
}

pub unsafe extern "C" fn blz_frame_set_vertex_color(frame: u32, color: u32) {
    if !unsafe { super::ops::set_vertex_color(frame as usize, color) } {
        let ft = unsafe { frame_queries::frame_type_of(frame as usize) };
        logging::warn(&format!(
            "[frames] BlzFrameSetVertexColor unsupported frame=0x{frame:x} type={ft:?}"
        ));
    }
}

pub unsafe extern "C" fn blz_frame_set_tex_coord(
    frame: u32,
    left_ptr: u32,
    right_ptr: u32,
    up_ptr: u32,
    down_ptr: u32,
) {
    if frame == 0 || left_ptr == 0 || right_ptr == 0 || up_ptr == 0 || down_ptr == 0 {
        return;
    }
    let left = unsafe { *(left_ptr as *const f32) };
    let right = unsafe { *(right_ptr as *const f32) };
    let up = unsafe { *(up_ptr as *const f32) };
    let down = unsafe { *(down_ptr as *const f32) };
    if !unsafe { super::ops::set_tex_coord(frame as usize, left, right, up, down) } {
        let ft = unsafe { frame_queries::frame_type_of(frame as usize) };
        logging::warn(&format!(
            "[frames] BlzFrameSetTexCoord unsupported frame=0x{frame:x} type={ft:?}"
        ));
    }
}

pub unsafe extern "C" fn blz_frame_set_alpha_mode(frame: u32, mode: u32) {
    if !unsafe { super::ops::set_alpha_mode(frame as usize, mode as i32) } {
        let ft = unsafe { frame_queries::frame_type_of(frame as usize) };
        logging::warn(&format!(
            "[frames] BlzFrameSetAlphaMode unsupported frame=0x{frame:x} type={ft:?}"
        ));
    }
}

pub unsafe extern "C" fn blz_frame_get_alpha_mode(frame: u32) -> u32 {
    unsafe { super::ops::alpha_mode(frame as usize).unwrap_or(0) as u32 }
}

pub unsafe extern "C" fn blz_frame_set_backdrop_mirrored(frame: u32, enabled: u32) {
    if !unsafe { super::ops::set_backdrop_mirrored(frame as usize, enabled != 0) } {
        let ft = unsafe { frame_queries::frame_type_of(frame as usize) };
        logging::warn(&format!(
            "[frames] BlzFrameSetBackdropMirrored unsupported frame=0x{frame:x} type={ft:?}"
        ));
    }
}

pub unsafe extern "C" fn blz_frame_get_backdrop_mirrored(frame: u32) -> u32 {
    unsafe { if super::ops::backdrop_mirrored(frame as usize).unwrap_or(false) { 1 } else { 0 } }
}

pub unsafe extern "C" fn blz_frame_set_backdrop_tile_size(frame: u32, size_ptr: u32) {
    if frame == 0 || size_ptr == 0 {
        return;
    }
    let size = unsafe { *(size_ptr as *const f32) };
    if !unsafe { super::ops::set_backdrop_tile_size(frame as usize, size) } {
        let ft = unsafe { frame_queries::frame_type_of(frame as usize) };
        logging::warn(&format!(
            "[frames] BlzFrameSetBackdropTileSize unsupported frame=0x{frame:x} type={ft:?}"
        ));
    }
}

pub unsafe extern "C" fn blz_frame_get_backdrop_tile_size(frame: u32) -> u32 {
    unsafe { super::ops::backdrop_tile_size(frame as usize).unwrap_or(0.0).to_bits() }
}

pub unsafe extern "C" fn blz_frame_set_backdrop_border_size(frame: u32, size_ptr: u32) {
    if frame == 0 || size_ptr == 0 {
        return;
    }
    let size = unsafe { *(size_ptr as *const f32) };
    if !unsafe { super::ops::set_backdrop_border_size(frame as usize, size) } {
        let ft = unsafe { frame_queries::frame_type_of(frame as usize) };
        logging::warn(&format!(
            "[frames] BlzFrameSetBackdropBorderSize unsupported frame=0x{frame:x} type={ft:?}"
        ));
    }
}

pub unsafe extern "C" fn blz_frame_get_backdrop_border_size(frame: u32) -> u32 {
    unsafe { super::ops::backdrop_border_size(frame as usize).unwrap_or(0.0).to_bits() }
}

pub unsafe extern "C" fn blz_frame_set_backdrop_border_flag(frame: u32, flag: u32) {
    if !unsafe { super::ops::set_backdrop_border_flag(frame as usize, flag as i32) } {
        let ft = unsafe { frame_queries::frame_type_of(frame as usize) };
        logging::warn(&format!(
            "[frames] BlzFrameSetBackdropBorderFlag unsupported frame=0x{frame:x} type={ft:?}"
        ));
    }
}

pub unsafe extern "C" fn blz_frame_get_backdrop_border_flag(frame: u32) -> u32 {
    unsafe { super::ops::backdrop_border_flag(frame as usize).unwrap_or(0) as u32 }
}

pub unsafe extern "C" fn blz_frame_add_backdrop_border_flag(frame: u32, flag: u32) {
    let current = unsafe { super::ops::backdrop_border_flag(frame as usize).unwrap_or(0) };
    let _ = unsafe { super::ops::set_backdrop_border_flag(frame as usize, current | flag as i32) };
}

pub unsafe extern "C" fn blz_frame_remove_backdrop_border_flag(frame: u32, flag: u32) {
    let current = unsafe { super::ops::backdrop_border_flag(frame as usize).unwrap_or(0) };
    let _ = unsafe { super::ops::set_backdrop_border_flag(frame as usize, current & !(flag as i32)) };
}

pub unsafe extern "C" fn ce_set_frame_text_color_ex(frame: u32, color: u32, state_index: u32) {
    if !unsafe { frame_queries::set_frame_text_color_ex(frame as usize, color, state_index) } {
        let ft = unsafe { frame_queries::frame_type_of(frame as usize) };
        logging::warn(&format!(
            "[frames] SetFrameTextColorEx unsupported frame=0x{frame:x} type={ft:?} state={state_index}"
        ));
    }
}

pub unsafe extern "C" fn blz_frame_set_text_color(frame: u32, color: u32) {
    if unsafe { frame_queries::set_frame_text_color(frame as usize, color) } {
        logging::info(&format!("[frames] BlzFrameSetTextColor called on 0x{frame:x}"));
    }
}

pub fn register_custom_natives() {
    let natives = [
        ("BlzGetGameUI", "()I", blz_get_game_ui as *const c_void),
        ("BlzConvertColor", "(IIII)I", blz_convert_color as *const c_void),
        ("BlzGetFrameByName", "(SI)Hframehandle;", blz_frame_get_by_name as *const c_void),
        ("BlzFrameSetVisible", "(Hframehandle;B)V", blz_frame_show as *const c_void),
        ("BlzCreateFrame", "(SIII)I", blz_create_frame as *const c_void),
        ("BlzCreateSimpleFrame", "(SII)I", blz_create_simple_frame as *const c_void),
        ("BlzGetOriginFrame", "(II)I", blz_get_origin_frame as *const c_void),
        ("BlzFrameGetByName", "(SI)I", blz_frame_get_by_name as *const c_void),
        ("TriggerRegisterFrameEvent", "(III)I", super::trigger_events::trigger_register_frame_event as *const c_void),
        ("BlzTriggerRegisterFrameEvent", "(III)I", super::trigger_events::trigger_register_frame_event as *const c_void),
        ("FrameSetLocalScript", "(Hframehandle;Hframeevent;C)V", frame_set_local_script as *const c_void),
        ("GetTriggerFrame", "()I", super::trigger_events::get_trigger_frame as *const c_void),
        ("BlzGetTriggerFrame", "()I", super::trigger_events::get_trigger_frame as *const c_void),
        ("GetTriggerFrameEvent", "()I", super::trigger_events::get_trigger_frame_event as *const c_void),
        ("BlzGetTriggerFrameEvent", "()I", super::trigger_events::get_trigger_frame_event as *const c_void),
        ("GetTriggerFrameValue", "()R", super::trigger_events::get_trigger_frame_value as *const c_void),
        ("BlzGetTriggerFrameValue", "()R", super::trigger_events::get_trigger_frame_value as *const c_void),
        ("GetTriggerFrameText", "()S", super::trigger_events::get_trigger_frame_text as *const c_void),
        ("BlzGetTriggerFrameText", "()S", super::trigger_events::get_trigger_frame_text as *const c_void),
        ("BlzFrameGetName", "(I)S", blz_frame_get_name as *const c_void),
        ("GetMouseHoveredFrame", "()I", blz_get_mouse_hovered_frame as *const c_void),
        ("BlzHideOriginFrames", "(B)V", blz_hide_origin_frames as *const c_void),
        ("HideOriginFrames", "(B)V", blz_hide_origin_frames as *const c_void),
        ("GetCommandButtonData", "(II)I", ce_get_command_button_data as *const c_void),
        ("BlzFrameSetTexture", "(Hframehandle;SIB)V", blz_frame_set_texture as *const c_void),
        ("BlzLoadTOCFile", "(S)I", blz_load_toc_file as *const c_void),
        ("BlzFrameSetAllPoints", "(II)V", blz_frame_set_all_points as *const c_void),
        ("BlzFrameClearAllPoints", "(I)V", blz_frame_clear_all_points as *const c_void),
        ("BlzFrameShow", "(II)V", blz_frame_show as *const c_void),
        ("BlzFrameIsVisible", "(I)B", blz_frame_is_visible as *const c_void),
        ("BlzFrameGetAlpha", "(I)I", blz_frame_get_alpha as *const c_void),
        ("BlzFrameSetScale", "(IR)V", blz_frame_set_scale as *const c_void),
        ("BlzFrameGetScale", "(I)R", blz_frame_get_scale as *const c_void),
        ("BlzFrameSetEnable", "(IB)V", blz_frame_set_enable as *const c_void),
        ("BlzFrameGetEnable", "(I)B", blz_frame_get_enable as *const c_void),
        ("BlzFrameSetFocus", "(IB)V", blz_frame_set_focus as *const c_void),
        ("BlzFrameSetTextAlignment", "(III)V", blz_frame_set_text_alignment as *const c_void),
        ("BlzFrameCageMouse", "(IB)V", blz_frame_cage_mouse as *const c_void),
        ("BlzFrameSetSize", "(IRR)V", blz_frame_set_size as *const c_void),
        ("BlzFrameSetWidth", "(IR)V", blz_frame_set_width as *const c_void),
        ("BlzFrameSetHeight", "(IR)V", blz_frame_set_height as *const c_void),
        ("BlzFrameSetLevel", "(II)V", blz_frame_set_level as *const c_void),
        ("BlzFrameSetParent", "(II)V", blz_frame_set_parent as *const c_void),
        ("BlzFrameSetTooltip", "(II)V", blz_frame_set_tooltip as *const c_void),
        ("BlzFrameSetAbsPoint", "(IIRR)V", blz_frame_set_abs_point as *const c_void),
        ("BlzFrameSetPoint", "(Hframehandle;Hframepoint;Hframehandle;Hframepoint;RR)V", blz_frame_set_point as *const c_void),
        ("BlzFrameSetText", "(IS)V", blz_frame_set_text as *const c_void),
        ("BlzFrameAddText", "(IS)V", blz_frame_add_text as *const c_void),
        ("BlzFrameSetFont", "(ISRI)V", blz_frame_set_font as *const c_void),
        ("BlzFrameGetText", "(I)S", blz_frame_get_text as *const c_void),
        ("BlzFrameGetTextSizeLimit", "(I)I", blz_frame_get_text_size_limit as *const c_void),
        ("BlzFrameSetTextSizeLimit", "(II)V", blz_frame_set_text_size_limit as *const c_void),
        ("BlzFrameClick", "(I)V", blz_frame_click as *const c_void),
        ("BlzFrameSetValue", "(IR)V", blz_frame_set_value as *const c_void),
        ("BlzFrameGetValue", "(I)R", blz_frame_get_value as *const c_void),
        ("BlzFrameSetMinMaxValue", "(IRR)V", blz_frame_set_min_max_value as *const c_void),
        ("BlzFrameSetStepSize", "(IR)V", blz_frame_set_step_size as *const c_void),
        ("BlzFrameSetModel", "(ISII)V", blz_frame_set_model as *const c_void),
        ("BlzFrameSetSpriteAnimate", "(III)V", blz_frame_set_sprite_animate as *const c_void),
        ("FrameSetFont", "(ISRI)V", blz_frame_set_font as *const c_void),
        ("FrameGetText", "(I)S", blz_frame_get_text as *const c_void),
        ("FrameGetTextSizeLimit", "(I)I", blz_frame_get_text_size_limit as *const c_void),
        ("FrameSetTextSizeLimit", "(II)V", blz_frame_set_text_size_limit as *const c_void),
        ("FrameClick", "(I)V", blz_frame_click as *const c_void),
        ("FrameSetValue", "(IR)V", blz_frame_set_value as *const c_void),
        ("FrameGetValue", "(I)R", blz_frame_get_value as *const c_void),
        ("FrameSetMinMaxValue", "(IRR)V", blz_frame_set_min_max_value as *const c_void),
        ("FrameSetStepSize", "(IR)V", blz_frame_set_step_size as *const c_void),
        ("FrameSetModel", "(ISII)V", blz_frame_set_model as *const c_void),
        ("FrameSetSpriteAnimate", "(III)V", blz_frame_set_sprite_animate as *const c_void),
        ("BlzSimpleFontStringSetText", "(IS)V", blz_simple_font_string_set_text as *const c_void),
        ("BlzTextFrameSetText", "(IS)V", blz_text_frame_set_text as *const c_void),
        ("BlzFrameGetParent", "(I)I", blz_frame_get_parent as *const c_void),
        ("BlzFrameGetChild", "(II)I", blz_frame_get_child as *const c_void),
        ("BlzFrameGetChildrenCount", "(I)I", blz_frame_get_children_count as *const c_void),
        ("BlzFrameGetWidth", "(I)R", blz_frame_get_width as *const c_void),
        ("BlzFrameGetHeight", "(I)R", blz_frame_get_height as *const c_void),
        ("BlzFrameGetX", "(I)R", blz_frame_get_x as *const c_void),
        ("BlzFrameGetY", "(I)R", blz_frame_get_y as *const c_void),
        ("BlzDestroyFrame", "(I)V", blz_destroy_frame as *const c_void),
        ("BlzFrameSetAlpha", "(II)V", blz_frame_set_alpha as *const c_void),
        ("BlzFrameSetVertexColor", "(II)V", blz_frame_set_vertex_color as *const c_void),
        ("BlzFrameSetTextColor", "(II)V", blz_frame_set_text_color as *const c_void),
        ("BlzFrameSetTexCoord", "(IRRRR)V", blz_frame_set_tex_coord as *const c_void),
        ("BlzFrameSetAlphaMode", "(II)V", blz_frame_set_alpha_mode as *const c_void),
        ("BlzFrameGetAlphaMode", "(I)I", blz_frame_get_alpha_mode as *const c_void),
        ("BlzFrameSetBackdropMirrored", "(IB)V", blz_frame_set_backdrop_mirrored as *const c_void),
        ("BlzFrameGetBackdropMirrored", "(I)B", blz_frame_get_backdrop_mirrored as *const c_void),
        ("BlzFrameSetBackdropTileSize", "(IR)V", blz_frame_set_backdrop_tile_size as *const c_void),
        ("BlzFrameGetBackdropTileSize", "(I)R", blz_frame_get_backdrop_tile_size as *const c_void),
        ("BlzFrameSetBackdropBorderSize", "(IR)V", blz_frame_set_backdrop_border_size as *const c_void),
        ("BlzFrameGetBackdropBorderSize", "(I)R", blz_frame_get_backdrop_border_size as *const c_void),
        ("BlzFrameSetBackdropBorderFlag", "(II)V", blz_frame_set_backdrop_border_flag as *const c_void),
        ("BlzFrameGetBackdropBorderFlag", "(I)I", blz_frame_get_backdrop_border_flag as *const c_void),
        ("GetFrameCreateContext", "(I)I", ce_get_frame_create_context as *const c_void),
        ("SetFrameCreateContext", "(II)V", ce_set_frame_create_context as *const c_void),
        ("GetFrameLayerStyle", "(I)I", ce_get_frame_layer_style as *const c_void),
        ("SetFrameLayerStyle", "(II)V", ce_set_frame_layer_style as *const c_void),
        ("GetFrameControlStyle", "(I)I", ce_get_frame_control_style as *const c_void),
        ("SetFrameControlStyle", "(II)V", ce_set_frame_control_style as *const c_void),
        ("GetFrameScale", "(I)R", blz_frame_get_scale as *const c_void),
        ("GetFrameX", "(I)R", blz_frame_get_x as *const c_void),
        ("GetFrameY", "(I)R", blz_frame_get_y as *const c_void),
        ("GetFrameAlphaMode", "(I)I", blz_frame_get_alpha_mode as *const c_void),
        ("SetFrameAlphaMode", "(II)V", blz_frame_set_alpha_mode as *const c_void),
        ("GetFrameBackdropBorderFlag", "(I)I", blz_frame_get_backdrop_border_flag as *const c_void),
        ("SetFrameBackdropBorderFlag", "(II)V", blz_frame_set_backdrop_border_flag as *const c_void),
        ("AddFrameBackdropBorderFlag", "(II)V", blz_frame_add_backdrop_border_flag as *const c_void),
        ("RemoveFrameBackdropBorderFlag", "(II)V", blz_frame_remove_backdrop_border_flag as *const c_void),
        ("GetFrameBackdropMirrored", "(I)B", blz_frame_get_backdrop_mirrored as *const c_void),
        ("SetFrameBackdropMirrored", "(IB)V", blz_frame_set_backdrop_mirrored as *const c_void),
        ("GetFrameBackdropBorderSize", "(I)R", blz_frame_get_backdrop_border_size as *const c_void),
        ("SetFrameBackdropBorderSize", "(IR)V", blz_frame_set_backdrop_border_size as *const c_void),
        ("GetFrameBackdropTileSize", "(I)R", blz_frame_get_backdrop_tile_size as *const c_void),
        ("SetFrameBackdropTileSize", "(IR)V", blz_frame_set_backdrop_tile_size as *const c_void),
        ("GetAdditionalScreenWidth", "()R", ce_get_additional_screen_width as *const c_void),
        ("GetFrameFunctionalChild", "(II)I", ce_get_frame_functional_child as *const c_void),
        ("SetFrameTextColorEx", "(III)V", ce_set_frame_text_color_ex as *const c_void),
        ("SetFrameTexCoord", "(IRRRR)V", blz_frame_set_tex_coord as *const c_void),
        ("ConvertLayerStyleFlag", "(I)I", ce_convert_type as *const c_void),
        ("ConvertControlStyleFlag", "(I)I", ce_convert_type as *const c_void),
        ("ConvertBackdropBorderFlag", "(I)I", ce_convert_type as *const c_void),
        ("ConvertFrameAlphaMode", "(I)I", ce_convert_type as *const c_void),
        ("GetFrameEnable", "(I)B", blz_frame_get_enable as *const c_void),
        ("SetFrameEnable", "(IB)V", blz_frame_set_enable as *const c_void),
        ("IsFrameEnabled", "(I)B", blz_frame_get_enable as *const c_void),
        ("BlzFrameAddBackdropBorderFlag", "(II)V", blz_frame_add_backdrop_border_flag as *const c_void),
        ("BlzFrameRemoveBackdropBorderFlag", "(II)V", blz_frame_remove_backdrop_border_flag as *const c_void),
        ("CreateFrame", "(SIII)I", blz_create_frame as *const c_void),
        ("CreateSimpleFrame", "(SII)I", blz_create_simple_frame as *const c_void),
        ("GetOriginFrame", "(II)I", blz_get_origin_frame as *const c_void),
        ("GetFrameByName", "(SI)I", blz_frame_get_by_name as *const c_void),
    ];
    for (name, sig, func) in natives {
        let c_name = CString::new(name).unwrap();
        let c_sig = CString::new(sig).unwrap();
        match engines::request_plugin_native(c_name, c_sig, func) {
            Ok(_) => logging::info(&format!("frames: queued {name} for registration")),
            Err(e) => logging::error(&format!("frames: failed to queue {name}: {e}")),
        }
    }
}
