use crate::models::Board;
use crate::storage::BoardStorage;
use crate::ui;
use std::time::{Duration, Instant};

const SAVE_DEBOUNCE: Duration = Duration::from_millis(1_500);
const REPAINT_INTERVAL: Duration = Duration::from_millis(100);

#[derive(Clone, Copy)]
enum Screen {
    BoardList,
    BoardDetail(uuid::Uuid),
}

pub struct NoBookApp {
    boards: Vec<Board>,
    storage: BoardStorage,
    screen: Screen,
    has_unsaved_changes: bool,
    last_mutation_at: Instant,
}

impl NoBookApp {
    pub fn new(creation_context: &eframe::CreationContext<'_>) -> Self {
        let mut style = (*creation_context.egui_ctx.style()).clone();

        style.visuals = egui::Visuals::dark();
        style.visuals.panel_fill = egui::Color32::from_rgb(24, 26, 31);
        style.visuals.window_fill = egui::Color32::from_rgb(32, 34, 40);
        style.visuals.extreme_bg_color = egui::Color32::from_rgb(18, 20, 24);
        style.visuals.faint_bg_color = egui::Color32::from_rgb(38, 41, 48);

        style.visuals.widgets.noninteractive.rounding = egui::Rounding::same(6.0);
        style.visuals.widgets.inactive.rounding = egui::Rounding::same(6.0);
        style.visuals.widgets.hovered.rounding = egui::Rounding::same(6.0);
        style.visuals.widgets.active.rounding = egui::Rounding::same(6.0);

        style.visuals.window_shadow = egui::epaint::Shadow {
            offset: egui::vec2(0.0, 4.0),
            blur: 12.0,
            spread: 0.0,
            color: egui::Color32::from_black_alpha(60),
        };

        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(10.0, 4.0);

        creation_context.egui_ctx.set_style(style);

        let storage = BoardStorage::new();
        let boards = storage.load();

        Self {
            boards,
            storage,
            screen: Screen::BoardList,
            has_unsaved_changes: false,
            last_mutation_at: Instant::now(),
        }
    }

    fn mark_dirty(&mut self) {
        self.has_unsaved_changes = true;
        self.last_mutation_at = Instant::now();
    }
}

impl eframe::App for NoBookApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("top")
            .frame(
                egui::Frame::default()
                    .inner_margin(12.0)
                    .fill(egui::Color32::from_rgb(20, 22, 26)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.heading(egui::RichText::new("NoBook").size(24.0).strong());
                    ui.separator();
                    match self.screen {
                        Screen::BoardList => {
                            ui.label(egui::RichText::new("All Boards").color(egui::Color32::GRAY));
                        }
                        Screen::BoardDetail(_) => {
                            ui.label(egui::RichText::new("Board View").color(egui::Color32::GRAY));
                        }
                    }
                });
            });

        egui::CentralPanel::default()
            .frame(egui::Frame::default().inner_margin(16.0))
            .show(ctx, |ui| match self.screen {
                Screen::BoardList => {
                    let action = ui::render_board_list(ui, &mut self.boards);
                    if action.has_changes {
                        self.mark_dirty();
                    }
                    if let Some(board_index) = action.selected_board_index {
                        if let Some(board) = self.boards.get(board_index) {
                            self.screen = Screen::BoardDetail(board.id);
                        }
                    }
                }
                Screen::BoardDetail(board_id) => {
                    let Some(board_index) =
                        self.boards.iter().position(|board| board.id == board_id)
                    else {
                        self.screen = Screen::BoardList;
                        return;
                    };
                    let action = ui::render_board_detail(ui, &mut self.boards[board_index]);
                    if action.has_changes {
                        self.mark_dirty();
                    }
                    if action.close_requested {
                        self.screen = Screen::BoardList;
                    }
                }
            });

        if self.has_unsaved_changes && self.last_mutation_at.elapsed() > SAVE_DEBOUNCE {
            self.storage.save(&self.boards);
            self.has_unsaved_changes = false;
        }

        if self.has_unsaved_changes {
            ctx.request_repaint_after(REPAINT_INTERVAL);
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if self.has_unsaved_changes {
            self.storage.save(&self.boards);
        }
    }
}
