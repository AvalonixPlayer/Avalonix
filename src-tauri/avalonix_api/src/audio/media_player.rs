use std::{
    fs::File,
    ops::Deref,
    ptr::null,
    sync::{
        Arc, Mutex,
        mpsc::{self, Receiver, Sender},
    },
    thread::{self, sleep},
    time::Duration,
};

use anyhow::{Context, Result, anyhow};
use better_sms::mutex::MutexWork;
use rkyv::DeserializeUnsized;
use rodio::{
    Decoder, DeviceTrait, MixerDeviceSink, Player, Source,
    cpal::{self, traits::HostTrait},
};

use crate::{
    audio::equalizer::{self, EqState, Equalizer, EqualizerSettings},
    events::Event::{self, VolumeChanged},
    logger::{self, debug, error, fatal},
    media::track::{self, Track},
};

pub struct MediaPlayer {
    _handle: MixerDeviceSink,
    player: Player,
    pub cur_track: Option<Track>,
    events_sender: Arc<Mutex<Sender<Event>>>,
    error_reciver: Arc<Mutex<Receiver<()>>>,
    eq_settings: EqualizerSettings,
    last_time: u64,
    eq_state: Option<Arc<Mutex<EqState>>>,
}

impl MediaPlayer {
    fn new_sink() -> Result<(MixerDeviceSink, Arc<Mutex<Receiver<()>>>)> {
        let (error_sender, error_reciver) = mpsc::channel();
        let cpal_device = cpal::default_host()
            .default_output_device()
            .ok_or(anyhow!("No output device"))?;
        let device: rodio::Device = cpal_device.into();

        let builder = rodio::DeviceSinkBuilder::default();
        let handle = builder
            .with_error_callback(move |err| {
                error_sender.send(()).unwrap();
                error(err.to_string());
            })
            .with_device(device)
            .open_stream()?;

        Ok((handle, Arc::new(Mutex::new(error_reciver))))
    }

    pub fn update_player(&mut self) -> Result<()> {
        let (sink, error_reciver) = Self::new_sink()?;
        self.player = rodio::Player::connect_new(sink.mixer());
        self.error_reciver = error_reciver;
        self._handle = sink;
        Ok(())
    }

    pub fn new(
        events_sender: &Arc<Mutex<Sender<Event>>>,
        eq_settings: EqualizerSettings,
    ) -> Result<Self> {
        let (sink, error_reciver) = Self::new_sink()?;
        let player = rodio::Player::connect_new(sink.mixer());

        Ok(Self {
            _handle: sink,
            player,
            cur_track: None,
            events_sender: events_sender.clone(),
            error_reciver: error_reciver,
            eq_settings,
            last_time: 0,
            eq_state: None,
        })
    }

    pub fn update_equalizer(&mut self, eq_settings: EqualizerSettings) -> Result<()> {
        self.eq_settings = eq_settings;
        if let Some(_) = &self.cur_track {
            let bands = self.eq_settings.generate_bands();

            if let Some(state) = &mut self.eq_state {
                state.lock_unw().update(&bands)?;
            }
        }
        Ok(())
    }

    pub fn play_track(&mut self, track: &Track) -> Result<()> {
        let path = &track.path;
        let file = File::open(path)?;
        self.cur_track = Some(track.clone());
        self.stop();

        let decoder = Decoder::try_from(file)?;

        let bands = self.eq_settings.generate_bands();

        let equalizer = Equalizer::new(decoder, &bands)?;

        self.player.append(equalizer.0);
        self.eq_state = Some(equalizer.1);
        self.play();
        self.seek(0)?;
        self.events_sender
            .lock_unw()
            .send(Event::CurTrackChanged)
            .unwrap();
        Ok(())
    }

    pub fn set_volume(&self, volume: f32) {
        self.player.set_volume(volume / 100.0);
        self.events_sender.lock_unw().send(VolumeChanged).unwrap();
    }

    pub fn get_volume(&self) -> f32 {
        self.player.volume()
    }

    pub fn stop(&mut self) {
        self.player.stop();
        self.player.clear();
        self.events_sender
            .lock_unw()
            .send(Event::CurTrackChanged)
            .unwrap();
    }

    fn play(&self) {
        self.player.play();
    }

    fn pause(&self) {
        self.player.pause();
    }

    pub fn is_paused(&self) -> bool {
        self.player.is_paused()
    }

    pub fn change_pause_state(&self) {
        if self.is_paused() {
            self.play();
        } else {
            self.pause();
        }
    }

    pub fn empty(&self) -> bool {
        self.player.empty()
    }

    pub fn get_start_position(&self) -> u64 {
        0
    }

    pub fn get_end_pos(&self) -> u64 {
        self.cur_track
            .as_ref()
            .map(|track| {
                track
                    .end_time
                    .as_secs()
                    .saturating_sub(track.start_time.as_secs())
            })
            .unwrap_or(0)
    }

    pub fn get_cur_pos(&self) -> u64 {
        self.cur_track
            .as_ref()
            .map(|track| {
                self.player
                    .get_pos()
                    .as_secs()
                    .saturating_sub(track.start_time.as_secs())
            })
            .unwrap_or(0)
    }

    pub fn seek(&self, pos: u64) -> Result<()> {
        let track = self.cur_track.as_ref().context("track is empty")?;

        let target_secs = track.start_time.as_secs() + pos;
        self.player.try_seek(Duration::from_secs(target_secs))?;

        Ok(())
    }

    pub fn update(player: &Arc<Mutex<Self>>) -> Result<()> {
        let player1 = player.clone();
        let player2 = player.clone();

        thread::spawn(move || {
            loop {
                let mut player = player1.lock_unw();

                if (player.get_end_pos() as i64) - (player.get_cur_pos() as i64) <= 0 {
                    player.stop();
                }

                player.last_time = player.get_cur_pos();

                drop(player);
                sleep(Duration::from_millis(100));
            }
        });

        thread::spawn(move || {
            loop {
                let error_reciver = player2.lock_unw().error_reciver.clone();
                error_reciver.lock_unw().recv().unwrap();
                let mut player = player2.lock_unw();
                player.try_refresh_sink().unwrap();
            }
        });
        Ok(())
    }

    pub fn try_refresh_sink(&mut self) -> Result<()> {
        self.update_player().unwrap();
        Ok(())
    }
}
