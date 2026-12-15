//! Dynamic plugin system.
//!
//! Plugins are shared libraries (`.dll` on Windows, `.so` on Linux,
//! `.dylib` on macOS) that export a small C ABI. They are loaded from the
//! `plugins/` directory next to the executable at startup.
//!
//! A plugin exports two functions:
//!   - `plugin_name() -> *const c_char`  (NUL-terminated name)
//!   - `plugin_run(ctx: *mut PluginCtx)` (called on demand)
//!
//! `PluginCtx` carries a function pointer the plugin can use to send a
//! message back to the host (e.g. to insert text into the active document).

use std::ffi::{c_char, CStr, CString};
use std::path::PathBuf;
use std::sync::Arc;

/// Context passed to a plugin's `run` function.
#[repr(C)]
pub struct PluginCtx {
    /// Function pointer: `fn(message: *const c_char)`.
    pub emit: Option<unsafe extern "C" fn(*const c_char)>,
}

/// A loaded plugin.
pub struct Plugin {
    pub name: String,
    pub path: PathBuf,
    // Keep the library alive for the lifetime of the plugin.
    _lib: libloading::Library,
    run: unsafe extern "C" fn(*mut PluginCtx),
}

impl Plugin {
    /// Load a plugin from a shared library path.
    pub fn load(path: PathBuf) -> Result<Self, String> {
        unsafe {
            let lib = libloading::Library::new(&path).map_err(|e| e.to_string())?;

            let name_fn: libloading::Symbol<unsafe extern "C" fn() -> *const c_char> =
                lib.get(b"plugin_name\0").map_err(|e| e.to_string())?;
            let name_ptr = name_fn();
            let name = if name_ptr.is_null() {
                "unnamed".to_owned()
            } else {
                CStr::from_ptr(name_ptr).to_string_lossy().to_string()
            };

            let run: libloading::Symbol<unsafe extern "C" fn(*mut PluginCtx)> =
                lib.get(b"plugin_run\0").map_err(|e| e.to_string())?;
            let run_ptr: unsafe extern "C" fn(*mut PluginCtx) = *run;

            Ok(Self {
                name,
                path,
                _lib: lib,
                run: run_ptr,
            })
        }
    }

    /// Invoke the plugin, passing a context that lets it emit a message.
    pub fn run(&self, emit: unsafe extern "C" fn(*const c_char)) {
        let mut ctx = PluginCtx { emit: Some(emit) };
        unsafe {
            (self.run)(&mut ctx);
        }
    }
}

/// The plugin manager: discovers and loads plugins from a directory.
pub struct PluginManager {
    pub plugins: Vec<Plugin>,
}

impl PluginManager {
    pub fn new() -> Self {
        Self {
            plugins: Vec::new(),
        }
    }

    /// Load all plugins from the given directory.
    pub fn load_from_dir(&mut self, dir: &std::path::Path) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let is_lib = path
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| matches!(e, "dll" | "so" | "dylib"))
                .unwrap_or(false);
            if !is_lib {
                continue;
            }
            match Plugin::load(path.clone()) {
                Ok(p) => self.plugins.push(p),
                Err(e) => eprintln!("[plugin] failed to load {}: {e}", path.display()),
            }
        }
    }
}

/// Helper to build a C string from a Rust string.
pub fn to_cstring(s: &str) -> CString {
    CString::new(s).unwrap_or_else(|_| CString::new("").unwrap())
}

/// A shared, thread-safe handle to the plugin manager (unused for now, but
/// kept for future async plugin execution).
pub type SharedPlugins = Arc<std::sync::Mutex<PluginManager>>;
