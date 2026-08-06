//! Warcraft frame-event mapping and engine observer subscriptions.
//!
//! JASS trigger registrations and local script callbacks share this layer so
//! each `(frame, engine event)` is subscribed exactly once. Event capture
//! remains centralized in `ui::events`; this module only maps and subscribes.

use core::ffi::c_void;
use std::collections::HashSet;
use std::sync::{Mutex, OnceLock};

use crate::addresses;
use crate::logging;

use super::frame_registry;
use super::frame_type::FrameType;
use super::trigger_events::FrameEvent;
use wc3::frames::input::{
    CHECKBOX_CHANGE_EVENT,
    CONTROL_CLICK_EVENT,
    CONTROL_TRACK_EVENT,
    DIALOG_EVENT,
    DIALOG_OK_EVENT,
    KEY_EVENT_UP,
    LISTBOX_ITEM_DOUBLE_CLICK_EVENT,
    LISTBOX_ITEM_SELECTED_EVENT,
    LISTBOX_SELECTION_CHANGED_EVENT,
    MENU_SELECTION_CHANGED_EVENT,
    MOUSE_EVENT_PRESS,
    MOUSE_EVENT_RELEASE,
    MOUSE_EVENT_SCROLL,
    SIMPLE_FRAME_CLICK_EVENT,
    SLIDER_VALUE_CHANGE_EVENT,
};

type CObserverRegisterEventFn =
    unsafe extern "thiscall" fn(*mut c_void, u32, u32, *mut c_void) -> i32;
type CSimpleFrameRegisterEventFn =
    unsafe extern "thiscall" fn(*mut c_void, i32, *mut c_void) -> i32;

fn subscriptions() -> &'static Mutex<HashSet<(usize, u32)>> {
    static SUBSCRIPTIONS: OnceLock<Mutex<HashSet<(usize, u32)>>> = OnceLock::new();
    SUBSCRIPTIONS.get_or_init(|| Mutex::new(HashSet::new()))
}

pub fn clear() {
    subscriptions().lock().unwrap().clear();
}

/// CE's public frame-event to Warcraft engine-event mapping.
pub fn engine_event_id(event: FrameEvent) -> Option<u32> {
    Some(match event {
        FrameEvent::ControlClick => CONTROL_CLICK_EVENT,
        FrameEvent::MouseEnter | FrameEvent::MouseLeave => CONTROL_TRACK_EVENT,
        FrameEvent::MouseUp => MOUSE_EVENT_RELEASE,
        FrameEvent::MouseDown => MOUSE_EVENT_PRESS,
        FrameEvent::MouseWheel => MOUSE_EVENT_SCROLL,
        FrameEvent::CheckboxChecked | FrameEvent::CheckboxUnchecked => {
            CHECKBOX_CHANGE_EVENT
        }
        FrameEvent::EditBoxTextChanged | FrameEvent::EditBoxEnter => KEY_EVENT_UP,
        FrameEvent::PopupMenuItemChanged => MENU_SELECTION_CHANGED_EVENT,
        FrameEvent::SliderValueChanged => SLIDER_VALUE_CHANGE_EVENT,
        FrameEvent::DialogCancel => DIALOG_EVENT,
        FrameEvent::DialogAccept => DIALOG_OK_EVENT,
        FrameEvent::ListBoxItemSelect => LISTBOX_ITEM_SELECTED_EVENT,
        FrameEvent::ListBoxItemDoubleClick => LISTBOX_ITEM_DOUBLE_CLICK_EVENT,
        FrameEvent::ListBoxItemChanged => LISTBOX_SELECTION_CHANGED_EVENT,
        FrameEvent::SimpleFrameClick => SIMPLE_FRAME_CLICK_EVENT,
        // CE exposes these enum values but has no engine-event mapping for
        // either one, so registration must fail cleanly.
        FrameEvent::MouseDoubleClick | FrameEvent::SpriteAnimUpdate => return None,
    })
}

