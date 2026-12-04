#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod models;
mod storage;
mod ui;

use app::KanbanApp;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 750.0])
            .with_min_inner_size([800.0, 500.0])
            .with_title("NoBook"),
        ..Default::default()
    };

    eframe::run_native(
        "NoBook",
        options,
        Box::new(|cc| Ok(Box::new(KanbanApp::new(cc)))),
    )
}
