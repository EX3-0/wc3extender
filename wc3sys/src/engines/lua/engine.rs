use core::ffi::c_void;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use mlua::Function;

use crate::engines::{CallbackContext, Engine, EngineContext};
use crate::logging;

use super::compat_scripts;
use super::native_bindings;
use super::runtime::LuaRuntime;

#[derive(Clone)]
struct PluginFunction {
    name: String,
    signature: String,
    function: usize,
}

pub struct LuaEngine {
    runtime: Arc<LuaRuntime>,
    plugin_functions: Mutex<HashMap<String, PluginFunction>>,
}

impl LuaEngine {
    pub fn new() -> Self {
        Self {
            runtime: LuaRuntime::new_shared(),
            plugin_functions: Mutex::new(HashMap::new()),
        }
    }

    pub fn state_ptr(&self) -> *mut c_void {
        self.runtime.state_ptr()
    }

    pub fn generation(&self) -> u32 {
        self.runtime.generation()
    }

    pub fn register_function(
        &self,
        name: &str,
        signature: &str,
        function: *const c_void,
    ) -> Result<(), String> {
        if function.is_null() {
            return Err("null function".to_string());
        }

        super::sig::parse_signature(signature)?;

        let record = PluginFunction {
            name: name.to_owned(),
            signature: signature.to_owned(),
            function: function as usize,
        };

        if self.runtime.lua().is_some() {
            native_bindings::register_native(
                self.runtime.clone(),
                &record.name,
                &record.signature,
                record.function as *const c_void,
            )?;
        }

        self.plugin_functions
            .lock()
            .unwrap()
            .insert(record.name.clone(), record);

        Ok(())
    }

    fn restore_plugin_functions(&self) {
        let functions: Vec<PluginFunction> = self
            .plugin_functions
            .lock()
            .unwrap()
            .values()
            .cloned()
            .collect();

        for function in functions {
            if let Err(error) = native_bindings::register_native(
                self.runtime.clone(),
                &function.name,
                &function.signature,
                function.function as *const c_void,
            ) {
                logging::warn(&format!(
                    "[lua] restore plugin function {}: {error}",
                    function.name
                ));
            }
        }
    }
}

impl Engine for LuaEngine {
    fn name(&self) -> &'static str {
        "lua"
    }

    fn install(&self, context: EngineContext) -> crate::error::Result<()> {
        self.runtime.install(context)?;
        Ok(())
    }

    fn map_entrypoint(&self) -> Option<&'static str> {
        Some("war3map.lua")
    }

    fn set_map_payload(&self, payload: Option<Vec<u8>>) {
        let source = payload.and_then(|bytes| match String::from_utf8(bytes) {
            Ok(source) => Some(source),
            Err(e) => {
                logging::warn(&format!("[lua] map payload is not utf-8: {e}"));
                None
            }
        });
        self.runtime.set_map_script(source);
    }

    fn rebuild(&self) {
        if let Err(e) = self.runtime.rebuild() {
            logging::error(&format!("LuaEngine rebuild: {e}"));
            return;
        }

        self.restore_plugin_functions();
    }

    fn configure(&self) {
        let Some(lua) = self.runtime.lua() else {
            return;
        };
        compat_scripts::load_all(&lua);
    }

    fn execute_map_entrypoint(&self) {
        if let Err(e) = self.runtime.execute_map_script() {
            logging::error(&format!("LuaEngine map entrypoint: {e}"));
        }
    }

    fn function_called(&self, name: &str) {
        let Some(lua) = self.runtime.lua() else {
            return;
        };

        let func: mlua::Result<Function> = lua.globals().get(name);
        let Ok(func) = func else {
            return;
        };

        if let Err(e) = func.call::<()>(()) {
            logging::warn(&format!("[lua] {name}: {e}"));
        }
    }

    fn register_native(&self, name: &str, signature: &str, func: *const c_void) {
        if let Err(e) = native_bindings::register_native(self.runtime.clone(), name, signature, func)
        {
            logging::warn(&format!("[lua] register_native {name}: {e}"));
        }
    }

    fn dispatch_callback(&self, opaque: u64, context: CallbackContext) {
        let _instance_guard = match context {
            CallbackContext::InvokeCodeById {
                jass_instance_index,
            } => Some(crate::engines::handlers::enter_jass_instance_index(
                jass_instance_index,
            )),
        };

        if let Err(e) = self.runtime.dispatch_callback(opaque) {
            logging::warn(&format!("[lua] dispatch_callback: {e}"));
        }
    }
}
