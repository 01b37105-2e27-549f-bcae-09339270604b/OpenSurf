mod app;
mod io;
mod processing;
mod project;
mod render;
mod ui;
mod utils;

use app::OpenSurf;
use eframe::{NativeOptions, Result, run_native};
use egui::{IconData, ViewportBuilder, vec2};
use std::sync::Arc;

fn load_icon() -> Arc<IconData> {
    let icon = image::load_from_memory(include_bytes!("../assets/logo.png"))
        .expect("Failed to load icon")
        .into_rgba8();
    let (width, height) = icon.dimensions();
    Arc::new(IconData {
        rgba: icon.into_raw(),
        width,
        height,
    })
}

fn main() -> Result {
    let options = NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size(vec2(800.0, 600.0))
            .with_icon(load_icon()),
        ..Default::default()
    };
    run_native(
        "OpenSurf",
        options,
        Box::new(|_cc| Ok(Box::new(OpenSurf::default()))),
    )
}
