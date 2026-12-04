use serde::{
    Deserialize, 
    Serialize
};
use uuid::Uuid;

use super::task::Task;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Column {
    pub id: Uuid,
    pub title: String,
    #[serde(default)]
    pub tasks: Vec<Task>,
}

impl Column {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4(),
            title: title.into(),
            tasks: Vec::new(),
        }
    }

    pub fn add_task(&mut self, title: impl Into<String>) {
        self.tasks.push(Task::new(title));
    }

    pub fn remove_task(&mut self, id: Uuid) {
        self.tasks.retain(|t| t.id != id);
    }
}
