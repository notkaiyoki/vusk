//! vusk — an early-stage code editor written in Rust.
//!
//! This is a native editor built with `egui`/`eframe`, featuring syntax
//! highlighting (via `syntect`), a file explorer, tabbed editing, search,
//! and an experimental plugin system.

mod app;
mod editor;
mod filetree;
mod highlight;
mod plugin;
mod search;

use eframe::egui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([640.0, 400.0])
            .with_title("vusk"),
        ..Default::default()
    };

    eframe::run_native(
        "vusk",
        options,
        Box::new(|cc| Box::new(app::App::new(cc))),
    )
}
