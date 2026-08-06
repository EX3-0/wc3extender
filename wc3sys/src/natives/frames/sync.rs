//! Frame event sync — W3CE-compatible `w3ce::Frame` namespace.
//!
//! Frame events are inherently player-local: a click happens on one
//! client's machine. If the JASS trigger fires only on that client, the
//! game desyncs — units get spawned locally, buttons update locally, and
//! the lockstep sim breaks. W3CE solved this by broadcasting frame events
//! through Blizzard's sync channel and firing the JASS trigger from the
//! *receive* path on every client.
//!
//! We follow the same design. On a local UI event, `emit` broadcasts under
//! `w3ce::Frame` with `prefix = frameEventName` and `data = text-or-value`.
//! On receive, the subscriber decodes the payload and calls
//! `trigger_events::fire_frame_event` — which is the same entry point the
//! old inline path used to call. That fires the JASS trigger on every
//! client identically.
//!
//! Wire format (W3CE-compatible):
//!
//!   * namespace = `"w3ce::Frame"`
//!   * prefix    = frame event name, e.g. `"CONTROL_CLICK"`
//!   * data      = event text (mouse-wheel delta, editbox text, slider value
//!                 stringified, mouse button index, …). Empty for events
//!                 that carry no payload.
//!   * value     = frame id (from `frame_ids`)

use crate::lifecycle::{self, events::SyncPacketReceived};
use crate::logging;
use crate::natives::sync;

use super::frame_ids;
use super::trigger_events::{self, FrameEvent};

/// Wire namespace. W3CE-compatible.
pub const NAMESPACE_FRAME: &str = "w3ce::Frame";

/// Wire name for a frame event. Must match the strings W3CE emits so a
/// W3CE-hosted client and a wc3sys-hosted client can interoperate.
fn frame_event_wire_name(event: FrameEvent) -> &'static str {
    match event {
        FrameEvent::ControlClick           => "CONTROL_CLICK",
        FrameEvent::MouseEnter             => "MOUSE_ENTER",
        FrameEvent::MouseLeave             => "MOUSE_LEAVE",
        FrameEvent::MouseUp                => "MOUSE_UP",
        FrameEvent::MouseDown              => "MOUSE_DOWN",
        FrameEvent::MouseWheel             => "MOUSE_WHEEL",
        FrameEvent::CheckboxChecked        => "CHECKBOX_CHECKED",
        FrameEvent::CheckboxUnchecked      => "CHECKBOX_UNCHECKED",
        FrameEvent::EditBoxTextChanged     => "EDITBOX_TEXT_CHANGED",
        FrameEvent::PopupMenuItemChanged   => "POPUPMENU_ITEM_CHANGED",
        FrameEvent::MouseDoubleClick       => "MOUSE_DOUBLECLICK",
        FrameEvent::SpriteAnimUpdate       => "SPRITE_ANIM_UPDATE",
        FrameEvent::SliderValueChanged     => "SLIDER_VALUE_CHANGED",
        FrameEvent::DialogCancel           => "DIALOG_CANCEL",
        FrameEvent::DialogAccept           => "DIALOG_ACCEPT",
        FrameEvent::EditBoxEnter           => "EDITBOX_ENTER",
        FrameEvent::ListBoxItemSelect      => "LISTBOX_ITEM_SELECT",
        FrameEvent::ListBoxItemDoubleClick => "LISTBOX_ITEM_DOUBLE_CLICK",
        FrameEvent::ListBoxItemChanged     => "LISTBOX_ITEM_CHANGED",
        FrameEvent::SimpleFrameClick       => "SIMPLEFRAME_CLICK",
    }
}

