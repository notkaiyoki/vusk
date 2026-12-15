//! A sample plugin for vusk.
//!
//! Exports the C ABI expected by the host:
//!   - `plugin_name() -> *const c_char`
//!   - `plugin_run(ctx: *mut PluginCtx)`

use std::ffi::{c_char, CStr, CString};

/// The context passed by the host. Must match the host's layout.
#[repr(C)]
pub struct PluginCtx {
    pub emit: Option<unsafe extern "C" fn(*const c_char)>,
}

/// Return the plugin's display name.
#[no_mangle]
pub extern "C" fn plugin_name() -> *const c_char {
    static NAME: &[u8] = b"Hello Plugin\0";
    NAME.as_ptr() as *const c_char
}

/// Run the plugin: emit a greeting message back to the host.
#[no_mangle]
pub unsafe extern "C" fn plugin_run(ctx: *mut PluginCtx) {
    if ctx.is_null() {
        return;
    }
    let ctx = &mut *ctx;
    if let Some(emit) = ctx.emit {
        let msg = CString::new("Hello from the Rust plugin!").unwrap();
        emit(msg.as_ptr());
    }
}

// Silence unused import warnings.
#[allow(unused)]
fn _unused(_c: &CStr) {}
