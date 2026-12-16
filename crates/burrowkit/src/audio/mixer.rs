use super::{
    Chip, Cue, Instrument, Priority, QUEUE_SIZE, SAMPLE_RATE, SYNTH_VOICES, Sample, Score,
    TimedNote, VOICES, valid_pitch,
};
use std::{f32::consts::TAU, sync::atomic::Ordering};

const METER_FRAMES: u32 = SAMPLE_RATE / 60;

pub(super) struct Mixer {
    chip: Chip,
    voices: [Option<Voice>; VOICES],
    clock: u64,
    pending: &'static [TimedNote],
    song_frame: u64,
    peaks: [f32; VOICES],
    meter_frames: u32,
}

struct Voice {
    priority: Priority,
    order: u64,
    playback: Playback,
}

enum Playback {
    Synth(Synth),
    Pcm(&'static [i16], &'static [Sample]),
}

impl Mixer {
    pub(super) fn new(chip: Chip) -> Self {
        Self {
            chip,
            voices: [const { None }; VOICES],
            clock: 0,
            pending: &[],
            song_frame: 0,
            peaks: [0.; VOICES],
            meter_frames: 0,
        }
    }

    fn command(&mut self, cue: Cue) {
        let (synths, samples) = self.voices.split_at_mut(SYNTH_VOICES);
        let (bank, priority, playback) = match cue {
            Cue::Stop => {
                self.pending = &[];
                self.voices.fill_with(|| None);
                return;
            }
            Cue::Sequence(notes) => {
                self.pending = notes;
                self.song_frame = 0;
                return;
            }
            Cue::Sample(sample, rest, priority) => {
                (samples, priority, Playback::Pcm(sample.0, rest))
            }
            Cue::Note(instrument, hz, ms, priority) => {
                let mut synth = Synth::new(instrument);
                synth.start(hz, ms);
                (synths, priority, Playback::Synth(synth))
            }
            Cue::Melody(instrument, score) => {
                for slot in synths.iter_mut() {
                    if let Some(Voice {
                        playback: Playback::Synth(s),
                        ..
                    }) = slot
                        && s.score.is_some()
                    {
                        *slot = None;
                    }
                }
                let mut synth = Synth::new(instrument);
                synth.score = Some(score);
                if !synth.advance() {
                    return;
                }
                (synths, Priority::Normal, Playback::Synth(synth))
            }
        };

        // None sorts first. Count commands rather than frames so simultaneous
        // notes still have a deterministic oldest voice.
        let slot = bank
            .iter_mut()
            .min_by_key(|slot| slot.as_ref().map(|v| (v.priority, v.order)))
            .unwrap();
        if slot.as_ref().is_some_and(|v| v.priority > priority) {
            return;
        }
        self.clock += 1;
        *slot = Some(Voice {
            priority,
            order: self.clock,
            playback,
        });
    }

    fn publish_peaks(&mut self) {
        // One atomic snapshot, four bits per channel, once per meter window.
        let mut packed = 0;
        for (i, peak) in self.peaks.iter().enumerate() {
            packed |= ((peak * 15.).ceil() as u32) << (4 * i);
        }
        self.chip.peaks.store(packed, Ordering::Relaxed);
        self.peaks.fill(0.);
        self.meter_frames = 0;
    }
}

impl Iterator for Mixer {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        for _ in 0..QUEUE_SIZE {
            let Ok(cue) = self.chip.queue.try_recv() else {
                break;
            };
            self.command(cue);
        }
        while let Some((&note, rest)) = self.pending.split_first() {
            if u64::from(note.at_ms) * u64::from(SAMPLE_RATE) / 1000 > self.song_frame {
                break;
            }
            self.pending = rest;
            self.command(Cue::Note(
                note.instrument,
                note.hz,
                note.duration_ms,
                Priority::Normal,
            ));
        }
        self.song_frame += 1;
        let mut mix = 0.;
        for (slot, peak) in self.voices.iter_mut().zip(&mut self.peaks) {
            let Some(voice) = slot else { continue };
            let (value, finished) = match &mut voice.playback {
                Playback::Synth(synth) => synth.render(),
                Playback::Pcm(frames, pending) => {
                    let value = f32::from(frames[0]) / 32768.;
                    *frames = &frames[1..];
                    if frames.is_empty()
                        && let Some((next, rest)) = pending.split_first()
                    {
                        *frames = next.0;
                        *pending = rest;
                    }
                    (value, frames.is_empty())
                }
            };
            *peak = peak.max(value.abs());
            mix += value;
            if finished {
                *slot = None;
            }
        }
        self.meter_frames += 1;
        if self.meter_frames == METER_FRAMES {
            self.publish_peaks();
        }
        // Leave headroom even if all eight voices peak in phase.
        Some(mix * 0.12)
    }
}

struct Synth {
    instrument: Instrument,
    // Some(&[]) marks the final note of a melody, distinct from a one-shot.
    score: Option<Score>,
    phase: f32,
    step: f32,
    noise: u32,
    elapsed: u32,
    duration: u32,
}

impl Synth {
    fn new(instrument: Instrument) -> Self {
        Self {
            instrument,
            score: None,
            phase: 0.,
            step: 0.,
            noise: 0xcafebabe,
            elapsed: 0,
            duration: 0,
        }
    }

    fn start(&mut self, hz: u16, ms: u16) {
        self.phase = 0.;
        self.step = if valid_pitch(hz) {
            f32::from(hz) / SAMPLE_RATE as f32
        } else {
            0.
        };
        self.elapsed = 0;
        self.duration = u32::from(ms) * SAMPLE_RATE / 1000;
    }

    fn advance(&mut self) -> bool {
        if let Some(score) = self.score {
            for (i, &(hz, ms)) in score.iter().enumerate() {
                if ms > 0 {
                    self.score = Some(&score[i + 1..]);
                    self.start(hz, ms);
                    return true;
                }
            }
        }
        false
    }

    fn render(&mut self) -> (f32, bool) {
        let remaining = self.duration - self.elapsed;
        let value = if self.step == 0. {
            0.
        } else {
            // Smooth the leading and trailing edges over 1 and 5 ms.
            let attack = (self.elapsed as f32 / 44.).min(1.);
            let release = ((remaining - 1) as f32 / 220.).min(1.);
            let decay = remaining as f32 / self.duration as f32;
            let wave = match self.instrument {
                Instrument::Pulse => {
                    if self.phase < 0.5 {
                        1.
                    } else {
                        -1.
                    }
                }
                Instrument::Triangle => 1. - 4. * (self.phase - 0.5).abs(),
                Instrument::Pluck => (2. * self.phase - 1.) * decay.powi(3),
                Instrument::Bell => {
                    let angle = TAU * self.phase;
                    let overtone = if self.step < 1. / 6. {
                        (3. * angle).sin() * 0.3 * decay
                    } else {
                        0.
                    };
                    (angle.sin() * 0.7 + overtone) * decay
                }
                Instrument::Noise => self.noise as i32 as f32 / i32::MAX as f32 * decay,
            };
            self.phase += self.step;
            if self.phase >= 1. {
                self.phase -= 1.;
                if self.instrument == Instrument::Noise {
                    self.noise ^= self.noise << 13;
                    self.noise ^= self.noise >> 17;
                    self.noise ^= self.noise << 5;
                }
            }
            wave * attack * release
        };
        self.elapsed += 1;
        (value, remaining == 1 && !self.advance())
    }
}
