use std::{fs, path::PathBuf};

use crate::{error::AppError, state::request::Collection};

pub struct Persister {
    path: PathBuf,
}

impl Persister {
    pub fn new() -> Result<Self, AppError> {
        let dir = dirs::home_dir()
            .ok_or_else(|| AppError::Load("cannot determine home directory".into()))?
            .join(".http-tui");

        fs::create_dir_all(&dir)
            .map_err(|e| AppError::Load(format!("cannot create ~/.http-tui: {e}")))?;

        Ok(Self {
            path: dir.join("collections.json"),
        })
    }

    pub fn load(&self) -> Result<Vec<Collection>, AppError> {
        if !self.path.exists() {
            return Ok(Vec::new());
        }
        let content =
            fs::read_to_string(&self.path).map_err(|e| AppError::Load(e.to_string()))?;
        serde_json::from_str(&content).map_err(|e| AppError::Load(e.to_string()))
    }

    pub fn save(&self, collections: &[Collection]) -> Result<(), AppError> {
        let content =
            serde_json::to_string_pretty(collections).map_err(|e| AppError::Save(e.to_string()))?;
        fs::write(&self.path, content).map_err(|e| AppError::Save(e.to_string()))
    }
}
