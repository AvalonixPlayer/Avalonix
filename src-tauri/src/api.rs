use std::{
    env, fs,
    sync::{
        mpsc::{self, Receiver},
        Arc, Mutex, RwLock,
    },
    thread,
    time::Duration,
};

use anyhow::{anyhow, Result};
use avalonix_api::{
    audio::media_player::MediaPlayer,
    disk::{db::DB, user::settings::UserSettings},
    events::Event,
    logger::error,
    media::play_queue::PlayQueue,
    tcp::{run_listener, run_stream, send_data},
};
use better_sms::{
    arc::ArcCreate,
    mutex::{MutexCreate, MutexWork},
};

pub struct API {
    pub db: Arc<RwLock<DB>>,
    pub media_player: Arc<Mutex<MediaPlayer>>,
    pub queue: Arc<Mutex<PlayQueue>>,
    pub settings: Arc<Mutex<UserSettings>>,
    pub events_reciver: Receiver<Event>,
}

pub async fn init_api() -> Result<API> {
    let (sender, reciver) = mpsc::channel::<Event>();

    let sender_arc = sender.create_mutex().create_arc();

    let settings = Mutex::new(UserSettings::open()?).create_arc();

    let media_player = MediaPlayer::new(&sender_arc, settings.lock_unw().equalizer.clone())?
        .create_mutex()
        .create_arc();

    _ = MediaPlayer::update(&media_player);
    let queue = PlayQueue::new(&media_player, &sender_arc)
        .create_mutex()
        .create_arc();

    let db;

    let args: Vec<String> = env::args().collect();
    let start_run_file_path = args.get(1);
    match DB::open(&sender_arc) {
        Ok(base) => {
            base.remove_temporary_tracks()?;
            db = RwLock::new(base).create_arc();
            _ = run_listener(&db.clone(), &queue).await?;
            if let Some(start_run_file_path) = start_run_file_path {
                let path = start_run_file_path.trim();
                if let Ok(uuids) = db.read().unwrap().add_temporary_tracks(path) {
                    _ = queue.lock_unw().add_tracks(uuids).map_err(|err| error(err));
                }
            }
        }
        Err(_) => {
            if let Some(start_run_file_path) = start_run_file_path {
                let mut stream = run_stream().await?;
                send_data(&mut stream, start_run_file_path.trim()).await?;
            }

            return Err(anyhow!("it's not a first app"));
        }
    }

    PlayQueue::play(&queue, &db)?;

    Ok(API {
        db,
        media_player,
        queue,
        settings,
        events_reciver: reciver,
    })
}
