//! Frame-event trigger registry + emitter.
//!
//! Registrations live here (`BlzTriggerRegisterFrameEvent`). Firing builds
//! a `FrameEventTrigger` override and calls `crate::triggers::emit`, so the
//! four `BlzGetTriggerFrame{,Event,Value,Text}` natives can read the
//! payload back through the shared trigger override stack.
//!
//! `FrameEventTrigger` is hand-written (not `custom_trigger!` macro'd)
//! because its `value` and `text` slots are already `Option<T>` — a real
//! "was this even present in this event" signal, unlike the always-populated
//! frame / event-id fields.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use crate::jass::raw;
use super::frame_registry;

#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FrameEvent {
    ControlClick = 1,
    MouseEnter = 2,
    MouseLeave = 3,
    MouseUp = 4,
    MouseDown = 5,
    MouseWheel = 6,
    CheckboxChecked = 7,
    CheckboxUnchecked = 8,
    EditBoxTextChanged = 9,
    PopupMenuItemChanged = 10,
    MouseDoubleClick = 11,
    SpriteAnimUpdate = 12,
    SliderValueChanged = 13,
    DialogCancel = 14,
    DialogAccept = 15,
    EditBoxEnter = 16,
    ListBoxItemSelect = 17,
    ListBoxItemDoubleClick = 18,
    ListBoxItemChanged = 19,
    SimpleFrameClick = 20,
}

impl FrameEvent {
    pub(crate) fn from_i32(value: i32) -> Option<Self> {
        match value {
            1 => Some(Self::ControlClick),
            2 => Some(Self::MouseEnter),
            3 => Some(Self::MouseLeave),
            4 => Some(Self::MouseUp),
            5 => Some(Self::MouseDown),
            6 => Some(Self::MouseWheel),
            7 => Some(Self::CheckboxChecked),
            8 => Some(Self::CheckboxUnchecked),
            9 => Some(Self::EditBoxTextChanged),
            10 => Some(Self::PopupMenuItemChanged),
            11 => Some(Self::MouseDoubleClick),
            12 => Some(Self::SpriteAnimUpdate),
            13 => Some(Self::SliderValueChanged),
            14 => Some(Self::DialogCancel),
            15 => Some(Self::DialogAccept),
            16 => Some(Self::EditBoxEnter),
            17 => Some(Self::ListBoxItemSelect),
            18 => Some(Self::ListBoxItemDoubleClick),
            19 => Some(Self::ListBoxItemChanged),
            20 => Some(Self::SimpleFrameClick),
            _ => None,
        }
    }

    /// Coerce a captured payload to the same shape produced after a sync
    /// round-trip. Numeric events expose only `value`; all other events expose
    /// text, using an empty string when the wire payload is empty.
    pub(crate) fn trigger_payload(
        self,
        value: Option<f32>,
        text: Option<String>,
    ) -> (Option<f32>, Option<String>) {
        match self {
            Self::SliderValueChanged
            | Self::PopupMenuItemChanged
            | Self::MouseWheel
            | Self::MouseUp
            | Self::MouseDown => (value, None),
            _ => (None, Some(text.unwrap_or_default())),
        }
    }
}

/// Override bag active while a frame trigger is firing. Populates the
/// standard triggering-trigger/player/event-id trio and the four
/// frame-specific `BlzGetTriggerFrame*` getters.
pub struct FrameEventTrigger {
    pub trigger: u32,
    pub player: u32,
    pub event_id: i32,
    pub frame: usize,
    pub frame_event: i32,
    pub value: Option<f32>,
    pub text: Option<String>,
}

impl wc3::EngineOverride for FrameEventTrigger {
    fn triggering_trigger(&self) -> Option<u32> { Some(self.trigger) }
    fn triggering_player(&self)  -> Option<u32> { Some(self.player) }
    fn trigger_event_id(&self)   -> Option<i32> { Some(self.event_id) }
    fn trigger_frame(&self)      -> Option<usize> { Some(self.frame) }
    fn trigger_frame_event(&self) -> Option<i32> { Some(self.frame_event) }
    fn trigger_frame_value(&self) -> Option<f32> { self.value }
    fn trigger_frame_text(&self)  -> Option<String> { self.text.clone() }
}

