mod callbacks;
mod compat_scripts;
mod dev_script;
mod engine;
mod exports;
mod invoke;
mod marshal;
mod native_bindings;
mod runtime;
mod sig;

use std::sync::{Arc, OnceLock};

pub use engine::LuaEngine;

static ENGINE: OnceLock<Arc<LuaEngine>> = OnceLock::new();

pub fn install() -> crate::error::Result<()> {
    let engine = Arc::new(LuaEngine::new());

    ENGINE
        .set(engine.clone())
        .map_err(|_| crate::error::Error::Static("Lua engine already installed"))?;

    super::install(engine)
}

pub fn engine() -> Option<&'static Arc<LuaEngine>> {
    ENGINE.get()
}
