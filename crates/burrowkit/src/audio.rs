//! Burrowtone's desktop sound chip. One Bevy source owns all eight voices.
mod mixer;
#[cfg(test)]
mod tests;

use bevy::{
    audio::{AddAudioSource, ChannelCount, SampleRate, Source},
    prelude::*,
    reflect::TypePath,
};
use crossbeam_channel::{Receiver, Sender, bounded};
use mixer::Mixer;
use std::{
    sync::{
        Arc,
        atomic::{AtomicU32, Ordering},
    },
    time::Duration,
};

/// Provisional desktop audio format and voice budget.
pub const SAMPLE_RATE: u32 = 44_100;
pub const SYNTH_VOICES: usize = 6;
pub const SAMPLE_VOICES: usize = 2;
const VOICES: usize = SYNTH_VOICES + SAMPLE_VOICES;
const QUEUE_SIZE: usize = 32;

/// Shared instruments. For Noise, pitch sets the rate of noise changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Instrument {
    Pulse,
    Triangle,
    Pluck,
    Bell,
    Noise,
}

/// A full bank replaces its oldest lowest-priority voice, unless the new
/// cue has even lower priority. Synths and samples have separate banks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Priority {
    Low,
    Normal,
    High,
}

/// Borrowed mono PCM. Game assets stay outside the audio thread's allocator.
#[derive(Clone, Copy, Debug)]
pub struct Sample(&'static [i16]);

impl Sample {
    /// One to 44,100 signed 16-bit frames at 44.1 kHz (one second maximum).
    pub const fn new(frames: &'static [i16]) -> Option<Self> {
        if frames.is_empty() || frames.len() > SAMPLE_RATE as usize {
            None
        } else {
            Some(Self(frames))
        }
    }
}

type Score = &'static [(u16, u16)];

/// One synth note in a polyphonic score. Times are relative to the start
/// of the score, so repeated subdivisions never accumulate rounding error.
#[derive(Clone, Copy, Debug)]
pub struct TimedNote {
    pub at_ms: u32,
    pub instrument: Instrument,
    pub hz: u16,
    pub duration_ms: u16,
}

enum Cue {
    Note(Instrument, u16, u16, Priority),
    Melody(Instrument, Score),
    Sequence(&'static [TimedNote]),
    Sample(Sample, &'static [Sample], Priority),
    Stop,
}

/// Nonblocking access to the console's mono stream. The queue holds 32
/// pending commands. Voice priorities apply when the mixer consumes them.
#[derive(Resource)]
pub struct Burrowtone {
    tx: Sender<Cue>,
    peaks: Arc<AtomicU32>,
}

impl Burrowtone {
    /// Drive the same mono mixer without a device, e.g. for WAV export.
    /// Each call to next() advances the clock by one frame at SAMPLE_RATE.
    pub fn offline() -> (Self, impl Iterator<Item = f32>) {
        let (sound, chip) = channel();
        (sound, chip.decoder())
    }

    /// Schedule normal-priority notes in ascending start-time order.
    /// Replaces pending notes. Already sounding voices finish normally.
    /// Returns false for invalid notes, unsorted times, or a failed enqueue.
    pub fn sequence(&self, notes: &'static [TimedNote]) -> bool {
        notes.is_sorted_by_key(|n| n.at_ms)
            && notes.iter().all(|n| valid_pitch(n.hz) && n.duration_ms > 0)
            && self.tx.try_send(Cue::Sequence(notes)).is_ok()
    }

    /// Queue a note from 1 to 22,049 Hz for a positive number of milliseconds.
    /// Returns false for invalid parameters or a full or disconnected queue.
    pub fn note(&self, instrument: Instrument, hz: u16, ms: u16, priority: Priority) -> bool {
        valid_pitch(hz)
            && ms > 0
            && self
                .tx
                .try_send(Cue::Note(instrument, hz, ms, priority))
                .is_ok()
    }

    /// Queue a one-shot sample. Returns false if the queue is full or disconnected.
    pub fn sample(&self, sample: Sample, priority: Priority) -> bool {
        self.tx.try_send(Cue::Sample(sample, &[], priority)).is_ok()
    }

    /// Play consecutive clips on one sample voice without gaps between clips.
    /// Stopping or stealing the voice cancels the rest of the phrase.
    pub fn sample_chain(&self, clips: &'static [Sample], priority: Priority) -> bool {
        let Some((&first, rest)) = clips.split_first() else {
            return false;
        };
        self.tx.try_send(Cue::Sample(first, rest, priority)).is_ok()
    }

    /// Replace the melody with (frequency in Hz, duration in ms) pairs.
    /// Zero Hz is a rest. An empty score stops the melody.
    pub fn melody(&self, score: Score) {
        self.melody_on(Instrument::Pulse, score);
    }

    /// Play a score on one normal-priority synth voice. Stealing it ends the score.
    pub fn melody_on(&self, instrument: Instrument, score: Score) {
        let _ = self.tx.try_send(Cue::Melody(instrument, score));
    }

    /// Trigger a high-priority burst of decaying noise.
    pub fn impact(&self) {
        self.note(Instrument::Noise, 11_025, 100, Priority::High);
    }

    /// Queue silence for both banks, including the melody.
    pub fn stop_all(&self) -> bool {
        self.tx.try_send(Cue::Stop).is_ok()
    }

    /// Peak levels over the last completed 1/60 second of mixed audio.
    /// Each value is 0..=15, with synth voices first and samples last.
    pub fn levels(&self) -> [u8; VOICES] {
        let packed = self.peaks.load(Ordering::Relaxed);
        std::array::from_fn(|i| ((packed >> (4 * i)) & 15) as u8)
    }
}

fn valid_pitch(hz: u16) -> bool {
    hz > 0 && u32::from(hz) < SAMPLE_RATE / 2
}

#[derive(Asset, TypePath, Clone)]
struct Chip {
    queue: Receiver<Cue>,
    peaks: Arc<AtomicU32>,
}

fn channel() -> (Burrowtone, Chip) {
    let (tx, queue) = bounded(QUEUE_SIZE);
    let peaks = Arc::<AtomicU32>::default();
    (
        Burrowtone {
            tx,
            peaks: peaks.clone(),
        },
        Chip { queue, peaks },
    )
}

pub(super) fn install(app: &mut App) {
    let (sound, chip) = channel();
    app.add_audio_source::<Chip>()
        .insert_resource(sound)
        .add_systems(
            PreStartup,
            move |mut commands: Commands, mut chips: ResMut<Assets<Chip>>| {
                commands.spawn(AudioPlayer(chips.add(chip.clone())));
            },
        );
}

impl Decodable for Chip {
    type Decoder = Mixer;

    fn decoder(&self) -> Mixer {
        Mixer::new(self.clone())
    }
}

impl Source for Mixer {
    fn current_span_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> ChannelCount {
        ChannelCount::new(1).unwrap()
    }
    fn sample_rate(&self) -> SampleRate {
        SampleRate::new(SAMPLE_RATE).unwrap()
    }
    fn total_duration(&self) -> Option<Duration> {
        None
    }
}
