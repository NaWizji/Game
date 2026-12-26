use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Serialize, Deserialize, Default, Clone)]
pub struct SaveData {
    pub high_score: i32,
    pub language: String,
}

pub fn save_path() -> std::path::PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.to_path_buf()))
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_default())
        .join("save.json")
}

pub fn load_save() -> Result<SaveData, Box<dyn std::error::Error>> {
    let path = save_path();
    if !path.exists() {
        return Ok(SaveData::default());
    }
    let content = fs::read_to_string(&path)?;
    let data: SaveData = serde_json::from_str(&content)?;
    Ok(data)
}

pub fn save_save(data: &SaveData) -> Result<(), Box<dyn std::error::Error>> {
    let path = save_path();
    let content = serde_json::to_string_pretty(data)?;
    fs::write(&path, content)?;
    Ok(())
}

pub fn lang_from_string(s: &str) -> crate::i18n::Lang {
    match s {
        "pl" => crate::i18n::Lang::Pl,
        "ru" => crate::i18n::Lang::Ru,
        "es" => crate::i18n::Lang::Es,
        _ => crate::i18n::Lang::En,
    }
}
