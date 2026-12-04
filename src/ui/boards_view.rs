use super::widgets::add_text_input_row;
use crate::models::Board;
use egui::Ui;

pub struct BoardListAction {
    pub selected_board_index: Option<usize>,
    pub has_changes: bool,
}

pub fn render(ui: &mut Ui, boards: &mut Vec<Board>) -> BoardListAction {
    let mut selected_board_index = None;
    let mut has_changes = false;

    ui.heading(egui::RichText::new("Your Boards").size(20.0));
    ui.add_space(8.0);

    if let Some(title) = add_text_input_row(ui, "Create new board...", "new_board") {
        boards.push(Board::new(title));
        has_changes = true;
    }

    ui.add_space(12.0);

    let mut to_remove: Option<usize> = None;
    egui::ScrollArea::vertical().show(ui, |ui| {
        for (board_index, board) in boards.iter().enumerate() {
            let card_bg = egui::Color32::from_rgb(32, 34, 40);

            let resp = egui::Frame::default()
                .fill(card_bg)
                .rounding(egui::Rounding::same(8.0))
                .inner_margin(16.0)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.set_width(ui.available_width());

                        let title_resp = ui.add(
                            egui::Button::new(egui::RichText::new(&board.title).size(18.0))
                                .frame(false),
                        );

                        if title_resp.clicked() {
                            selected_board_index = Some(board_index);
                        }

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("Delete").clicked() {
                                to_remove = Some(board_index);
                            }
                        });
                    });
                });

            if resp.response.hovered() {
                ui.painter().rect_stroke(
                    resp.response.rect,
                    egui::Rounding::same(8.0),
                    egui::Stroke::new(2.0, egui::Color32::from_rgb(60, 65, 75)),
                );
            }

            ui.add_space(8.0);
        }
    });

    if let Some(board_index) = to_remove {
        boards.remove(board_index);
        has_changes = true;
    }

    BoardListAction {
        selected_board_index,
        has_changes,
    }
}
