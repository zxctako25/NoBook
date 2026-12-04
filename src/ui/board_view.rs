use egui::Ui;

use crate::models::Board;
use super::widgets::add_item_row;

pub fn show(ui: &mut Ui, board: &mut Board) -> (bool, bool) {
    let mut changed = false;
    let mut close = false;

    ui.horizontal(|ui| {
        if ui.button("<- Back").clicked() {
            close = true;
        }
        ui.heading(&board.title);
    });
    ui.separator();

    egui::ScrollArea::horizontal()
        .id_salt("board_columns_scroll")
        .show(ui, |ui| {
            ui.horizontal_top(|ui| {
                let mut col_to_remove: Option<usize> = None;

                for (col_idx, column) in board.columns.iter_mut().enumerate() {
                    ui.allocate_ui_with_layout(
                        egui::vec2(260.0, ui.available_height() - 10.0),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            egui::Frame::group(ui.style()).show(ui, |ui| {
                                ui.set_width(240.0);

                                ui.horizontal(|ui| {
                                    ui.strong(&column.title);
                                    if ui.small_button("X").clicked() {
                                        col_to_remove = Some(col_idx);
                                    }
                                });
                                ui.separator();

                                let mut task_to_remove: Option<uuid::Uuid> = None;

                                egui::ScrollArea::vertical()
                                    .id_salt(("tasks", column.id))
                                    .max_height(ui.available_height() - 90.0)
                                    .show(ui, |ui| {
                                        for task in column.tasks.iter_mut() {
                                            egui::Frame::none()
                                                .fill(ui.visuals().faint_bg_color)
                                                .inner_margin(6.0)
                                                .rounding(4.0)
                                                .show(ui, |ui| {
                                                    ui.horizontal(|ui| {
                                                        if ui
                                                            .checkbox(&mut task.done, "")
                                                            .changed()
                                                        {
                                                            changed = true;
                                                        }
                                                        
                                                        if ui.add(
                                                            egui::TextEdit::singleline(&mut task.title)
                                                                .desired_width(160.0)
                                                        ).changed() {
                                                            changed = true;
                                                        }
                                                        
                                                        if ui.small_button("Del").clicked() {
                                                            task_to_remove = Some(task.id);
                                                        }
                                                    });

                                                    let desc_resp = ui.add(
                                                        egui::TextEdit::multiline(&mut task.description)
                                                            .hint_text("Description...")
                                                            .desired_rows(1)
                                                            .desired_width(220.0),
                                                    );
                                                    
                                                    if desc_resp.changed() {
                                                        changed = true;
                                                    }
                                                });
                                            ui.add_space(4.0);
                                        }
                                    });

                                if let Some(id) = task_to_remove {
                                    column.remove_task(id);
                                    changed = true;
                                }

                                if let Some(t) =
                                    add_item_row(ui, "New task", &format!("new_task_{}", column.id))
                                {
                                    column.add_task(t);
                                    changed = true;
                                }
                            });
                        },
                    );
                }

                ui.allocate_ui_with_layout(
                    egui::vec2(200.0, 100.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        if let Some(t) = add_item_row(ui, "New column", "new_column") {
                            board.add_column(t);
                            changed = true;
                        }
                    },
                );

                if let Some(i) = col_to_remove {
                    board.columns.remove(i);
                    changed = true;
                }
            });
        });

    (changed, close)
}
