#[cfg(test)]
mod tests {
    use std::{
        env,
        sync::{Arc, Mutex, RwLock, mpsc},
        thread::{self, sleep},
        time::Duration,
    };

    use anyhow::{Result, anyhow};
    use better_sms::mutex::MutexCreate;

    use crate::{
        audio::media_player::MediaPlayer,
        disk::{db::DB, user::settings::UserSettings},
        logger::{debug, error},
        media::{
            album::Album, performer::Performer, play_queue, play_queue::PlayQueue, track::Track,
        },
    };
    use better_sms::arc::ArcCreate;

    #[test]
    fn test_media_player() -> Result<()> {
        let (s, e) = mpsc::channel();
        let s_arc = s.create_mutex().create_arc();

        let settings = UserSettings::open()?;
        let eq = settings.equalizer;

        let mut player = MediaPlayer::new(&s_arc, eq)?;
        let db = DB::open(&s_arc)?;
        let track = db
            .get_every_track()?
            .get(0)
            .ok_or_else(|| anyhow!("Tracks don`t exists"))?
            .clone();

        player.play_track(&track);
        thread::sleep(Duration::from_secs(100));
        for _ in 0..2 {
            thread::sleep(Duration::from_secs(1));
            player.change_pause_state();
        }

        player.seek(player.get_cur_pos() + 50);
        thread::sleep(Duration::from_secs(1));
        player.set_volume(player.get_volume() - 0.9);
        thread::sleep(Duration::from_secs(30));
        player.stop();
        Ok(())
    }

    /*#[test]
    fn test_db() -> Result<()> {
        let args: Vec<String> = env::args().collect();
        let settings = UserSettings::open()?;
        let db = DB::open()?;
        let every_tracks_in_db: &[Track] = &db.get_every_track()?[0..];

        if let Ok(media_path) = std::env::var("ADD_MEDIA") {
            let tracks = Track::get_tracks_by_path(&media_path, every_tracks_in_db, &db)?;
            let albums = Album::create_albums(&db, &db.get_every_track()?[0..])?;
            let performers = Performer::create_performers(&db, &db.get_every_track()?[0..])?;
        }

        db.update(&settings);
        let tracks = db.get_every_track()?;
        let albums = db.get_every_album()?;
        let performers = db.get_every_performer()?;
        debug(format!("tracks: {}", tracks.len()));
        debug(format!("albums: {}", albums.len()));
        debug(format!("performers: {}", performers.len()));

        for i in tracks {
            debug(i);
        }

        for i in albums {
            debug(i);
        }

        for i in performers {
            debug(i);
        }
        Ok(())
    }*/

    /*#[test]
    fn test_play_queue() -> Result<()> {
        let player = Arc::new(Mutex::new(MediaPlayer::new()?));
        let (sender, reciver) = mpsc::channel();
        let mut queue = PlayQueue::new(&player, &sender.create_mutex().create_arc());

        let db = Arc::new(RwLock::new(DB::open()?));
        let every_tracks_in_db = &db.lock().unwrap().get_every_track()?;

        queue.add_tracks(vec![every_tracks_in_db[0].uuid.clone()]);

        let queue_arc = Arc::new(Mutex::new(queue));
        PlayQueue::play(&queue_arc, &db);
        loop {
            sleep(Duration::new(5, 0));
            queue_arc.lock().unwrap().next();
            sleep(Duration::new(5, 0));
            queue_arc.lock().unwrap().back();
        }

        Ok(())
    }*/
}
