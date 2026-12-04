use egui::Ui;

use crate::models::Board;
use super::widgets::add_item_row;

pub fn show(ui: &mut Ui, boards: &mut Vec<Board>) -> (Option<usize>, bool) {
    let mut open: Option<usize> = None;
    let mut changed = false;

    ui.heading("Boards");
    ui.separator();
    if let Some(title) = add_item_row(ui, "New board name", "new_board") {
        boards.push(Board::new(title));
        changed = true;
    }

    ui.separator();

    let mut to_remove: Option<usize> = None;
    egui::ScrollArea::vertical().show(ui, |ui| {
        for (i, board) in boards.iter().enumerate() {
            ui.horizontal(|ui| {
                if ui
                    .add(egui::Button::new(
                        egui::RichText::new(&board.title).size(16.0),
                    ))
                    .clicked()
                {
                    open = Some(i);
                }
                
                if ui.small_button("Delete").clicked() {
                    to_remove = Some(i);
                }
            });
            ui.separator();
        }
    });

    if let Some(i) = to_remove {
        boards.remove(i);
        changed = true;
    }

    (open, changed)
}
