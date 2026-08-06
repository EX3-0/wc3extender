use core::ffi::c_void;

use crate::hooks as hook_manager;

use wc3::frames::input::{self, UiEventRef};

#[derive(Debug, Clone, Copy)]
pub struct UiEvent {
    pub frame: usize,
    pub event_id: u32,
    pub value: Option<f32>,
    pub key_code: Option<u32>,
    pub mouse_button: Option<i32>,
}

unsafe fn capture_event(this: *mut c_void, event: *mut c_void) -> UiEvent {
    let event = unsafe { UiEventRef::from_raw(event) };
    let event_id = event.map(UiEventRef::event_id).unwrap_or(0);
    let mut frame = this as usize;

    if input::is_mouse_event(event_id) {
        if let Some(hovered) = unsafe { input::hovered_frame() } {
            frame = hovered;
        }
    }

    UiEvent {
        frame,
        event_id,
        value: event.and_then(UiEventRef::wheel_steps),
        key_code: event.and_then(UiEventRef::key_code),
        mouse_button: event.and_then(UiEventRef::mouse_button),
    }
}

pub unsafe extern "thiscall" fn c_observer_dispatch_event_handler(
    this: *mut c_void,
    event: *mut c_void,
) -> i32 {
    let ui_event = unsafe { capture_event(this, event) };
    crate::natives::frames::events::on_ui_event(ui_event);

    let tramp = hook_manager::trampoline(crate::addresses::get().frames.c_observer_dispatch_event)
        .expect("c_observer_dispatch_event trampoline missing");
    let original: crate::ui::hooks::CObserverDispatchEventFn =
        unsafe { core::mem::transmute(tramp) };
    unsafe { original(this, event) }
}
