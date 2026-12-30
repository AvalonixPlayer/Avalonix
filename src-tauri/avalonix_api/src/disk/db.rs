use std::{
    collections::BTreeMap,
    format, fs,
    sync::{Arc, Mutex, mpsc::Sender},
    vec,
};

use anyhow::{Result, anyhow};
use better_sms::mutex::MutexWork;
use glob::glob;
use rayon::iter::{IntoParallelRefIterator, ParallelIterator};
use rkyv::rancor::Error;

use crate::{
    disk::{
        disk_paths::avalonix_db,
        sort_by::{SortBy, SortTracks},
        user::settings::UserSettings,
    },
    events::Event,
    logger::{debug, error},
    media::{
        album::Album,
        media_array::{MediaArray, MediaArrayType},
        media_trait::Media,
        performer::Performer,
        playable_type::{MediaType, PlayableResult},
        playlist::Playlist,
        track::Track,
    },
};

/// Media database
pub struct DB {
    events_sender: Arc<Mutex<Sender<Event>>>,
    tracks_tree: sled::Tree,
    albums_tree: sled::Tree,
    performers_tree: sled::Tree,
    playlists_tree: sled::Tree,
}

const EXTS_TO_LIB: [&str; 5] = [".mp3", ".flac", ".wav", ".cue", ".m4a"];

impl DB {
    /// Opens avalonix media database
    pub fn open(event_sender: &Arc<Mutex<Sender<Event>>>) -> Result<Self> {
        let db = sled::open(avalonix_db()?)?;
        let tracks_tree = db.open_tree("tracks")?;
        let albums_tree = db.open_tree("albums")?;
        let performers_tree = db.open_tree("performers")?;
        let playlists_tree = db.open_tree("playlists")?;

        let result = Self {
            events_sender: event_sender.clone(),
            tracks_tree,
            albums_tree,
            performers_tree,
            playlists_tree,
        };
        Ok(result)
    }

    /// Adds media to db
    pub fn add_to_db<T>(&self, media: &T) -> Result<()>
    where
        T: Media,
    {
        let (key, value) = media.convert_to_db()?;
        let tree = match media.get_media_type() {
            MediaType::Track => &self.tracks_tree,
            MediaType::Album => &self.albums_tree,
            MediaType::Performer => &self.performers_tree,
            MediaType::Playlist => &self.playlists_tree,
        };
        tree.insert(key, value)?;
        debug("Something added to db");

        Ok(())
    }

    pub fn update_in_db<T>(&self, media: &T) -> Result<()>
    where
        T: Media,
    {
        let (_, value) = media.convert_to_db()?;

        let tree = match media.get_media_type() {
            MediaType::Track => &self.tracks_tree,
            MediaType::Album => &self.albums_tree,
            MediaType::Performer => &self.performers_tree,
            MediaType::Playlist => &self.playlists_tree,
        };
        let uuid = rkyv::to_bytes::<Error>(&media.get_uuid())?.to_vec();
        tree.insert(uuid, value)?;

        Ok(())
    }

    /// Removes media from db
    pub fn remove_from_db<T>(&self, media: &T) -> Result<()>
    where
        T: Media,
    {
        let (key, _) = media.convert_to_db()?;
        let tree = match media.get_media_type() {
            MediaType::Track => &self.tracks_tree,
            MediaType::Album => &self.albums_tree,
            MediaType::Performer => &self.performers_tree,
            MediaType::Playlist => &self.playlists_tree,
        };
        tree.remove(key)?;
        Ok(())
    }

    pub fn add_track_to_media_array<P: AsRef<str>>(
        &self,
        media_array_name: P,
        media_array_type: MediaArrayType,
        track: &Track,
    ) -> Result<()> {
        match media_array_type {
            MediaArrayType::Album => {
                let mut albums = self.get_every_album().unwrap();
                if let Some(album) = albums
                    .iter_mut()
                    .find(|album| album.title == media_array_name.as_ref())
                {
                    album.add_track(self, track.uuid.clone());
                } else {
                    Album::create_new_for_track(self, track);
                }
            }
            MediaArrayType::Performer => {
                let mut performers = self.get_every_performer().unwrap();
                if let Some(performer) = performers
                    .iter_mut()
                    .find(|performer| performer.title == media_array_name.as_ref())
                {
                    performer.add_track(self, track.uuid.clone());
                } else {
                    Performer::create_new_for_track(self, track);
                }
            }
            MediaArrayType::Playlist => {
                let mut playlists = self.get_every_performer().unwrap();
                if let Some(playlist) = playlists
                    .iter_mut()
                    .find(|playlist| playlist.title == media_array_name.as_ref())
                {
                    playlist.add_track(self, track.uuid.clone());
                } else {
                    error("Playlist don`t exists");
                }
            }
        }

        Ok(())
    }

