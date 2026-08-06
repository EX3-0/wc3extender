use core::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::sync::{Mutex, OnceLock};

use crate::paths;

static LOG_FILE: OnceLock<Mutex<File>> = OnceLock::new();

#[macro_export]
macro_rules! log_frame_events {
    ($($arg:tt)*) => {{
        #[cfg(feature = "log-frame-events")]
        {
            $crate::logging::info(&format!($($arg)*));
        }
    }};
}

#[macro_export]
macro_rules! log_native_registration {
    ($($arg:tt)*) => {{
        #[cfg(feature = "log-native-registration")]
        {
            $crate::logging::info(&format!($($arg)*));
        }
    }};
}

#[macro_export]
macro_rules! log_mpq_mounting {
    ($($arg:tt)*) => {{
        #[cfg(feature = "log-mpq-mounting")]
        {
            $crate::logging::info(&format!($($arg)*));
        }
    }};
}

#[macro_export]
macro_rules! log_invoke_code {
    ($($arg:tt)*) => {{
        #[cfg(feature = "log-invoke-code")]
        {
            $crate::logging::info(&format!($($arg)*));
        }
    }};
}

pub fn init() -> Result<(), String> {
    let dir = paths::logs_dir().ok_or_else(|| "could not determine logs dir".to_string())?;

    fs::create_dir_all(&dir).map_err(|e| format!("create_dir_all: {e}"))?;

    let path = dir.join("wc3sys.log");

    let file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .map_err(|e| format!("open {path:?}: {e}"))?;

    LOG_FILE
        .set(Mutex::new(file))
        .map_err(|_| "log already initialized".to_string())?;

    Ok(())
}

fn write_line(level: &str, msg: &str) {
    let Some(lock) = LOG_FILE.get() else { return };
    let Ok(mut file) = lock.lock() else { return };
    let _ = writeln!(file, "[{level}] {msg}");
    let _ = file.flush();
}

unsafe extern "system" {
    fn GetModuleHandleA(name: *const i8) -> usize;
}

/// Log this DLL's runtime load base so crash-dump addresses can be resolved.
///
/// A dump address maps to a file/line with:
///   RVA = crash_addr - base
///   addr2line -e wc3sys.dll -f -C -i <ImageBase + RVA>
pub fn log_module_base() {
    let base = unsafe { GetModuleHandleA(b"wc3sys.dll\0".as_ptr() as *const i8) };
    if base == 0 {
        warn("[base] GetModuleHandleA(\"wc3sys.dll\") returned 0");
        return;
    }
    info(&format!(
        "[base] wc3sys.dll load base=0x{base:08x} (RVA = crash_addr - base; ImageBase=0x10000000)"
    ));
}

pub fn error(msg: &str) { write_line("ERROR", msg); }
pub fn warn(msg: &str)  { write_line("WARN",  msg); }
pub fn info(msg: &str)  { write_line("INFO",  msg); }

pub fn error_value(context: &str, err: &impl fmt::Display) {
    error(&format!("{context}: {err}"));
}

#[allow(dead_code)]
pub fn warn_value(context: &str, err: &impl fmt::Display) {
    warn(&format!("{context}: {err}"));
}
