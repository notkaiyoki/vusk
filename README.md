# vusk

An **early-stage, unfinished code editor written in Rust**, built with [`egui`](https://github.com/emilk/egui) / [`eframe`](https://github.com/emilk/egui/tree/master/crates/eframe).

> **Status: work in progress.** This is a hobby project and is **not** a complete editor, **not** a port of VS Code, and **not** affiliated with Microsoft or Visual Studio Code. It is a from-scratch Rust editor that borrows some UI ideas (file explorer, tabs, status bar) from VS Code.

---

## What works so far

- **Native Rust GUI** — immediate-mode UI via `egui`/`eframe`, no Electron, no Node.js.
- **Syntax highlighting** — powered by [`syntect`](https://github.com/trishume/syntect) (Sublime Text grammars), dark theme.
- **File explorer** — a directory tree with folders-first sorting.
- **Tabbed editing** — open multiple files, switch tabs, dirty-state markers (`*`).
- **In-document search** — find matches and step through them.
- **Plugin system (experimental)** — dynamically loads shared libraries (`.dll` / `.so` / `.dylib`) that export a small C ABI.
- **Custom icon** — embedded into the Windows executable via `build.rs`.

## What's missing / unfinished

- No undo/redo, no multi-cursor, no find-and-replace.
- No language server / IntelliSense / debugging.
- No settings, themes UI, or keybinding customization.
- The plugin system is minimal (a single `emit` callback) and not stable.
- No tests, no CI, no packaging/installer.

---

## Building

### Prerequisites

- [Rust](https://rustup.rs/) (stable, edition 2021)
- On Windows, the MSVC toolchain (for `winres` icon embedding)

### Build

```bash
cargo build --release
```

The binary is produced at `target/release/vusk` (or `vusk.exe` on Windows).

### Run

```bash
cargo run --release
```

---

## Plugin system (experimental)

Plugins are shared libraries placed in a `plugins/` directory next to the executable (or in the current working directory's `plugins/` folder). At startup, the editor scans that directory and loads every library that exports the expected C ABI.

A plugin must export two symbols:

```c
const char *plugin_name(void);      // NUL-terminated display name
void plugin_run(PluginCtx *ctx);    // called when the user invokes the plugin
```

`PluginCtx` is a `#[repr(C)]` struct:

```rust
#[repr(C)]
pub struct PluginCtx {
    pub emit: Option<unsafe extern "C" fn(*const c_char)>,
}
```

See [`plugins/hello_plugin`](plugins/hello_plugin) for a buildable example:

```bash
cd plugins/hello_plugin
cargo build --release
# copy target/release/hello_plugin.dll (or .so/.dylib) into the editor's plugins/ dir
```

---

## Project structure

```
vusk/
├── Cargo.toml            # manifest + release optimizations
├── build.rs              # embeds the Windows icon
├── assets/
│   └── vscode.ico        # application icon
├── src/
│   ├── main.rs           # entry point, window setup
│   ├── app.rs            # UI layout, menu, panels, status bar
│   ├── editor.rs         # document model, tabs, cursor/editing
│   ├── filetree.rs       # directory tree
│   ├── highlight.rs      # syntect syntax highlighting
│   ├── plugin.rs         # dynamic plugin loading (libloading)
│   └── search.rs         # in-document search
└── plugins/
    └── hello_plugin/     # sample plugin crate
```

---

## License

MIT.