    pub fn remove_track_from_media_array<P: AsRef<str>>(
        &self,
        media_array_name: P,
        media_array_type: MediaArrayType,
        track: &Track,
    ) -> Result<()> {
        match media_array_type {
            MediaArrayType::Album => {
                let mut albums = self.get_every_album().unwrap();
                if let Some(album) = albums
                    .iter_mut()
                    .find(|album| album.title == media_array_name.as_ref())
                {
                    album.remove_track(self, track.uuid.clone());
                } else {
                    Album::create_new_for_track(self, track);
                }
            }
            MediaArrayType::Performer => {
                let mut performers = self.get_every_performer().unwrap();
                if let Some(performer) = performers
                    .iter_mut()
                    .find(|performer| performer.title == media_array_name.as_ref())
                {
                    performer.remove_track(self, track.uuid.clone());
                } else {
                    Performer::create_new_for_track(self, track);
                }
            }
            MediaArrayType::Playlist => {
                let mut playlists = self.get_every_performer().unwrap();
                if let Some(playlist) = playlists
                    .iter_mut()
                    .find(|playlist| playlist.title == media_array_name.as_ref())
                {
                    playlist.add_track(self, track.uuid.clone());
                } else {
                    error("Playlist don`t exists");
                }
            }
        }

        Ok(())
    }

    pub fn get_uuids(
        &self,
        media_type: MediaType,
        sort_by: SortBy,
        name_filter: String,
    ) -> Result<BTreeMap<String, Vec<String>>> {
        let mut result: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();

        let media_tree = match media_type {
            MediaType::Track => &self.tracks_tree,
            MediaType::Album => &self.albums_tree,
            MediaType::Performer => &self.performers_tree,
            MediaType::Playlist => &self.playlists_tree,
        };

        for media in media_tree {
            let (id, val) = media?;
            let id: String = rkyv::from_bytes::<String, Error>(&id)?;

            let mut n = String::new();

            let key = match sort_by {
                SortBy::SortTracks(ref sort) => {
                    let val: Track = rkyv::from_bytes::<Track, Error>(&val)?;
                    if name_filter.len() != 0 {
                        if !val.name_starts_with(&name_filter) {
                            continue;
                        }
                    }
                    match sort {
                        SortTracks::ByName => {
                            n = val.title.clone();
                            val.title.chars().nth(0).unwrap().to_string()
                        }
                        SortTracks::ByPerformer => {
                            n = val.performer.clone();
                            val.performer.chars().nth(0).unwrap().to_string()
                        }
                        SortTracks::ByGenre => {
                            n = val.genre.clone();
                            val.genre.chars().nth(0).unwrap().to_string()
                        }
                    }
                }
                SortBy::SortAlbums(ref sort) => {
                    let val: Album = rkyv::from_bytes::<Album, Error>(&val)?;
                    if name_filter.len() != 0 {
                        if !val.name_starts_with(&name_filter) {
                            continue;
                        }
                    }
                    match sort {
                        super::sort_by::SortAlbums::ByName => {
                            n = val.title.clone();
                            val.title.chars().nth(0).unwrap().to_string()
                        }
                        super::sort_by::SortAlbums::ByPerformer => {
                            n = val.performer.clone();
                            val.performer.to_string()
                        }
                        super::sort_by::SortAlbums::ByLenght => val.tracks_ids.len().to_string(),
                    }
                }
                SortBy::SortPerformers(ref sort) => {
                    let val: Performer = rkyv::from_bytes::<Performer, Error>(&val)?;
                    if name_filter.len() != 0 {
                        if !val.name_starts_with(&name_filter) {
                            continue;
                        }
                    }
                    match sort {
                        super::sort_by::SortPerformers::ByName => {
                            n = val.title.clone();
                            val.title.chars().nth(0).unwrap().to_string()
                        }
                        super::sort_by::SortPerformers::ByLenght => {
                            n = val.tracks_ids.len().to_string();
                            val.tracks_ids.len().to_string()
                        }
                    }
                }
                SortBy::SortPlaylists(ref sort) => {
                    let val: Playlist = rkyv::from_bytes::<Playlist, Error>(&val)?;
                    if name_filter.len() != 0 {
                        if !val.name_starts_with(&name_filter) {
                            continue;
                        }
                    }
                    match sort {
                        super::sort_by::SortPlaylists::ByName => {
                            n = val.title.clone();
                            val.title.chars().nth(0).unwrap().to_string()
                        }
                        super::sort_by::SortPlaylists::ByLenght => {
                            n = val.tracks_ids.len().to_string();
                            val.tracks_ids.len().to_string()
                        }
                    }
                }
            };

            if let Some(set) = result.get_mut(&key) {
                set.push((id, n));
            } else {
                result.insert(key, vec![(id, n)]);
            }
        }

        for set in &mut result {
            set.1.sort_by_key(|x| x.1.clone());
        }

        let mut res = BTreeMap::new();

        for set in result {
            let vec: Vec<String> = set.1.into_iter().map(|(id, _n)| id).collect();
            res.insert(set.0, vec);
        }

        Ok(res)
    }

