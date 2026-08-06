//! Bidirectional frame-id ↔ pointer registry.
//!
//! Frames need stable, cross-client identifiers to survive a network sync
//! round-trip: pointers differ per client, so we broadcast an integer id
//! and each client resolves it back to its own local pointer.
//!
//! IDs are assigned by a client-local monotonic counter. This works because
//! map scripts are deterministic: every client registers the same triggers
//! for the same frames in the same order, so the counter aligns naturally.
//! The one hard constraint is that frame-event registrations must happen in
//! the same order on every client — a map that conditionally registers
//! events per player would desync IDs and needs a different strategy.
//!
//! IDs are assigned lazily via `assign_or_get`. Callers on both the send
//! and receive paths call this with a pointer to obtain the id; the send
//! path also gets an id-for-broadcast, and the receive path uses
//! `lookup_ptr` to resolve an incoming id back to a local pointer.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

#[derive(Default)]
struct Table {
    next_id: i32,
    by_ptr: HashMap<usize, i32>,
    by_id: HashMap<i32, usize>,
}

fn table() -> &'static Mutex<Table> {
    static TABLE: OnceLock<Mutex<Table>> = OnceLock::new();
    TABLE.get_or_init(|| {
        Mutex::new(Table {
            next_id: 1, // reserve 0 for "unset"
            ..Default::default()
        })
    })
}

/// Returns the id for `frame`, assigning a fresh one if this pointer hasn't
/// been seen yet. Never returns 0.
pub fn assign_or_get(frame: usize) -> i32 {
    if frame == 0 {
        return 0;
    }
    let mut t = table().lock().unwrap();
    if let Some(&id) = t.by_ptr.get(&frame) {
        return id;
    }
    let id = t.next_id;
    t.next_id += 1;
    t.by_ptr.insert(frame, id);
    t.by_id.insert(id, frame);
    id
}

/// Look up the local frame pointer for a given id, or 0 if unknown.
pub fn lookup_ptr(id: i32) -> usize {
    if id == 0 {
        return 0;
    }
    table().lock().unwrap().by_id.get(&id).copied().unwrap_or(0)
}

#[allow(dead_code)]
pub fn lookup_id(frame: usize) -> i32 {
    if frame == 0 {
        return 0;
    }
    table().lock().unwrap().by_ptr.get(&frame).copied().unwrap_or(0)
}

/// Reset the table. Called on map reload so IDs restart from 1 on both
/// clients simultaneously.
pub fn clear() {
    let mut t = table().lock().unwrap();
    t.next_id = 1;
    t.by_ptr.clear();
    t.by_id.clear();
}
