#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use codetools::ui::CodeToolsApp;
use egui::{IconData, ViewportBuilder};
use std::sync::Arc;

fn load_window_icon() -> Option<Arc<IconData>> {
    let png_bytes = include_bytes!("../assets/appicon.png");
    let img = image::load_from_memory(png_bytes).ok()?.to_rgba8();
    let (width, height) = img.dimensions();
    Some(Arc::new(IconData {
        rgba: img.into_raw(),
        width,
        height,
    }))
}

fn main() -> eframe::Result<()> {
    let mut viewport = ViewportBuilder::default()
        .with_title("CodeTools")
        .with_inner_size([1160.0, 780.0])
        .with_min_inner_size([920.0, 620.0]);

    if let Some(icon) = load_window_icon() {
        viewport = viewport.with_icon(icon);
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "CodeTools",
        options,
        Box::new(|cc| Ok(Box::new(CodeToolsApp::new(cc)))),
    )
}
