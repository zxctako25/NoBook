use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

use crate::models::Board;

#[derive(Serialize, Deserialize)]
struct DataFile {
    version: u32,
    boards: Vec<Board>,
}

pub struct BoardStorage {
    path: PathBuf,
}

impl BoardStorage {
    pub fn new() -> Self {
        let dirs =
            ProjectDirs::from("com", "example", "nobook").expect("Failed to get data directory");
        let dir = dirs.data_dir().to_path_buf();
        if !dir.exists() {
            let _ = fs::create_dir_all(&dir);
        }
        Self {
            path: dir.join("boards.json"),
        }
    }

    pub fn load(&self) -> Vec<Board> {
        if !self.path.exists() {
            return Vec::new();
        }

        let content = match fs::read_to_string(&self.path) {
            Ok(c) => c,
            Err(_) => return Vec::new(),
        };

        match serde_json::from_str::<DataFile>(&content) {
            Ok(data) => data.boards,
            Err(e) => {
                eprintln!("JSON read error: {}. File is corrupted.", e);
                let bak_path = self.path.with_extension("json.bak");
                let _ = fs::rename(&self.path, &bak_path);
                Vec::new()
            }
        }
    }

    pub fn save(&self, boards: &[Board]) {
        let data = DataFile {
            version: 1,
            boards: boards.to_vec(),
        };

        let json = match serde_json::to_string_pretty(&data) {
            Ok(j) => j,
            Err(_) => return,
        };

        let tmp_path = self.path.with_extension("json.tmp");
        if fs::write(&tmp_path, &json).is_err() {
            return;
        }

        if self.path.exists() {
            let bak_path = self.path.with_extension("json.bak");
            let _ = fs::copy(&self.path, &bak_path);
        }

        let _ = fs::rename(&tmp_path, &self.path);
    }
}
