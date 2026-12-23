use std::fs;

use anyhow::Result;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{
    audio::equalizer::EqualizerSettings,
    disk::{disk_paths::settings_path, user::theme::Theme},
};

#[derive(Deserialize, Serialize, TS, Debug)]
#[ts(export)]
pub struct UserSettings {
    pub library_paths: Vec<String>,
    pub active_theme: Theme,
    pub equalizer: EqualizerSettings,
    pub path_removed: bool,
}

impl UserSettings {
    pub fn open() -> Result<Self> {
        if let Ok(result) = Self::try_read_from_save() {
            return Ok(result);
        }
        let theme = Theme::new();
        let eq = EqualizerSettings::new();

        let settings = Self {
            library_paths: vec![],
            active_theme: theme,
            equalizer: eq,
            path_removed: false,
        };
        Ok(settings)
    }

    pub fn save(&self) -> Result<()> {
        fs::write(&settings_path()?, serde_json::to_string(&self)?)?;
        Ok(())
    }

    fn try_read_from_save() -> Result<Self> {
        Ok(serde_json::from_str(
            &fs::read_to_string(settings_path()?)?,
        )?)
    }
}
