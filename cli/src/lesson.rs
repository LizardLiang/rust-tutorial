use serde::Deserialize;
use std::path::Path;

#[derive(Deserialize)]
pub struct LessonManifest {
    pub lesson: LessonConfig,
}

#[derive(Deserialize)]
pub struct LessonConfig {
    pub name: String,
    pub difficulty: String,
    #[serde(default)]
    pub topics: Vec<String>,
    #[serde(default)]
    pub prerequisites: Vec<String>,
    #[serde(default)]
    pub hints: Vec<String>,
}

impl LessonManifest {
    pub fn load(path: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let content = std::fs::read_to_string(path)?;
        let manifest: LessonManifest = toml::from_str(&content)?;
        Ok(manifest)
    }
}
