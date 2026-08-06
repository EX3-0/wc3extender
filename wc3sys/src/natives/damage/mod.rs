use std::cell::RefCell;

use wc3::game::damage::DamageData;

pub mod handlers;
pub mod hooks;
pub mod natives;
pub mod trigger_events;

#[derive(Debug, Clone, Copy)]
pub struct DamageEventData {
    pub target: usize,
    pub data: *mut DamageData,
}

thread_local! {
    static STACK: RefCell<Vec<DamageEventData>> = const { RefCell::new(Vec::new()) };
}

pub(crate) struct DamageEventGuard;

impl DamageEventGuard {
    pub(crate) fn push(event: DamageEventData) -> Self {
        STACK.with(|stack| stack.borrow_mut().push(event));
        Self
    }
}

impl Drop for DamageEventGuard {
    fn drop(&mut self) {
        STACK.with(|stack| {
            stack.borrow_mut().pop();
        });
    }
}

pub(crate) fn current_event() -> Option<DamageEventData> {
    STACK.with(|stack| stack.borrow().last().copied())
}

pub fn init() -> crate::error::Result<()> {
    natives::register_natives();
    handlers::install()
}
