use super::widgets::add_text_input_row;
use crate::models::Board;
use egui::Ui;

pub struct BoardDetailAction {
    pub has_changes: bool,
    pub close_requested: bool,
}

pub fn render(ui: &mut Ui, board: &mut Board) -> BoardDetailAction {
    let mut has_changes = false;
    let mut close_requested = false;

    ui.horizontal(|ui| {
        if ui.button("<- Back").clicked() {
            close_requested = true;
        }
        ui.heading(&board.title);
    });
    ui.add_space(10.0);

    egui::ScrollArea::horizontal()
        .id_salt("board_columns_scroll")
        .show(ui, |ui| {
            ui.horizontal_top(|ui| {
                let mut col_to_remove: Option<usize> = None;

                for (column_index, column) in board.columns.iter_mut().enumerate() {
                    ui.allocate_ui_with_layout(
                        egui::vec2(280.0, ui.available_height()),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            let bg_color = egui::Color32::from_rgb(30, 32, 38);

                            egui::Frame::default()
                                .fill(bg_color)
                                .rounding(egui::Rounding::same(10.0))
                                .inner_margin(12.0)
                                .show(ui, |ui| {
                                    ui.set_width(256.0);

                                    ui.horizontal(|ui| {
                                        ui.strong(egui::RichText::new(&column.title).size(16.0));
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                if ui.small_button("X").clicked() {
                                                    col_to_remove = Some(column_index);
                                                }
                                            },
                                        );
                                    });
                                    ui.add_space(4.0);

                                    let mut task_to_remove: Option<uuid::Uuid> = None;

                                    egui::ScrollArea::vertical()
                                        .id_salt(("tasks", column.id))
                                        .max_height(ui.available_height() - 80.0)
                                        .show(ui, |ui| {
                                            for task in column.tasks.iter_mut() {
                                                let card_bg = if task.done {
                                                    egui::Color32::from_rgb(25, 27, 32)
                                                } else {
                                                    egui::Color32::from_rgb(42, 45, 52)
                                                };

                                                egui::Frame::default()
                                                    .fill(card_bg)
                                                    .rounding(egui::Rounding::same(6.0))
                                                    .inner_margin(8.0)
                                                    .show(ui, |ui| {
                                                        ui.horizontal(|ui| {
                                                            if ui
                                                                .checkbox(&mut task.done, "")
                                                                .changed()
                                                            {
                                                                has_changes = true;
                                                            }

                                                            if ui
                                                                .add(
                                                                    egui::TextEdit::singleline(
                                                                        &mut task.title,
                                                                    )
                                                                    .desired_width(160.0)
                                                                    .frame(false)
                                                                    .font(egui::TextStyle::Body),
                                                                )
                                                                .changed()
                                                            {
                                                                has_changes = true;
                                                            }

                                                            ui.with_layout(
                                                                egui::Layout::right_to_left(
                                                                    egui::Align::Center,
                                                                ),
                                                                |ui| {
                                                                    if ui
                                                                        .small_button("Del")
                                                                        .clicked()
                                                                    {
                                                                        task_to_remove =
                                                                            Some(task.id);
                                                                    }
                                                                },
                                                            );
                                                        });

                                                        ui.add_space(2.0);

                                                        if ui
                                                            .add(
                                                                egui::TextEdit::multiline(
                                                                    &mut task.description,
                                                                )
                                                                .hint_text("Description...")
                                                                .desired_rows(1)
                                                                .desired_width(f32::INFINITY)
                                                                .frame(false)
                                                                .font(egui::TextStyle::Small),
                                                            )
                                                            .changed()
                                                        {
                                                            has_changes = true;
                                                        }
                                                    });
                                                ui.add_space(6.0);
                                            }
                                        });

                                    if let Some(id) = task_to_remove {
                                        column.remove_task(id);
                                        has_changes = true;
                                    }

                                    if let Some(title) = add_text_input_row(
                                        ui,
                                        "New task",
                                        &format!("new_task_{}", column.id),
                                    ) {
                                        column.add_task(title);
                                        has_changes = true;
                                    }
                                });
                        },
                    );
                    ui.add_space(8.0);
                }

                ui.allocate_ui_with_layout(
                    egui::vec2(200.0, 100.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        if let Some(title) = add_text_input_row(ui, "New column", "new_column") {
                            board.add_column(title);
                            has_changes = true;
                        }
                    },
                );

                if let Some(column_index) = col_to_remove {
                    board.columns.remove(column_index);
                    has_changes = true;
                }
            });
        });

    BoardDetailAction {
        has_changes,
        close_requested,
    }
}
