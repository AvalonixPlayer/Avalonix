use std::{
    sync::{Arc, Mutex, RwLock, mpsc::Sender},
    thread::{self, sleep},
    time::Duration,
};

use anyhow::{Ok, Result, anyhow, bail};
use better_sms::mutex::MutexWork;
use rand::{rng, seq::SliceRandom};

use crate::{
    audio::media_player::MediaPlayer,
    disk::db::DB,
    events::Event,
    logger::{error, fatal},
    media::playable_type::MediaType::Track,
};

pub struct PlayQueue {
    pub tracks_uuids_in_queue_shuffled: Vec<String>,
    pub tracks_uuids_in_queue_real: Vec<String>,
    pub current_uuid_index: usize,
    pub shuffle: bool,
    pub media_player: Arc<Mutex<MediaPlayer>>,
    pub events_sender: Arc<Mutex<Sender<Event>>>,
    pub current_uuid: Option<String>,
    force_back: bool,
}

impl PlayQueue {
    pub fn new(
        media_player: &Arc<Mutex<MediaPlayer>>,
        events_sender: &Arc<Mutex<Sender<Event>>>,
    ) -> Self {
        Self {
            tracks_uuids_in_queue_shuffled: vec![],
            tracks_uuids_in_queue_real: vec![],
            current_uuid_index: 0,
            shuffle: false,
            media_player: media_player.clone(),
            events_sender: events_sender.clone(),
            current_uuid: None,
            force_back: false,
        }
    }

    pub fn clear(&mut self) {
        self.current_uuid_index = 0;
        self.tracks_uuids_in_queue_shuffled.clear();
        self.tracks_uuids_in_queue_real.clear();
        self.media_player.lock_unw().stop();
    }

    fn play_loop(
        queue: Arc<Mutex<Self>>,
        player: Arc<Mutex<MediaPlayer>>,
        db: Arc<RwLock<DB>>,
    ) -> Result<()> {
        let mut queue = queue.lock_unw();
        let empty = player.lock_unw().empty();

        if queue.tracks_uuids_in_queue_real.len() == 0 {
            queue.current_uuid_index = 0;
            return Ok(());
        }

        if !empty {
            return Ok(());
        }

        if !queue.force_back {
            if queue.tracks_uuids_in_queue_real.len() == 1 {
                queue.current_uuid_index += 0;
            } else {
                if queue.tracks_uuids_in_queue_real.len() > queue.current_uuid_index + 1 {
                    queue.current_uuid_index += 1;
                } else {
                    queue.current_uuid_index = 0;
                }
            }
        }

        if queue.current_uuid_index >= queue.tracks_uuids_in_queue_real.len() {
            queue.current_uuid_index = queue.tracks_uuids_in_queue_real.len() - 1;
        }

        let uuid = match queue.shuffle {
            true => queue
                .tracks_uuids_in_queue_shuffled
                .get(queue.current_uuid_index as usize)
                .ok_or_else(|| {
                    anyhow!(format!(
                        "Current index incorrect: {} {}",
                        queue.current_uuid_index,
                        queue.tracks_uuids_in_queue_real.len()
                    ))
                })?
                .clone(),
            false => queue
                .tracks_uuids_in_queue_real
                .get(queue.current_uuid_index as usize)
                .ok_or_else(|| {
                    anyhow!(format!(
                        "Current index incorrect: {} {}",
                        queue.current_uuid_index,
                        queue.tracks_uuids_in_queue_real.len()
                    ))
                })?
                .clone(),
        };
        queue.current_uuid = Some(uuid.clone());

        let track = db
            .read()
            .unwrap()
            .get_media_by_id(&uuid, Track)?
            .unwrap_as_track();

        player.lock_unw().play_track(&track)?;
        queue.force_back = false;
        Ok(())
    }

    pub fn play(queue: &Arc<Mutex<Self>>, db: &Arc<RwLock<DB>>) -> Result<()> {
        let queue = queue.clone();
        let player = queue.lock_unw().media_player.clone();
        let db = db.clone();
        thread::spawn(move || -> anyhow::Result<()> {
            loop {
                if let Err(err) = Self::play_loop(queue.clone(), player.clone(), db.clone()) {
                    let mut guard = queue.lock_unw();
                    if let Some(cur) = guard.current_uuid.clone() {
                        _ = guard.remove_track(cur).map_err(|e| error(e));
                    }
                    error(err);
                }

                sleep(Duration::from_millis(100));
            }
            #[allow(unreachable_code)]
            Ok(())
        });
        Ok(())
    }