/// Subscribe a frame to a raw Warcraft engine event.
///
/// Returns true when the subscription exists after the call. Duplicate calls
/// are harmless and do not register duplicate engine observers.
pub fn subscribe_raw(frame: usize, engine_event: u32) -> bool {
    if frame == 0 {
        return false;
    }

    let key = (frame, engine_event);
    {
        let mut registered = subscriptions().lock().unwrap();
        if registered.contains(&key) {
            return true;
        }

        let _result = unsafe {
            if frame_registry::is_simple(frame) {
                let register: CSimpleFrameRegisterEventFn = core::mem::transmute(
                    addresses::get().frames.c_simple_frame_register_event,
                );
                let game_ui = wc3::frames::queries::get_game_ui() as *mut c_void;
                register(frame as *mut c_void, 0, game_ui)
            } else {
                let register: CObserverRegisterEventFn = core::mem::transmute(
                    addresses::get().frames.c_observer_register_event,
                );
                let parent = frame_registry::parent(frame);
                let observer = if parent == 0 {
                    wc3::frames::queries::get_game_ui()
                } else {
                    parent
                };
                register(
                    frame as *mut c_void,
                    engine_event,
                    engine_event,
                    observer as *mut c_void,
                )
            }
        };

        // CE does not interpret the engine return as a success flag. Reaching
        // the call with a valid frame is sufficient, so retain the subscription
        // regardless of the opaque integer result.
        registered.insert(key);
        crate::log_frame_events!(
            "[frames/engine_events] subscribed frame=0x{frame:x} event={engine_event} result={_result}"
        );
    }

    true
}

fn event_supported_by_frame(frame: usize, event: FrameEvent) -> bool {
    let frame_type = unsafe { frame_registry::frame_type(frame) };
    match event {
        FrameEvent::CheckboxChecked | FrameEvent::CheckboxUnchecked => matches!(
            frame_type,
            FrameType::CCheckBox | FrameType::CGlueCheckBoxWar3
        ),
        FrameEvent::PopupMenuItemChanged => matches!(
            frame_type,
            FrameType::CPopupMenu | FrameType::CGluePopupMenuWar3
        ),
        FrameEvent::SliderValueChanged => frame_type == FrameType::CSlider,
        FrameEvent::EditBoxTextChanged | FrameEvent::EditBoxEnter => matches!(
            frame_type,
            FrameType::CEditBox
                | FrameType::CChatEditBox
                | FrameType::CGlueEditBoxWar3
                | FrameType::CChatEditBar
        ),
        _ => true,
    }
}

pub fn subscribe_frame_event(frame: usize, event: FrameEvent) -> bool {
    if frame == 0 || !unsafe { frame_registry::is_valid(frame) } {
        return false;
    }

    if !event_supported_by_frame(frame, event) {
        let frame_type = unsafe { frame_registry::frame_type(frame) };
        logging::warn(&format!(
            "[frames/engine_events] unsupported {event:?} for frame=0x{frame:x} type={frame_type:?}"
        ));
        return false;
    }

    let Some(engine_event) = engine_event_id(event) else {
        logging::warn(&format!(
            "[frames/engine_events] no engine mapping for {event:?}"
        ));
        return false;
    };
    subscribe_raw(frame, engine_event)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_editbox_events_to_shared_key_up_event() {
        assert_eq!(
            engine_event_id(FrameEvent::EditBoxTextChanged),
            Some(KEY_EVENT_UP)
        );
        assert_eq!(
            engine_event_id(FrameEvent::EditBoxEnter),
            Some(KEY_EVENT_UP)
        );
    }

    #[test]
    fn maps_state_pairs_to_shared_engine_events() {
        assert_eq!(
            engine_event_id(FrameEvent::MouseEnter),
            engine_event_id(FrameEvent::MouseLeave)
        );
        assert_eq!(
            engine_event_id(FrameEvent::CheckboxChecked),
            engine_event_id(FrameEvent::CheckboxUnchecked)
        );
    }

    #[test]
    fn rejects_ce_events_without_engine_mappings() {
        assert_eq!(engine_event_id(FrameEvent::MouseDoubleClick), None);
        assert_eq!(engine_event_id(FrameEvent::SpriteAnimUpdate), None);
    }
}