/// Reverse of `frame_event_wire_name` for the receive path.
fn frame_event_from_wire(name: &str) -> Option<FrameEvent> {
    Some(match name {
        "CONTROL_CLICK"             => FrameEvent::ControlClick,
        "MOUSE_ENTER"               => FrameEvent::MouseEnter,
        "MOUSE_LEAVE"               => FrameEvent::MouseLeave,
        "MOUSE_UP"                  => FrameEvent::MouseUp,
        "MOUSE_DOWN"                => FrameEvent::MouseDown,
        "MOUSE_WHEEL"               => FrameEvent::MouseWheel,
        "CHECKBOX_CHECKED"          => FrameEvent::CheckboxChecked,
        "CHECKBOX_UNCHECKED"        => FrameEvent::CheckboxUnchecked,
        "EDITBOX_TEXT_CHANGED"      => FrameEvent::EditBoxTextChanged,
        "POPUPMENU_ITEM_CHANGED"    => FrameEvent::PopupMenuItemChanged,
        "MOUSE_DOUBLECLICK"         => FrameEvent::MouseDoubleClick,
        "SPRITE_ANIM_UPDATE"        => FrameEvent::SpriteAnimUpdate,
        "SLIDER_VALUE_CHANGED"      => FrameEvent::SliderValueChanged,
        "DIALOG_CANCEL"             => FrameEvent::DialogCancel,
        "DIALOG_ACCEPT"             => FrameEvent::DialogAccept,
        "EDITBOX_ENTER"             => FrameEvent::EditBoxEnter,
        "LISTBOX_ITEM_SELECT"       => FrameEvent::ListBoxItemSelect,
        "LISTBOX_ITEM_DOUBLE_CLICK" => FrameEvent::ListBoxItemDoubleClick,
        "LISTBOX_ITEM_CHANGED"      => FrameEvent::ListBoxItemChanged,
        "SIMPLEFRAME_CLICK"         => FrameEvent::SimpleFrameClick,
        _ => return None,
    })
}

/// Broadcast a frame event to every client. The trigger will fire on this
/// client too, from the receive path, not inline — that's what makes it
/// deterministic across the network.
pub fn emit(frame: usize, event: FrameEvent, text: Option<&str>) {
    if frame == 0 {
        return;
    }
    let id = frame_ids::assign_or_get(frame);
    let name = frame_event_wire_name(event);
    let payload = text.unwrap_or("");
    let _ok = sync::send(NAMESPACE_FRAME, name, payload, id);
    crate::log_frame_events!(
        "[frames/sync] emit ns={NAMESPACE_FRAME} event={name} frame_id={id} data_len={} ok={_ok}",
        payload.len(),
    );
}

fn on_packet(packet: &SyncPacketReceived) {
    if packet.namespace != NAMESPACE_FRAME {
        return;
    }

    let Some(event) = frame_event_from_wire(&packet.prefix) else {
        logging::warn(&format!(
            "[frames/sync] recv unknown event name: {:?}",
            packet.prefix
        ));
        return;
    };

    let frame_ptr = frame_ids::lookup_ptr(packet.value);
    if frame_ptr == 0 {
        // ID not seen on this client. Common cause: the sender registered
        // a trigger before the receiver did, so id-alignment hasn't caught
        // up yet. Also happens when clients diverged in trigger-registration
        // order (a map design problem, not a runtime bug).
        crate::log_frame_events!(
            "[frames/sync] recv unknown frame_id={} event={:?}",
            packet.value,
            event
        );
        return;
    }

    // Reconstruct the exact trigger payload shape shared with immediate
    // local scripts. Numeric wire payloads parse as values; all others remain
    // text (including the empty string used by payloadless events).
    let parsed_value = packet.data.parse::<f32>().ok();
    let (value, text) =
        event.trigger_payload(parsed_value, Some(packet.data.clone()));

    trigger_events::fire_frame_event(
        frame_ptr,
        event,
        value,
        text,
        packet.sender,
    );
}

pub fn init() {
    lifecycle::on::<SyncPacketReceived, _>(on_packet);
}

/// Called on map reload — clear the id table so counters restart aligned.
#[allow(dead_code)]
pub fn on_config_started() {
    frame_ids::clear();
}