    pub fn add_tracks(&mut self, mut tracks_ids: Vec<String>) -> Result<()> {
        if self.tracks_uuids_in_queue_real.len() == 0 {
            self.force_back = true;
        }
        for id in &tracks_ids {
            if let Some(position) = self.tracks_uuids_in_queue_real.iter().position(|x| x == id) {
                self.tracks_uuids_in_queue_real.remove(position);
            }
        }
        self.tracks_uuids_in_queue_real.append(&mut tracks_ids);
        self.tracks_uuids_in_queue_shuffled = self.tracks_uuids_in_queue_real.clone();
        if self.shuffle {
            self.tracks_uuids_in_queue_shuffled.shuffle(&mut rng());
        }
        self.events_sender
            .lock_unw()
            .send(Event::UpdateQueue)
            .unwrap();
        Ok(())
    }

    pub fn remove_track(&mut self, uuid: String) -> Result<()> {
        if let Some(index) = self
            .tracks_uuids_in_queue_real
            .iter()
            .position(|x| *x == uuid)
        {
            if let Some(cur_uuid) = &self.current_uuid {
                if uuid == *cur_uuid {
                    self.media_player.lock_unw().stop();
                }
            }
            self.tracks_uuids_in_queue_real.remove(index);

            let p = self
                .tracks_uuids_in_queue_shuffled
                .iter()
                .position(|x| *x == uuid)
                .unwrap();
            self.tracks_uuids_in_queue_shuffled.remove(p);
            if index == self.current_uuid_index {
                self.media_player.lock_unw().stop();
            }
            self.events_sender
                .lock_unw()
                .send(Event::UpdateQueue)
                .unwrap();

            if self.tracks_uuids_in_queue_real.len() == 0 {
                self.media_player.lock_unw().stop();
            }

            return Ok(());
        }
        bail!("not uuid")
    }

    pub fn next(&mut self) -> Result<()> {
        self.media_player.lock_unw().stop();
        Ok(())
    }

    pub fn back(&mut self) -> Result<()> {
        self.force_back = true;
        self.media_player.lock_unw().stop();
        if self.current_uuid_index > 0 {
            self.current_uuid_index -= 1;
        } else {
            self.current_uuid_index = 0;
        }
        Ok(())
    }

    pub fn switch_shuffle(&mut self) -> Result<bool> {
        self.shuffle = !self.shuffle;

        let mut queue_to_set_index = vec![];

        if self.shuffle {
            if !self.tracks_uuids_in_queue_real.is_empty() {
                self.tracks_uuids_in_queue_shuffled.shuffle(&mut rng());
                queue_to_set_index = self.tracks_uuids_in_queue_shuffled.clone();
            }
        } else {
            queue_to_set_index = self.tracks_uuids_in_queue_real.clone();
            self.tracks_uuids_in_queue_shuffled = self.tracks_uuids_in_queue_real.clone();
        }

        if let Some(current_uuid) = &self.current_uuid {
            if let Some(new_uuid_index) = queue_to_set_index
                .iter()
                .position(|uuid| *uuid == *current_uuid)
            {
                self.current_uuid_index = new_uuid_index;
            }
        }

        self.events_sender
            .lock_unw()
            .send(Event::UpdateQueue)
            .unwrap();
        Ok(self.shuffle)
    }

    pub fn get_current_uuid(&mut self) -> Option<String> {
        self.current_uuid.clone()
    }

    pub fn start_by_uuid(&mut self, uuid: String) -> Result<()> {
        self.media_player.lock_unw().stop();
        let tracks_uuids = match self.shuffle {
            true => &self.tracks_uuids_in_queue_shuffled,
            false => &self.tracks_uuids_in_queue_real,
        };
        if let Some(index) = tracks_uuids.iter().position(|x| *x == uuid) {
            self.force_back = true;
            self.current_uuid_index = index;
            Ok(())
        } else {
            bail!("no uuid in queue")
        }
    }

    pub fn swap_tracks(
        &mut self,
        selected_track_index: usize,
        swap_track_index: usize,
    ) -> Result<()> {
        let mut current_uuid_index = 0;
        match self.shuffle {
            true => {
                let item = self
                    .tracks_uuids_in_queue_shuffled
                    .remove(selected_track_index);
                self.tracks_uuids_in_queue_shuffled
                    .insert(swap_track_index, item);
                if let Some(cur_uuid) = &self.current_uuid {
                    current_uuid_index = self
                        .tracks_uuids_in_queue_shuffled
                        .iter()
                        .position(|track_uuid| **track_uuid == *cur_uuid)
                        .unwrap();
                }
            }
            false => {
                let item = self.tracks_uuids_in_queue_real.remove(selected_track_index);
                self.tracks_uuids_in_queue_real
                    .insert(swap_track_index, item);
                if let Some(cur_uuid) = &self.current_uuid {
                    current_uuid_index = self
                        .tracks_uuids_in_queue_real
                        .iter()
                        .position(|track_uuid| **track_uuid == *cur_uuid)
                        .unwrap();
                }
            }
        }

        self.current_uuid_index = current_uuid_index;
        self.events_sender
            .lock_unw()
            .send(Event::UpdateQueue)
            .unwrap();
        Ok(())
    }
}
