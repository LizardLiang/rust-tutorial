use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;

#[derive(Serialize, Deserialize, Default)]
pub struct Progress {
    pub completed: HashMap<String, CompletionRecord>,
}

#[derive(Serialize, Deserialize)]
pub struct CompletionRecord {
    pub completed_at: String,
}

impl Progress {
    pub fn load(root: &Path) -> Self {
        let path = root.join(".progress.json");
        match std::fs::read_to_string(&path) {
            Ok(content) => serde_json::from_str(&content).unwrap_or_default(),
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self, root: &Path) {
        let path = root.join(".progress.json");
        let content = serde_json::to_string_pretty(self).expect("Failed to serialize progress");
        std::fs::write(&path, content).expect("Failed to save progress");
    }

    pub fn is_completed(&self, lesson: &str) -> bool {
        self.completed.contains_key(lesson)
    }

    pub fn mark_completed(&mut self, lesson: &str) {
        self.completed.insert(
            lesson.to_string(),
            CompletionRecord {
                completed_at: chrono_now(),
            },
        );
    }
}

fn chrono_now() -> String {
    // Simple timestamp without pulling in chrono crate
    let output = std::process::Command::new("date")
        .arg("--iso-8601=seconds")
        .output();
    match output {
        Ok(o) => String::from_utf8_lossy(&o.stdout).trim().to_string(),
        Err(_) => "unknown".to_string(),
    }
}
