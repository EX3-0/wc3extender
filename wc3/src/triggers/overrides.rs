//! The engine-side override trait.
//!
//! One method per JASS getter native we support overriding. All methods
//! default to `None`; trigger types impl only the getters they populate.
//!
//! # Custom Getters
//!
//! Custom (non-Blizzard) getters use `get_custom` which matches the native name
//! string at compile time and returns a raw `*const c_void` pointer to the field.

use core::ffi::c_void;

pub trait EngineOverride: Send + Sync {
    // ------------------------------------------------------------------
    // base trigger context
    // ------------------------------------------------------------------

    /// Overrides `GetTriggeringTrigger`.
    fn triggering_trigger(&self) -> Option<u32> {
        None
    }

    /// Overrides `GetTriggerPlayer`.
    fn triggering_player(&self) -> Option<u32> {
        None
    }

    /// Overrides `GetTriggerEventId`.
    fn trigger_event_id(&self) -> Option<i32> {
        None
    }

    // ------------------------------------------------------------------
    // frame events
    // ------------------------------------------------------------------

    /// Overrides `BlzGetTriggerFrame`.
    fn trigger_frame(&self) -> Option<usize> {
        None
    }

    /// Overrides `BlzGetTriggerFrameEvent`.
    fn trigger_frame_event(&self) -> Option<i32> {
        None
    }

    /// Overrides `BlzGetTriggerFrameValue`.
    fn trigger_frame_value(&self) -> Option<f32> {
        None
    }

    /// Overrides `BlzGetTriggerFrameText`.
    fn trigger_frame_text(&self) -> Option<String> {
        None
    }

    // ------------------------------------------------------------------
    // sync events
    // ------------------------------------------------------------------

    /// Overrides `BlzGetTriggerSyncPrefix` (aliased as `CeGetTriggerSyncPrefix`).
    fn trigger_sync_prefix(&self) -> Option<String> {
        None
    }

    /// Overrides `BlzGetTriggerSyncData` (aliased as `CeGetTriggerSyncData`).
    fn trigger_sync_data(&self) -> Option<String> {
        None
    }

    // ------------------------------------------------------------------
    // custom getter lookup
    // ------------------------------------------------------------------

    /// Custom getter lookup via compile-time string match.
    /// Returns a raw pointer to the field's memory as `*const c_void`.
    fn get_custom(&self, _name: &'static str) -> Option<*const c_void> {
        None
    }
}
