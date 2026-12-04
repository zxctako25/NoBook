use std::time::{Duration, Instant};
use crate::models::Board;
use crate::storage::JsonStorage;
use crate::ui;

enum Screen {
    Boards,
    Board(usize),
}

pub struct KanbanApp {
    boards: Vec<Board>,
    storage: JsonStorage,
    screen: Screen,
    dirty: bool,
    last_change: Instant,
}

impl KanbanApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut style = (*cc.egui_ctx.style()).clone();
        style.spacing.item_spacing = egui::vec2(8.0, 6.0);
        cc.egui_ctx.set_style(style);

        let storage = JsonStorage::new();
        let boards = storage.load();

        Self {
            boards,
            storage,
            screen: Screen::Boards,
            dirty: false,
            last_change: Instant::now(),
        }
    }

    fn mark_dirty(&mut self) {
        self.dirty = true;
        self.last_change = Instant::now();
    }
}

impl eframe::App for KanbanApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("top").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("NoBook");
                ui.separator();
                match self.screen {
                    Screen::Boards => { 
                        ui.label("All Boards");
                    }
                    Screen::Board(_) => { 
                        ui.label("Board View"); 
                    }
                }
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| match self.screen {
            Screen::Boards => {
                let (open, changed) = ui::show_boards(ui, &mut self.boards);
                if changed { 
                    self.mark_dirty(); 
                }
                
                if let Some(idx) = open {
                    if idx < self.boards.len() {
                        self.screen = Screen::Board(idx);
                    }
                }
            }
            Screen::Board(idx) => {
                if idx >= self.boards.len() {
                    self.screen = Screen::Boards;
                    return;
                }
                
                let (changed, close) = ui::show_board(ui, &mut self.boards[idx]);
                if changed {
                    self.mark_dirty(); 
                }
                
                if close {
                    self.screen = Screen::Boards;
                }
            }
        });

        if self.dirty && self.last_change.elapsed() > Duration::from_millis(1500) {
            self.storage.save(&self.boards);
            self.dirty = false;
        }

        if self.dirty {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if self.dirty {
            self.storage.save(&self.boards);
        }
    }
}
