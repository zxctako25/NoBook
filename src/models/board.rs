use serde::{
    Deserialize, 
    Serialize
};
use uuid::Uuid;

use super::column::Column;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Board {
    pub id: Uuid,
    pub title: String,
    #[serde(default)]
    pub columns: Vec<Column>,
}

impl Board {
    pub fn new(title: impl Into<String>) -> Self {
        let mut board = Self {
            id: Uuid::new_v4(),
            title: title.into(),
            columns: Vec::new(),
        };
        board.columns.push(Column::new("To Do"));
        board.columns.push(Column::new("In Progress"));
        board.columns.push(Column::new("Done"));
        board
    }

    pub fn add_column(&mut self, title: impl Into<String>) {
        self.columns.push(Column::new(title));
    }
}