#[derive(Debug, Clone)]
struct RegisteredFrameTrigger {
    trigger: u32,
    frame_event: FrameEvent,
}

static REGISTRY: OnceLock<Mutex<HashMap<usize, Vec<RegisteredFrameTrigger>>>> = OnceLock::new();

fn registry() -> &'static Mutex<HashMap<usize, Vec<RegisteredFrameTrigger>>> {
    REGISTRY.get_or_init(|| Mutex::new(HashMap::new()))
}

pub fn clear() {
    registry().lock().unwrap().clear();
}

pub fn register_frame_event(trigger: u32, frame: usize, event_id: i32) -> i32 {
    let Some(frame_event) = FrameEvent::from_i32(event_id) else {
        return 0;
    };

    if trigger == 0 {
        return 0;
    }

    if !super::engine_events::subscribe_frame_event(frame, frame_event) {
        return 0;
    }

    // Registration order is deterministic across clients, so assign the
    // cross-client ID here rather than waiting until one client sends.
    super::frame_ids::assign_or_get(frame);

    registry()
        .lock()
        .unwrap()
        .entry(frame)
        .or_default()
        .push(RegisteredFrameTrigger {
            trigger,
            frame_event,
        });

    if unsafe { frame_registry::is_simple(frame) } && frame_event == FrameEvent::ControlClick {
        registry()
            .lock()
            .unwrap()
            .entry(frame)
            .or_default()
            .push(RegisteredFrameTrigger {
                trigger,
                frame_event: FrameEvent::SimpleFrameClick,
            });
    }

    crate::log_frame_events!(
        "[frames/trigger_events] registered trigger=0x{trigger:x} frame=0x{frame:x} event={:?}",
        frame_event
    );

    0
}

pub fn has_registration(frame: usize, frame_event: FrameEvent) -> bool {
    registry()
        .lock()
        .unwrap()
        .get(&frame)
        .is_some_and(|entries| {
            entries.iter().any(|entry| entry.frame_event == frame_event)
        })
}

pub(crate) fn fire_trigger(
    trigger: u32,
    frame: usize,
    frame_event: FrameEvent,
    value: Option<f32>,
    text: Option<String>,
    player: u32,
) {
    let context = FrameEventTrigger {
        trigger,
        player,
        event_id: frame_event as i32,
        frame,
        frame_event: frame_event as i32,
        value,
        text,
    };

    crate::triggers::emit(trigger, context);
}

pub fn fire_frame_event(
    frame: usize,
    frame_event: FrameEvent,
    value: Option<f32>,
    text: Option<String>,
    player: u32,
) {
    let entries = registry()
        .lock()
        .unwrap()
        .get(&frame)
        .cloned()
        .unwrap_or_default();

    for entry in entries {
        if entry.frame_event != frame_event {
            continue;
        }

        fire_trigger(
            entry.trigger,
            frame,
            frame_event,
            value,
            text.clone(),
            player,
        );
    }
}

pub unsafe extern "C" fn trigger_register_frame_event(trigger: u32, frame: u32, event_id: u32) -> i32 {
    register_frame_event(trigger, frame as usize, event_id as i32)
}

pub unsafe extern "C" fn get_trigger_frame() -> u32 {
    crate::triggers::resolve(|o| o.trigger_frame())
        .unwrap_or(0) as u32
}

pub unsafe extern "C" fn get_trigger_frame_event() -> u32 {
    crate::triggers::resolve(|o| o.trigger_frame_event())
        .unwrap_or(0) as u32
}

pub unsafe extern "C" fn get_trigger_frame_value() -> u32 {
    crate::triggers::resolve(|o| o.trigger_frame_value())
        .unwrap_or(0.0)
        .to_bits()
}

pub unsafe extern "C" fn get_trigger_frame_text() -> u32 {
    let Some(text) = crate::triggers::resolve(|o| o.trigger_frame_text()) else {
        return 0;
    };

    let Ok(c_text) = std::ffi::CString::new(text) else {
        return 0;
    };

    raw::make_jass_string(c_text.as_ptr() as *const u8) as u32
}
