use crate::ui::events::UiEvent;

pub fn clear() {
    super::local_scripts::clear();
    super::trigger_events::clear();
    super::engine_events::clear();
    super::sync::on_config_started();
    crate::log_frame_events!("[frames/events] cleared frame event state");
}

#[derive(Debug, Clone)]
pub struct NormalizedFrameEvent {
    pub frame: usize,
    pub event: super::trigger_events::FrameEvent,
    pub value: Option<f32>,
    pub text: Option<String>,
}

fn editbox_event_for_key(key_code: u32) -> Option<super::trigger_events::FrameEvent> {
    use super::trigger_events::FrameEvent;

    if key_code == 13 {
        return Some(FrameEvent::EditBoxEnter);
    }

    // Backspace/delete, space, alphanumeric/numpad keys, and OEM punctuation
    // can mutate an edit box. Modifiers, navigation and function keys cannot.
    let changes_text = matches!(key_code, 8 | 32 | 46)
        || (48..=111).contains(&key_code)
        || (186..=226).contains(&key_code);

    changes_text.then_some(FrameEvent::EditBoxTextChanged)
}

fn bounded_frame_text(frame: usize) -> String {
    let text = unsafe { wc3::frames::queries::text_value(frame) }.unwrap_or_default();
    if text.len() <= 250 {
        return text;
    }

    // Keep W3CE's 250-byte wire budget without slicing through UTF-8.
    let mut boundary = 250;
    while !text.is_char_boundary(boundary) {
        boundary -= 1;
    }
    text[..boundary].to_owned()
}

fn normalized(
    frame: usize,
    event: super::trigger_events::FrameEvent,
    value: Option<f32>,
    text: Option<String>,
) -> NormalizedFrameEvent {
    NormalizedFrameEvent {
        frame,
        event,
        value,
        text,
    }
}

fn normalize_ui_event(event: UiEvent) -> Option<NormalizedFrameEvent> {
    use super::trigger_events::FrameEvent as TE;
    use wc3::frames::input::*;

    Some(match event.event_id {
        CONTROL_CLICK_EVENT => normalized(event.frame, TE::ControlClick, None, None),
        CONTROL_TRACK_EVENT => {
            let tracked = if unsafe {
                wc3::frames::queries::control_is_hovered(event.frame)
            } {
                TE::MouseEnter
            } else {
                TE::MouseLeave
            };
            normalized(event.frame, tracked, None, None)
        }
        MOUSE_EVENT_PRESS => normalized(
            event.frame,
            TE::MouseDown,
            event.mouse_button.map(|value| value as f32),
            None,
        ),
        MOUSE_EVENT_RELEASE => normalized(
            event.frame,
            TE::MouseUp,
            event.mouse_button.map(|value| value as f32),
            None,
        ),
        MOUSE_EVENT_SCROLL => normalized(
            event.frame,
            TE::MouseWheel,
            event.value,
            None,
        ),
        CHECKBOX_CHANGE_EVENT => {
            let changed = if unsafe {
                wc3::frames::queries::control_is_checked(event.frame)
            } {
                TE::CheckboxChecked
            } else {
                TE::CheckboxUnchecked
            };
            normalized(event.frame, changed, None, None)
        }
        KEY_EVENT_UP => {
            let frame_event = event.key_code.and_then(editbox_event_for_key)?;
            normalized(
                event.frame,
                frame_event,
                None,
                Some(bounded_frame_text(event.frame)),
            )
        }
        MENU_SELECTION_CHANGED_EVENT => normalized(
            event.frame,
            TE::PopupMenuItemChanged,
            unsafe { wc3::frames::queries::frame_value(event.frame) },
            None,
        ),
        SLIDER_VALUE_CHANGE_EVENT => normalized(
            event.frame,
            TE::SliderValueChanged,
            unsafe { wc3::frames::queries::frame_value(event.frame) },
            None,
        ),
        DIALOG_EVENT => normalized(event.frame, TE::DialogCancel, None, None),
        DIALOG_OK_EVENT => normalized(event.frame, TE::DialogAccept, None, None),
        LISTBOX_ITEM_SELECTED_EVENT => {
            normalized(event.frame, TE::ListBoxItemSelect, None, None)
        }
        LISTBOX_ITEM_DOUBLE_CLICK_EVENT => {
            normalized(event.frame, TE::ListBoxItemDoubleClick, None, None)
        }
        LISTBOX_SELECTION_CHANGED_EVENT => {
            normalized(event.frame, TE::ListBoxItemChanged, None, None)
        }
        SIMPLE_FRAME_CLICK_EVENT => {
            normalized(event.frame, TE::SimpleFrameClick, None, None)
        }
        _ => return None,
    })
}

pub fn on_ui_event(raw_event: UiEvent) {
    let Some(event) = normalize_ui_event(raw_event) else {
        return;
    };

    // Synchronized listeners retain the existing multiplayer-safe transport.
    if super::trigger_events::has_registration(event.frame, event.event) {
        let payload = event
            .text
            .clone()
            .or_else(|| event.value.map(|value| value.to_string()));
        super::sync::emit(event.frame, event.event, payload.as_deref());
    }

    // Local scripts execute immediately and never assign a sync frame id.
    super::local_scripts::dispatch(&event);
}

#[cfg(test)]
mod tests {
    use super::editbox_event_for_key;
    use super::super::trigger_events::FrameEvent;

    #[test]
    fn enter_is_distinct_from_text_change() {
        assert_eq!(
            editbox_event_for_key(13),
            Some(FrameEvent::EditBoxEnter)
        );
    }

    #[test]
    fn text_mutating_keys_are_accepted() {
        for key in [8, 32, 46, 48, 65, 90, 96, 111, 186, 226] {
            assert_eq!(
                editbox_event_for_key(key),
                Some(FrameEvent::EditBoxTextChanged),
                "key {key}"
            );
        }
    }

    #[test]
    fn modifiers_navigation_and_function_keys_are_ignored() {
        for key in [16, 17, 18, 27, 33, 37, 45, 112, 123, 164, 165] {
            assert_eq!(editbox_event_for_key(key), None, "key {key}");
        }
    }
}