    pub fn get_media_by_id(&self, id: &String, media_type: MediaType) -> Result<PlayableResult> {
        match media_type {
            MediaType::Track => self
                .get_every_track()?
                .par_iter()
                .find_first(|t| t.uuid == *id)
                .cloned()
                .map(PlayableResult::Track)
                .ok_or_else(|| anyhow!("Track with id {} not found", id)),

            MediaType::Album => self
                .get_every_album()?
                .par_iter()
                .find_first(|a| a.uuid == *id)
                .cloned()
                .map(PlayableResult::Album)
                .ok_or_else(|| anyhow!("Album with id {} not found", id)),

            MediaType::Performer => self
                .get_every_performer()?
                .par_iter()
                .find_first(|p| p.uuid == *id)
                .cloned()
                .map(PlayableResult::Performer)
                .ok_or_else(|| anyhow!("Performer with id {} not found", id)),

            MediaType::Playlist => self
                .get_every_playlist()?
                .par_iter()
                .find_first(|p| p.uuid == *id)
                .cloned()
                .map(PlayableResult::Playlist)
                .ok_or_else(|| anyhow!("Playlist with id {} not found", id)),
        }
    }

    pub fn get_ids_by_part_of_name(
        &self,
        part_of_name: &String,
        media_type: MediaType,
    ) -> Result<Vec<String>> {
        let mut result = vec![];
        match media_type {
            MediaType::Track => {
                for media in &self.tracks_tree {
                    let (id, value) = media?;
                    let item: Track = rkyv::from_bytes::<Track, Error>(&value)?;
                    let id: String = rkyv::from_bytes::<String, Error>(&id)?;
                    if item.name_starts_with(part_of_name) {
                        result.push(id);
                    }
                }
            }
            MediaType::Album => {
                for media in &self.albums_tree {
                    let (id, value) = media?;
                    let item: Album = rkyv::from_bytes::<Album, Error>(&value)?;
                    let id: String = rkyv::from_bytes::<String, Error>(&id)?;
                    if item.name_starts_with(part_of_name) {
                        result.push(id);
                    }
                }
            }
            MediaType::Performer => {
                for media in &self.performers_tree {
                    let (id, value) = media?;
                    let item: Performer = rkyv::from_bytes::<Performer, Error>(&value)?;
                    let id: String = rkyv::from_bytes::<String, Error>(&id)?;
                    if item.name_starts_with(part_of_name) {
                        result.push(id);
                    }
                }
            }
            MediaType::Playlist => {
                for media in &self.playlists_tree {
                    let (id, value) = media?;
                    let item: Playlist = rkyv::from_bytes::<Playlist, Error>(&value)?;
                    let id: String = rkyv::from_bytes::<String, Error>(&id)?;
                    if item.name_starts_with(part_of_name) {
                        result.push(id);
                    }
                }
            }
        }
        Ok(result)
    }

