//! JASS sync-trigger registry + subscriber.
//!
//! Owns the state behind `BlzTriggerRegisterPlayerSyncEvent`. On init, we
//! subscribe to `SyncPacketReceived` on the lifecycle bus, filter to our
//! wire namespace (`NAMESPACE_JASS_SYNC` = `"w3ce::Sync"`), and fire any
//! matching JASS triggers with the payload attached via a
//! `SyncPacketTrigger` override that the getter hooks read.
//!
//! Matching semantics: prefix equality. The `prefix_only` flag from JASS is
//! stored for API parity but does not currently gate matching — WC3 sync
//! trigger matching has always effectively been prefix-scoped, and `data`
//! is delivered through the trigger override regardless.

use std::sync::{Mutex, OnceLock};

use crate::lifecycle::{self, events::SyncPacketReceived};

use super::NAMESPACE_JASS_SYNC;

wc3::custom_trigger! {
    /// Override bag active while a `BlzTriggerRegisterPlayerSyncEvent`
    /// trigger is firing. Populates the standard triggering-trigger and
    /// triggering-player getters plus the two sync-payload getters
    /// (`BlzGetTriggerSyncPrefix`, `BlzGetTriggerSyncData`).
    SyncPacketTrigger {
        trigger: u32 => triggering_trigger,
        player: u32 => triggering_player,
        prefix: String => trigger_sync_prefix,
        data: String => trigger_sync_data,
    }
}

#[derive(Debug, Clone)]
struct RegisteredSyncTrigger {
    trigger: u32,
    /// Registering player. Preserved for future filtering (e.g. only fire
    /// on packets whose sender matches). Not read today; every registration
    /// with a matching prefix is fired.
    #[allow(dead_code)]
    player: u32,
    prefix: String,
    #[allow(dead_code)]
    prefix_only: bool,
}

static REGISTRY: OnceLock<Mutex<Vec<RegisteredSyncTrigger>>> = OnceLock::new();

fn registry() -> &'static Mutex<Vec<RegisteredSyncTrigger>> {
    REGISTRY.get_or_init(|| Mutex::new(Vec::new()))
}

pub fn init() {
    lifecycle::on::<SyncPacketReceived, _>(|event| {
        if event.namespace != NAMESPACE_JASS_SYNC {
            return;
        }
        fire(event.sender, &event.prefix, &event.data);
    });
}

#[allow(dead_code)]
pub fn clear() {
    registry().lock().unwrap().clear();
}

pub fn register(trigger: u32, player: u32, prefix: String, prefix_only: bool) -> bool {
    if trigger == 0 || prefix.is_empty() {
        return false;
    }

    registry().lock().unwrap().push(RegisteredSyncTrigger {
        trigger,
        player,
        prefix: prefix.clone(),
        prefix_only,
    });

    crate::log_native_registration!(
        "[sync] registered trigger=0x{trigger:x} player=0x{player:x} prefix={:?} prefix_only={}",
        prefix,
        prefix_only,
    );

    true
}

/// Fires all triggers whose registered prefix matches `prefix`. Returns the
/// number fired. Called from the lifecycle subscriber installed by `init`.
fn fire(sender_player: u32, prefix: &str, data: &str) -> usize {
    let entries: Vec<RegisteredSyncTrigger> = registry().lock().unwrap().clone();

    let mut fired = 0usize;
    for entry in entries {
        if entry.prefix != prefix {
            continue;
        }

        let ctx = SyncPacketTrigger {
            trigger: entry.trigger,
            player: sender_player,
            prefix: prefix.to_string(),
            data: data.to_string(),
        };

        crate::triggers::emit(entry.trigger, ctx);
        fired += 1;
    }
    fired
}
