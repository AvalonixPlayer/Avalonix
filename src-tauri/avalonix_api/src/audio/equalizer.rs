use anyhow::{Result, anyhow};
use better_sms::mutex::MutexWork;
use biquad::{Biquad, Coefficients, DirectForm1, ToHertz};
use rodio::{Source, source::SeekError};
use serde::{Deserialize, Serialize};
use std::{
    num::NonZero,
    sync::{Arc, Mutex},
    time::Duration,
};
use ts_rs::TS;

pub const NINE_BAND_FREQS: [f32; 9] = [
    63.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0,
];

#[derive(Deserialize, Serialize, TS, Debug, Clone)]
pub struct EqualizerSettings {
    pub bands_freqs: Vec<f32>,
}

impl EqualizerSettings {
    pub fn new() -> Self {
        let mut freqs = vec![];
        for _ in 0..NINE_BAND_FREQS.len() {
            freqs.push(0.0);
        }

        Self { bands_freqs: freqs }
    }

    pub fn generate_bands(&self) -> [(f32, f32, f32); 9] {
        let mut bands: [(f32, f32, f32); 9] = [
            (0.0, 0.0, 0.0),
            (0.0, 0.0, 0.0),
            (0.0, 0.0, 0.0),
            (0.0, 0.0, 0.0),
            (0.0, 0.0, 0.0),
            (0.0, 0.0, 0.0),
            (0.0, 0.0, 0.0),
            (0.0, 0.0, 0.0),
            (0.0, 0.0, 0.0),
        ];
        for i in 0..self.bands_freqs.len() {
            bands[i] = (NINE_BAND_FREQS[i], self.bands_freqs[i], 0.8);
        }
        bands
    }
}

pub struct Equalizer<I> {
    input: I,
    current_channel: usize,
    state: Arc<Mutex<EqState>>,
}

pub struct EqState {
    bands: Vec<Vec<DirectForm1<f32>>>,
    channels: usize,
    sample_rate: u32,
}

impl EqState {
    pub fn update(&mut self, bands_configs: &[(f32, f32, f32)]) -> Result<()> {
        let sample_rate: u32 = self.sample_rate;

        for (i, &(freq, gain_db, q)) in bands_configs.iter().enumerate() {
            let coeffs = Coefficients::<f32>::from_params(
                biquad::Type::PeakingEQ(gain_db),
                sample_rate.hz(),
                freq.hz(),
                q,
            )
            .map_err(|_| anyhow!("Failed coeffs"))?;

            for filter in &mut self.bands[i] {
                filter.update_coefficients(coeffs);
            }
        }
        Ok(())
    }
}

impl<I> Equalizer<I>
where
    I: Source<Item = f32>,
{
    pub fn new(input: I, bands_configs: &[(f32, f32, f32)]) -> Result<(Self, Arc<Mutex<EqState>>)> {
        let channels: u16 = input.channels().into();
        let sample_rate: u32 = input.sample_rate().into();

        let mut bands = vec![];

        for &(freq, gain_db, q) in bands_configs {
            let coeffs = Coefficients::<f32>::from_params(
                biquad::Type::PeakingEQ(gain_db),
                sample_rate.hz(),
                freq.hz(),
                q,
            )
            .map_err(|_| anyhow!("Failed coeffs"))?;

            let channel_filters = (0..channels)
                .map(|_| DirectForm1::<f32>::new(coeffs))
                .collect();

            bands.push(channel_filters);
        }

        let state = Arc::new(Mutex::new(EqState {
            bands,
            channels: channels as usize,
            sample_rate: sample_rate,
        }));

        let equalizer = Self {
            input,
            current_channel: 0,
            state: state.clone(),
        };

        Ok((equalizer, state))
    }
}

impl<I> Iterator for Equalizer<I>
where
    I: Source<Item = f32>,
{
    type Item = f32;

    fn next(&mut self) -> Option<Self::Item> {
        let mut sample = self.input.next()?;
        let mut state = self.state.lock_unw();

        for band in &mut state.bands {
            sample = band[self.current_channel].run(sample);
        }

        self.current_channel = (self.current_channel + 1) % state.channels;

        Some(sample)
    }
}

impl<I> Source for Equalizer<I>
where
    I: Source<Item = f32>,
{
    fn current_span_len(&self) -> Option<usize> {
        self.input.current_span_len()
    }

    fn channels(&self) -> NonZero<u16> {
        self.input.channels()
    }

    fn sample_rate(&self) -> NonZero<u32> {
        self.input.sample_rate()
    }

    fn total_duration(&self) -> Option<Duration> {
        self.input.total_duration()
    }

    fn try_seek(&mut self, pos: Duration) -> Result<(), SeekError> {
        self.current_channel = 0;
        self.input.try_seek(pos)
    }
}
