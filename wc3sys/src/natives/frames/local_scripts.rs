//! Immediate, client-local frame scripts.
//!
//! Registrations own hidden Warcraft triggers, not a parallel callback queue.
//! Local UI events therefore execute through the same `FrameEventTrigger` and
//! `crate::triggers::emit` suffix as synchronized frame triggers, but skip the
//! network transport entirely. Callers must restrict callbacks to local visual
//! state; synchronized game mutations belong on `BlzTriggerRegisterFrameEvent`.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use crate::logging;

use super::events::NormalizedFrameEvent;
use super::frame_registry;
use super::trigger_events::{self, FrameEvent};

#[derive(Debug)]
struct LocalScript {
    trigger: u32,
}

fn registry() -> &'static Mutex<HashMap<(usize, FrameEvent), LocalScript>> {
    static REGISTRY: OnceLock<Mutex<HashMap<(usize, FrameEvent), LocalScript>>> =
        OnceLock::new();
    REGISTRY.get_or_init(|| Mutex::new(HashMap::new()))
}

fn dispatch_event(frame: usize, requested: FrameEvent) -> FrameEvent {
    if requested == FrameEvent::ControlClick
        && unsafe { frame_registry::is_simple(frame) }
    {
        FrameEvent::SimpleFrameClick
    } else {
        requested
    }
}

fn destroy_script(script: LocalScript) {
    wc3::triggers::destroy(script.trigger);
}

pub fn clear() {
    let scripts = {
        let mut registered = registry().lock().unwrap();
        registered.drain().map(|(_, script)| script).collect::<Vec<_>>()
    };
    for script in scripts {
        destroy_script(script);
    }
}

pub fn remove_frame(frame: usize) {
    let scripts = {
        let mut registered = registry().lock().unwrap();
        let keys = registered
            .keys()
            .filter(|(registered_frame, _)| *registered_frame == frame)
            .copied()
            .collect::<Vec<_>>();
        keys.into_iter()
            .filter_map(|key| registered.remove(&key))
            .collect::<Vec<_>>()
    };
    for script in scripts {
        destroy_script(script);
    }
}

pub fn set(frame: usize, event_id: i32, callback_id: u32) -> bool {
    let Some(requested_event) = FrameEvent::from_i32(event_id) else {
        logging::warn(&format!(
            "[frames/local_scripts] unknown frame event id {event_id}"
        ));
        return false;
    };

    if frame == 0 || !unsafe { frame_registry::is_valid(frame) } {
        return false;
    }

    let event = dispatch_event(frame, requested_event);
    let key = (frame, event);

    if callback_id == 0 {
        let old = registry().lock().unwrap().remove(&key);
        if let Some(script) = old {
            destroy_script(script);
        }
        return true;
    }

    if !super::engine_events::subscribe_frame_event(frame, requested_event) {
        return false;
    }

    let Some(trigger) = wc3::triggers::create_with_action(callback_id) else {
        logging::warn(&format!(
            "[frames/local_scripts] failed to create trigger for frame=0x{frame:x} event={requested_event:?}"
        ));
        return false;
    };

    let old = registry()
        .lock()
        .unwrap()
        .insert(key, LocalScript { trigger });
    if let Some(script) = old {
        destroy_script(script);
    }

    crate::log_frame_events!(
        "[frames/local_scripts] set frame=0x{frame:x} requested={requested_event:?} dispatch={event:?} trigger=0x{trigger:x}"
    );
    true
}

pub fn dispatch(event: &NormalizedFrameEvent) {
    let trigger = registry()
        .lock()
        .unwrap()
        .get(&(event.frame, event.event))
        .map(|script| script.trigger);

    let Some(trigger) = trigger else {
        return;
    };

    let (value, text) =
        event.event.trigger_payload(event.value, event.text.clone());
    trigger_events::fire_trigger(
        trigger,
        event.frame,
        event.event,
        value,
        text,
        wc3::jass::raw::get_local_player(),
    );
}
