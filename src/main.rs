#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod models;
mod storage;
mod ui;

use app::NoBookApp;
use eframe::egui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 750.0])
            .with_min_inner_size([800.0, 500.0])
            .with_title("NoBook")
            .with_icon(load_app_icon()),
        ..Default::default()
    };

    eframe::run_native(
        "NoBook",
        options,
        Box::new(|creation_context| Ok(Box::new(NoBookApp::new(creation_context)))),
    )
}

fn load_app_icon() -> egui::IconData {
    let image = image::load_from_memory(include_bytes!("../icon.png"))
        .expect("The embedded NoBook application icon must be a valid image")
        .to_rgba8();
    let (width, height) = image.dimensions();

    egui::IconData {
        rgba: image.into_raw(),
        width,
        height,
    }
}
