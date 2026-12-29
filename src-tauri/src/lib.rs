use std::{fs, process::exit, thread};

use anyhow::Result;
use avalonix_api::{disk::disk_paths::write_to_error_file, events::Event, logger::debug};
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, TrayIconBuilder, TrayIconEvent},
    App, Emitter, Manager, Window, WindowEvent,
};
use tauri_plugin_prevent_default::Error;

use crate::api::init_api;

pub mod api;
pub mod commands;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub async fn run() -> Result<()> {
    let api = match init_api().await {
        Ok(api) => api,
        Err(err) => {
            write_to_error_file(err.to_string());
            exit(1);
        }
    };
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_prevent_default::init())
        .setup(|app| {
            let app_handle = app.app_handle().clone();

            init_tray(app)?;

            thread::spawn(move || loop {
                match api.events_reciver.recv().unwrap() {
                    Event::UpdateQueue => {
                        _ = app_handle.emit("queue-updated", ());
                    }
                    Event::UpdateLibrary => {
                        _ = app_handle.emit("library-updated", ());
                    }
                    Event::CurTrackChanged => {
                        _ = app_handle.emit("cur-track-changed", ());
                    }
                    Event::VolumeChanged => {
                        _ = app_handle.emit("volume-changed", ());
                    }
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_playables_ids,
            commands::get_album_performer_name_by_id,
            commands::get_playable_by_id,
            commands::update_library,
            commands::clear_queue,
            commands::add_media_to_queue,
            commands::get_queue_tracks_ids,
            commands::next_track,
            commands::previous_track,
            commands::switch_media_player_state,
            commands::get_media_player_state,
            commands::get_media_player_end_pos,
            commands::get_current_media_player_pos,
            commands::try_seek,
            commands::get_current_track_uuid,
            commands::get_track_cover,
            commands::get_library_paths,
            commands::remove_path_from_lib,
            commands::add_path_to_lib,
            commands::get_theme,
            commands::save_settings,
            commands::set_theme,
            commands::start_track_in_queue_by_id,
            commands::remove_track_from_queue_by_id,
            commands::create_playlist,
            commands::remove_playlist,
            commands::add_media_to_playlist,
            commands::get_playables_ids_by_part_of_name,
            commands::edit_track,
            commands::edit_album,
            commands::edit_performer,
            commands::switch_shuffle,
            commands::get_shuffle_state,
            commands::swap_tracks,
            commands::convert_cover,
            commands::remove_track_from_playlist,
            commands::set_volume,
            commands::get_volume,
            commands::update_equalizer,
            commands::get_equalizer,
            commands::get_track_banner
        ])
        .manage(api.db)
        .manage(api.media_player)
        .manage(api.queue)
        .manage(api.settings)
        .on_window_event(|window, event| init_window_event(window, event))
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
    Ok(())
}

fn init_window_event(window: &Window, event: &WindowEvent) {
    if let WindowEvent::CloseRequested { api, .. } = event {
        api.prevent_close();
        window.hide().unwrap();
    }
}

fn init_tray(app: &mut App) -> Result<(), Error> {
    let show_i = MenuItem::with_id(app, "show", "Show", true, None::<&str>)?;
    let quit_i = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;

    let menu = Menu::with_items(app, &[&show_i, &quit_i])?;

    TrayIconBuilder::new()
        .icon(app.default_window_icon().unwrap().clone())
        .show_menu_on_left_click(false)
        .menu(&menu)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "show" => {
                let every_windows = app.webview_windows();
                if let Some(window) = every_windows.get("main") {
                    let _ = window.unminimize();
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            }
            "quit" => {
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| match event {
            TrayIconEvent::DoubleClick {
                button: MouseButton::Left,
                ..
            } => {
                let app = tray.app_handle();
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.unminimize();
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            }
            _ => {}
        })
        .build(app)?;

    Ok(())
}
