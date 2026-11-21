use std::sync::{Arc, Mutex, RwLock};

use avalonix_api::{
    disk::db::DB,
    media::{media_trait::Media, play_queue::PlayQueue, playable_type::MediaType},
};
use better_sms::mutex::{MutexGuardWork, MutexWork};

#[tauri::command]
pub async fn clear_queue(
    play_queue: tauri::State<'_, Arc<Mutex<PlayQueue>>>,
) -> Result<(), String> {
    play_queue.lock_unw().use_guard(|guard| guard.clear());
    Ok(())
}

#[tauri::command]
pub async fn add_media_to_queue(
    db: tauri::State<'_, Arc<RwLock<DB>>>,
    play_queue: tauri::State<'_, Arc<Mutex<PlayQueue>>>,
    media_type: MediaType,
    id: String,
) -> Result<(), String> {
    let uuids = match media_type {
        MediaType::Track => vec![id],
        MediaType::Album => {
            let albums = db
                .read()
                .unwrap()
                .get_every_album()
                .map_err(|_| "Error while getting albums from db".to_string())?;

            let album = albums
                .iter()
                .find(|album| album.uuid == id)
                .ok_or_else(|| "Album not found".to_string())?;

            album.get_tracks_uuids().clone()
        }
        MediaType::Performer => {
            let performers = db
                .read()
                .unwrap()
                .get_every_performer()
                .map_err(|_| "Error while getting performers from db".to_string())?;

            let performer = performers
                .iter()
                .find(|performer| performer.uuid == id)
                .ok_or_else(|| "Performer not found".to_string())?;

            performer.get_tracks_uuids().clone()
        }

        MediaType::Playlist => {
            let playlists = db
                .read()
                .unwrap()
                .get_every_playlist()
                .map_err(|_| "Error while getting playlists from db".to_string())?;

            let playlists = playlists
                .iter()
                .find(|playlist| playlist.uuid == id)
                .ok_or_else(|| "Playlist not found".to_string())?;

            playlists.get_tracks_uuids().clone()
        }
    };
    play_queue
        .lock_unw()
        .add_tracks(uuids)
        .map_err(|err| err.to_string())?;
    Ok(())
}

#[tauri::command]
pub async fn get_queue_tracks_ids(
    play_queue: tauri::State<'_, Arc<Mutex<PlayQueue>>>,
    shuffle: bool,
) -> Result<Vec<String>, String> {
    match shuffle {
        true => Ok(play_queue.lock_unw().tracks_uuids_in_queue_shuffled.clone()),
        false => Ok(play_queue.lock_unw().tracks_uuids_in_queue_real.clone()),
    }
}

#[tauri::command]
pub async fn next_track(play_queue: tauri::State<'_, Arc<Mutex<PlayQueue>>>) -> Result<(), String> {
    play_queue
        .lock_unw()
        .use_guard(|guard| guard.next())
        .map_err(|err| err.to_string())
}

#[tauri::command]
pub async fn previous_track(
    play_queue: tauri::State<'_, Arc<Mutex<PlayQueue>>>,
) -> Result<(), String> {
    play_queue
        .lock_unw()
        .use_guard(|guard| guard.back())
        .map_err(|err| err.to_string())
}

#[tauri::command]
pub async fn get_current_track_uuid(
    play_queue: tauri::State<'_, Arc<Mutex<PlayQueue>>>,
) -> Result<String, String> {
    if let Some(uuid) = play_queue
        .lock_unw()
        .use_guard(|guard| guard.get_current_uuid())
    {
        Ok(uuid)
    } else {
        Err("No track".to_string())
    }
}

#[tauri::command]
pub async fn start_track_in_queue_by_id(
    play_queue: tauri::State<'_, Arc<Mutex<PlayQueue>>>,
    id: String,
) -> Result<(), String> {
    play_queue
        .lock_unw()
        .start_by_uuid(id)
        .map_err(|err| err.to_string())?;
    Ok(())
}

#[tauri::command]
pub async fn remove_track_from_queue_by_id(
    play_queue: tauri::State<'_, Arc<Mutex<PlayQueue>>>,
    id: String,
) -> Result<(), String> {
    play_queue
        .lock_unw()
        .remove_track(id)
        .map_err(|err| err.to_string())?;
    Ok(())
}

#[tauri::command]
pub async fn switch_shuffle(
    play_queue: tauri::State<'_, Arc<Mutex<PlayQueue>>>,
) -> Result<bool, String> {
    play_queue
        .lock_unw()
        .use_guard(|guard| guard.switch_shuffle())
        .map_err(|err| err.to_string())
}

#[tauri::command]
pub async fn get_shuffle_state(
    play_queue: tauri::State<'_, Arc<Mutex<PlayQueue>>>,
) -> Result<bool, String> {
    play_queue.lock_unw().use_guard(|guard| Ok(guard.shuffle))
}

#[tauri::command]
pub async fn swap_tracks(
    play_queue: tauri::State<'_, Arc<Mutex<PlayQueue>>>,
    selected_track_index: usize,
    swap_track_index: usize,
) -> Result<(), String> {
    play_queue.lock_unw().use_guard(|guard| {
        guard
            .swap_tracks(selected_track_index, swap_track_index)
            .map_err(|err| err.to_string())
    })
}
