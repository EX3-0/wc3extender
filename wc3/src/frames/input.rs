//! Typed access to Warcraft III 1.29 UI input events.
//!
//! Engine layout knowledge belongs here. Consumers receive normalized values
//! and never read event-structure offsets or invoke frame engine functions.

use core::ffi::c_void;

use crate::addresses;

// Warcraft III 1.29 EventId values. Keep these centralized beside the
// typed CEvent view so higher layers never duplicate engine constants.
pub const MOUSE_EVENT_PRESS: u32 = 1_074_069_704;
pub const MOUSE_EVENT_RELEASE: u32 = 1_074_069_705;
pub const MOUSE_EVENT_SCROLL: u32 = 1_074_069_709;
pub const KEY_EVENT_UP: u32 = 1_074_135_142;
pub const CONTROL_CLICK_EVENT: u32 = 1_074_331_748;
pub const CONTROL_TRACK_EVENT: u32 = 1_074_331_750;
pub const SIMPLE_FRAME_CLICK_EVENT: u32 = 1_074_462_821;
pub const CHECKBOX_CHANGE_EVENT: u32 = 1_074_528_356;
pub const LISTBOX_ITEM_SELECTED_EVENT: u32 = 1_074_659_428;
pub const LISTBOX_ITEM_DOUBLE_CLICK_EVENT: u32 = 1_074_659_429;
pub const LISTBOX_SELECTION_CHANGED_EVENT: u32 = 1_074_724_964;
pub const SLIDER_VALUE_CHANGE_EVENT: u32 = 1_074_790_500;
pub const DIALOG_EVENT: u32 = 1_074_921_572;
pub const DIALOG_OK_EVENT: u32 = 1_074_921_573;
pub const MENU_SELECTION_CHANGED_EVENT: u32 = 1_074_987_108;

const EVENT_ID_OFFSET: usize = 0x08;
const KEY_CODE_OFFSET: usize = 0x10;
const MOUSE_BUTTON_OFFSET: usize = 0x14;
const MOUSE_WHEEL_DELTA_OFFSET: usize = 0x2C;
const MOUSE_WHEEL_DELTA_PER_STEP: f32 = 120.0;

type CLayerFindLayerUnderCursorFn =
    unsafe extern "thiscall" fn(layer: usize, mouse_event: usize) -> usize;

/// Borrowed view over an engine-owned UI event.
///
/// The event is valid only for the duration of the observer dispatch call.
#[derive(Debug, Clone, Copy)]
pub struct UiEventRef {
    ptr: *const u8,
}

impl UiEventRef {
    /// # Safety
    ///
    /// `ptr` must either be null or point to an engine UI event that remains
    /// alive while this view is read.
    pub unsafe fn from_raw(ptr: *const c_void) -> Option<Self> {
        (!ptr.is_null()).then_some(Self {
            ptr: ptr.cast::<u8>(),
        })
    }

    pub fn event_id(self) -> u32 {
        unsafe { self.ptr.add(EVENT_ID_OFFSET).cast::<u32>().read_unaligned() }
    }

    /// Returns the virtual-key code carried by Warcraft's key-up event.
    pub fn key_code(self) -> Option<u32> {
        (self.event_id() == KEY_EVENT_UP).then(|| unsafe {
            self.ptr.add(KEY_CODE_OFFSET).cast::<u32>().read_unaligned()
        })
    }

    /// Returns the raw mouse-button value for press/release events.
    pub fn mouse_button(self) -> Option<i32> {
        matches!(self.event_id(), MOUSE_EVENT_PRESS | MOUSE_EVENT_RELEASE).then(|| unsafe {
            self.ptr.add(MOUSE_BUTTON_OFFSET).cast::<i32>().read_unaligned()
        })
    }

    /// Returns normalized wheel steps for a mouse-wheel event.
    ///
    /// Warcraft stores wheel delta in Win32 units: +120 is one notch up and
    /// -120 is one notch down.
    pub fn wheel_steps(self) -> Option<f32> {
        if self.event_id() != MOUSE_EVENT_SCROLL {
            return None;
        }

        let delta = unsafe {
            self.ptr
                .add(MOUSE_WHEEL_DELTA_OFFSET)
                .cast::<i32>()
                .read_unaligned()
        };
        Some(delta as f32 / MOUSE_WHEEL_DELTA_PER_STEP)
    }
}

