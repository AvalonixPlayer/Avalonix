use std::{
    fs,
    sync::{Arc, Mutex},
};

use avalonix_api::{
    audio::{
        equalizer::{self, EqualizerSettings},
        media_player::MediaPlayer,
    },
    disk::user::{settings::UserSettings, theme::Theme},
};
use base64::{engine::general_purpose, Engine};
use better_sms::mutex::MutexWork;
use tauri::{AppHandle, Emitter};

#[tauri::command]
pub async fn get_library_paths(
    settings: tauri::State<'_, Arc<Mutex<UserSettings>>>,
) -> Result<Vec<String>, String> {
    Ok(settings.lock().unwrap().library_paths.clone())
}

#[tauri::command]
pub async fn remove_path_from_lib(
    settings: tauri::State<'_, Arc<Mutex<UserSettings>>>,
    path: String,
) -> Result<(), String> {
    let mut guard = settings.lock().unwrap();
    if let Some(pos) = guard.library_paths.iter().position(|p| *p == path) {
        guard.library_paths.remove(pos);
        guard.save().map_err(|err| err.to_string())?;
        guard.path_removed = true;
    } else {
        return Err("Path don`t in lib".to_string());
    }

    Ok(())
}

#[tauri::command]
pub async fn add_path_to_lib(
    settings: tauri::State<'_, Arc<Mutex<UserSettings>>>,
    path: String,
) -> Result<(), String> {
    let mut guard = settings.lock().unwrap();
    if let Some(_) = guard.library_paths.iter().find(|p| **p == path) {
        return Err("Path already in lib".to_string());
    } else {
        guard.library_paths.push(path);
        guard.save().map_err(|err| err.to_string())?;
    }

    Ok(())
}

#[tauri::command]
pub async fn get_theme(
    settings: tauri::State<'_, Arc<Mutex<UserSettings>>>,
) -> Result<Theme, String> {
    let theme = settings.lock().unwrap().active_theme.clone();
    Ok(theme)
}

#[tauri::command]
pub async fn save_settings(
    settings: tauri::State<'_, Arc<Mutex<UserSettings>>>,
) -> Result<(), String> {
    settings
        .lock()
        .unwrap()
        .save()
        .map_err(|err| err.to_string())?;
    Ok(())
}

#[tauri::command]
pub async fn set_theme(
    app: AppHandle,
    theme: Theme,
    settings: tauri::State<'_, Arc<Mutex<UserSettings>>>,
) -> Result<(), String> {
    app.emit("theme-updated", {}).unwrap();
    settings.lock().unwrap().active_theme = theme;
    settings.lock_unw().save().map_err(|err| err.to_string())?;
    Ok(())
}

#[tauri::command]
pub async fn get_equalizer(
    settings: tauri::State<'_, Arc<Mutex<UserSettings>>>,
) -> Result<EqualizerSettings, String> {
    let equalizer = settings.lock().unwrap().equalizer.clone();
    Ok(equalizer)
}

#[tauri::command]
pub async fn update_equalizer(
    settings: tauri::State<'_, Arc<Mutex<UserSettings>>>,
    player: tauri::State<'_, Arc<Mutex<MediaPlayer>>>,
    equalizer: EqualizerSettings,
) -> Result<(), String> {
    let mut settings = settings.lock_unw();
    settings.equalizer = equalizer.clone();
    let mut player = player.lock_unw();
    player
        .update_equalizer(equalizer)
        .map_err(|err| err.to_string())?;

    settings.save().map_err(|err| err.to_string())?;
    Ok(())
}
