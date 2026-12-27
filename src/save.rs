use bevy::prelude::Resource;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SaveError {
    #[error("could not determine a cross-platform save directory")]
    NoSaveDir,
    #[error("save with id '{0}' was not found")]
    NotFound(String),
    #[error("i/o error: {0}")]
    Io(#[from] std::io::Error),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Clone, Resource, Serialize, Deserialize)]
pub struct Save {
    pub file_name: String,
    pub chosen_id: String,
}

impl Save {
    pub fn load_id(id: &str) -> Result<Self, SaveError> {
        let path = locate(id)?.ok_or_else(|| SaveError::NotFound(id.to_string()))?;
        Self::load_path(path)
    }

    pub fn load_path(path: impl AsRef<Path>) -> Result<Self, SaveError> {
        let path = path.as_ref();
        let resolved = if path.is_absolute() {
            path.to_path_buf()
        } else {
            save_dir()?.join(path)
        };

        let content = fs::read_to_string(resolved)?;
        let save = serde_json::from_str::<Self>(&content)?;
        Ok(save)
    }

    pub fn save(self) -> Result<PathBuf, SaveError> {
        let dir = save_dir()?;
        let target = dir.join(&self.file_name);
        let tmp = dir.join(format!(".{}.tmp", self.file_name));

        let json = serde_json::to_string_pretty(&self)?;
        fs::write(&tmp, json)?;
        fs::rename(&tmp, &target)?;

        Ok(target)
    }
}

pub fn save_dir() -> Result<PathBuf, SaveError> {
    let proj_dirs =
        ProjectDirs::from("com", "KieloLaaksosta", "RatasInit").ok_or(SaveError::NoSaveDir)?;
    let dir = proj_dirs.data_dir().join("saves");
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

pub fn locate(id: &str) -> Result<Option<PathBuf>, SaveError> {
    let dir = save_dir()?;
    if !dir.exists() {
        return Ok(None);
    }

    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("json") {
            continue;
        }

        if let Ok(content) = fs::read_to_string(&path) {
            if let Ok(save) = serde_json::from_str::<Save>(&content) {
                if save.chosen_id == id {
                    return Ok(Some(path));
                }
            }
        }
    }

    Ok(None)
}

pub fn unique_file_name(id: &str) -> Result<String, SaveError> {
    let dir = save_dir()?;
    let base = sanitize_file_stem(id);

    let candidate = format!("{base}.json");
    if !name_conflicts(&dir, &candidate) {
        return Ok(candidate);
    }

    for n in 1..=10_000 {
        let candidate = format!("{base}-{n}.json");
        if !name_conflicts(&dir, &candidate) {
            return Ok(candidate);
        }
    }

    // There is something seriously wrong if this ever runs

    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    Ok(format!("{base}-{nanos}.json"))
}

fn name_conflicts(dir: &Path, file_name: &str) -> bool {
    dir.join(file_name).exists()
}

fn sanitize_file_stem(id: &str) -> String {
    let stem: String = id
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric() || *ch == '-' || *ch == '_')
        .take(64)
        .collect();
    if stem.is_empty() {
        "save".to_string()
    } else {
        stem
    }
}
