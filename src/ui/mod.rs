pub mod board_view;
pub mod boards_view;
pub mod widgets;

pub use board_view::{render as render_board_detail, BoardDetailAction};
pub use boards_view::{render as render_board_list, BoardListAction};
