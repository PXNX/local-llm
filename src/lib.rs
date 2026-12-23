//! The local-llm desktop app: pages, flows, models, servers and the video editor.
//!
//! `main.rs` only opens the window; everything else lives here so integration tests can drive
//! the same code the product runs.

pub mod anim;
pub mod app;
pub mod coding;
pub mod config;
pub mod console;
pub mod docs;
pub mod envfile;
pub mod flows;
pub mod fonts;
pub mod health;
pub mod highlight;
pub mod icons;
pub mod jobs;
pub mod llamacpp;
pub mod markdown;
pub mod mermaid;
pub mod models;
pub mod paths;
pub mod servers;
pub mod sys;
pub mod taskbar;
pub mod theme;
pub mod tools_embed;
pub mod tray;
pub mod ui;

use eframe::egui;

/// Opens the app window and runs until it is closed.
pub fn run() -> eframe::Result {
    sys::lower_own_priority();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("local-llm")
            .with_inner_size([1200.0, 800.0])
            .with_min_inner_size([860.0, 540.0])
            .with_drag_and_drop(true)
            .with_icon(eframe::icon_data::from_png_bytes(include_bytes!("assets/icon.png")).expect("valid icon png")),
        // no MSAA/depth/stencil buffers: the GUI keeps its GPU footprint minimal for ComfyUI/Ollama
        multisampling: 0,
        depth_buffer: 0,
        stencil_buffer: 0,
        ..Default::default()
    };
    eframe::run_native("local-llm", options, Box::new(|cc| Ok(Box::new(app::App::new(cc)))))
}