pub fn is_mouse_event(event_id: u32) -> bool {
    matches!(
        event_id,
        MOUSE_EVENT_PRESS | MOUSE_EVENT_RELEASE | MOUSE_EVENT_SCROLL
    )
}

/// Returns the topmost UI frame under Warcraft's current mouse position.
///
/// # Safety
///
/// Must be called from Warcraft's UI thread while the frame layer is valid.
pub unsafe fn hovered_frame() -> Option<usize> {
    let addrs = addresses::get();
    let active_layer =
        unsafe { (addrs.frames.c_layer_active_layer as *const usize).read_unaligned() };
    if active_layer == 0 {
        return None;
    }

    let find_under_cursor: CLayerFindLayerUnderCursorFn =
        unsafe { core::mem::transmute(addrs.frames.c_layer_find_under_cursor) };
    let frame = unsafe {
        find_under_cursor(
            active_layer,
            addrs.frames.c_layer_find_under_cursor_arg,
        )
    };
    (frame != 0).then_some(frame)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event_bytes(
        event_id: u32,
        key_code: u32,
        mouse_button: i32,
        wheel_delta: i32,
    ) -> [u8; 0x30] {
        let mut bytes = [0u8; 0x30];
        bytes[EVENT_ID_OFFSET..EVENT_ID_OFFSET + 4]
            .copy_from_slice(&event_id.to_ne_bytes());
        bytes[KEY_CODE_OFFSET..KEY_CODE_OFFSET + 4]
            .copy_from_slice(&key_code.to_ne_bytes());
        bytes[MOUSE_BUTTON_OFFSET..MOUSE_BUTTON_OFFSET + 4]
            .copy_from_slice(&mouse_button.to_ne_bytes());
        bytes[MOUSE_WHEEL_DELTA_OFFSET..MOUSE_WHEEL_DELTA_OFFSET + 4]
            .copy_from_slice(&wheel_delta.to_ne_bytes());
        bytes
    }

    #[test]
    fn normalizes_positive_wheel_notch() {
        let bytes = event_bytes(MOUSE_EVENT_SCROLL, 0, 0, 120);
        let event = unsafe { UiEventRef::from_raw(bytes.as_ptr().cast()).unwrap() };
        assert_eq!(event.wheel_steps(), Some(1.0));
    }

    #[test]
    fn normalizes_negative_wheel_notch() {
        let bytes = event_bytes(MOUSE_EVENT_SCROLL, 0, 0, -120);
        let event = unsafe { UiEventRef::from_raw(bytes.as_ptr().cast()).unwrap() };
        assert_eq!(event.wheel_steps(), Some(-1.0));
    }

    #[test]
    fn ignores_wheel_field_for_other_events() {
        let bytes = event_bytes(MOUSE_EVENT_PRESS, 0, 1, 120);
        let event = unsafe { UiEventRef::from_raw(bytes.as_ptr().cast()).unwrap() };
        assert_eq!(event.wheel_steps(), None);
    }

    #[test]
    fn reads_key_code_only_for_key_up() {
        let bytes = event_bytes(KEY_EVENT_UP, 13, 0, 0);
        let event = unsafe { UiEventRef::from_raw(bytes.as_ptr().cast()).unwrap() };
        assert_eq!(event.key_code(), Some(13));

        let bytes = event_bytes(CONTROL_CLICK_EVENT, 13, 0, 0);
        let event = unsafe { UiEventRef::from_raw(bytes.as_ptr().cast()).unwrap() };
        assert_eq!(event.key_code(), None);
    }

    #[test]
    fn reads_mouse_button_only_for_press_and_release() {
        let bytes = event_bytes(MOUSE_EVENT_RELEASE, 0, 2, 0);
        let event = unsafe { UiEventRef::from_raw(bytes.as_ptr().cast()).unwrap() };
        assert_eq!(event.mouse_button(), Some(2));

        let bytes = event_bytes(KEY_EVENT_UP, 65, 2, 0);
        let event = unsafe { UiEventRef::from_raw(bytes.as_ptr().cast()).unwrap() };
        assert_eq!(event.mouse_button(), None);
    }

    #[test]
    fn rejects_null_event_pointer() {
        assert!(unsafe { UiEventRef::from_raw(core::ptr::null()) }.is_none());
    }
}