    /// Gets all tracks from the database.
    pub fn get_every_track(&self) -> Result<Vec<Track>> {
        let mut tracks = Vec::new();
        for media in &self.tracks_tree {
            let (_, value) = media?;
            let item: Track = rkyv::from_bytes::<Track, Error>(&value)?;
            tracks.push(item);
        }
        Ok(tracks)
    }

    /// Gets all albums from the database.
    pub fn get_every_album(&self) -> Result<Vec<Album>> {
        let mut albums = Vec::new();
        for media in &self.albums_tree {
            let (_, value) = media?;
            let item: Album = rkyv::from_bytes::<Album, Error>(&value)?;
            albums.push(item);
        }
        Ok(albums)
    }

    /// Gets all performers from the database.
    pub fn get_every_performer(&self) -> Result<Vec<Performer>> {
        let mut performers = Vec::new();
        for media in &self.performers_tree {
            let (_, value) = media?;
            let item: Performer = rkyv::from_bytes::<Performer, Error>(&value)?;
            performers.push(item);
        }
        Ok(performers)
    }

    /// Gets all playlists from the database.
    pub fn get_every_playlist(&self) -> Result<Vec<Playlist>> {
        let mut playlists = Vec::new();
        for media in &self.playlists_tree {
            let (_, value) = media?;
            let item: Playlist = rkyv::from_bytes::<Playlist, Error>(&value)?;
            playlists.push(item);
        }
        Ok(playlists)
    }

    pub fn add_temporary_tracks<P: AsRef<str>>(&self, path: P) -> Result<Vec<String>> {
        let every_tracks = self.get_every_track()?;
        let mut res = vec![];
        let tracks: Vec<_> = every_tracks
            .iter()
            .filter(|track| track.source_path == path.as_ref())
            .collect();
        if !tracks.is_empty() {
            for track in tracks {
                let uuid = track.uuid.clone();
                res.push(uuid);
            }
        } else {
            let tracks: (Vec<_>, Vec<_>, Vec<_>) = Track::get_tracks_by_path(path, &[], true)?;
            for track in tracks.1 {
                let uuid = track.uuid.clone();
                res.push(uuid);
                _ = self.add_to_db(&*track);
            }
        }
        Ok(res)
    }

    pub fn remove_temporary_tracks(&self) -> Result<()> {
        let mut tracks = self.get_every_track()?;
        tracks.retain(|track| {
            if track.temporary {
                _ = self.remove_from_db(&*track);
                false
            } else {
                true
            }
        });
        Ok(())
    }

    pub fn update(&self, settings: &mut UserSettings) -> Result<()> {
        let tracks = &self.get_every_track()?[0..];

        let mut files_paths = vec![];

        let temporary_tracks: Vec<_> = tracks.iter().filter(|track| track.temporary).collect();
        let temporary_tracks_paths: Vec<_> = temporary_tracks
            .iter()
            .map(|track| track.source_path.clone())
            .collect();

        for folder in &settings.library_paths {
            let folder = glob::Pattern::escape(folder);
            debug(folder.clone());
            for ext in EXTS_TO_LIB {
                for entry in
                    glob(&format!("{}/**/*{}", folder, ext).to_string()).expect("can`t to read")
                {
                    match entry {
                        Ok(path) => {
                            files_paths.push(path.to_str().unwrap().to_string());
                        }
                        Err(err) => {
                            error(err.to_string());
                        }
                    }
                }
            }
        }

        files_paths.retain(|path| !temporary_tracks_paths.contains(path));

        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(8)
            .build()
            .unwrap();

        let tracks: Vec<(Vec<_>, Vec<_>, Vec<_>)> = pool.install(|| {
            files_paths
                .par_iter()
                .filter_map(|path| {
                    Track::get_tracks_by_path(path, tracks, false)
                        .inspect_err(|err| error(err))
                        .ok()
                })
                .collect()
        });

        for i in tracks {
            for track_to_update in i.1 {
                _ = self.update_in_db(&*track_to_update);
            }
            for track_to_remove in i.2 {
                _ = self.remove_from_db(&*track_to_remove);
            }
        }

        for track in self.get_every_track()? {
            if !fs::exists(&track.source_path)? {
                self.remove_from_db(&track)?;
                debug(format!("not exists path removed: {}", track.path));
            }

            if settings.path_removed == true {
                let mut contains = false;
                for folder in &settings.library_paths {
                    if track.source_path.contains(folder) {
                        contains = true;
                    }
                }

                if contains == false {
                    debug(format!(
                        "not exists in lib paths track removed: {}",
                        track.path
                    ));
                    self.remove_from_db(&track)?;
                }
            }
        }

        if settings.path_removed == true {
            settings.path_removed = false;
        }

        let actual_tracks = self.get_every_track()?;

        Album::create_albums(self, &actual_tracks)?;
        Performer::create_performers(self, &actual_tracks)?;

        let mut playlists = self.get_every_playlist()?;

        for playlist in &mut playlists {
            playlist
                .tracks_ids
                .retain(|uuid| actual_tracks.iter().any(|f| f.uuid == *uuid));
            _ = self.update_in_db(playlist);
        }

        self.events_sender
            .lock_unw()
            .send(Event::UpdateLibrary)
            .unwrap();
        Ok(())
    }

    pub fn edit_track(
        &self,
        mut media: Track,
        _uuid: String,
        title: String,
        album: String,
        performer: String,
        genre: String,
        cover_path: Option<String>,
        path_to_banner: Option<String>,
    ) -> Result<()> {
        media.edit_metadata(
            self,
            title,
            album,
            performer,
            genre,
            cover_path,
            path_to_banner,
        )?;
        Ok(())
    }

    pub fn edit_album(&self, uuid: String, title: String, performer: String) -> Result<()> {
        let media = self.get_media_by_id(&uuid, MediaType::Album)?;
        media
            .unwrap_as_album()
            .edit_metadata(self, title, performer)?;
        Ok(())
    }

    pub fn edit_performer(&self, uuid: String, title: String) -> Result<()> {
        let media = self.get_media_by_id(&uuid, MediaType::Performer)?;
        media.unwrap_as_performer().edit_metadata(self, title)?;
        Ok(())
    }

    pub fn add_media_to_playlist(
        &self,
        playlist_uuid: String,
        uuid: String,
        media_type: MediaType,
    ) -> Result<()> {
        let mut playlists = self.get_every_playlist()?;
        let playlist = playlists
            .iter_mut()
            .find(|playlist| playlist.uuid == playlist_uuid)
            .ok_or_else(|| anyhow!("Playlist not exists"))?;

        let mut tracks_uuids = vec![];
        match media_type {
            MediaType::Track => {
                tracks_uuids = vec![uuid.clone()];
            }
            MediaType::Album => {
                let playable = self.get_media_by_id(&uuid, media_type)?;
                tracks_uuids = playable.unwrap_as_album().get_tracks_uuids();
            }
            MediaType::Performer => {
                let playable = self.get_media_by_id(&uuid, media_type)?;
                tracks_uuids = playable.unwrap_as_performer().get_tracks_uuids();
            }
            MediaType::Playlist => {
                let playable = self.get_media_by_id(&uuid, media_type)?;
                tracks_uuids = playable.unwrap_as_playlist().get_tracks_uuids();
            }
        }

        for id in tracks_uuids {
            if let Ok(_) = self
                .get_media_by_id(&id, MediaType::Track)
                .map_err(|err| error(err))
            {
                playlist.add_track(&self, id);
            }
        }

        Ok(())
    }

    pub fn remove_playlist(&self, playlist_uuid: String) -> Result<()> {
        if let Some(playlist) = self
            .get_every_playlist()?
            .iter_mut()
            .find(|playlist| playlist.uuid == playlist_uuid)
        {
            self.remove_from_db(playlist)?;
        }
        Ok(())
    }

    pub fn remove_track_from_playlist(
        &self,
        track_uuid: String,
        playlist_uuid: String,
    ) -> Result<()> {
        if let Some(playlist) = self
            .get_every_playlist()?
            .iter_mut()
            .find(|playlist| playlist.uuid == playlist_uuid)
        {
            playlist.remove_track(self, track_uuid);
        }
        Ok(())
    }
}
