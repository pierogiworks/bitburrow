//! Original ten-second scores for the six Burrowtone synth voices.
//! Pitches use MIDI numbers (60 = middle C, 0 = rest). No MIDI playback,
//! sampled instruments, or effects are involved.
use burrowkit::{
    Instrument::{self, *},
    TimedNote,
};
use std::sync::LazyLock;

pub const LENGTH_MS: u32 = 10_000;

pub struct Song {
    pub title: &'static str,
    pub genre: &'static str,
    pub notes: Vec<TimedNote>,
}

pub static SONGS: LazyLock<[Song; 3]> = LazyLock::new(|| {
    [
        Song {
            title: "Moss Hop",
            genre: "PLATFORMER",
            notes: moss_hop(),
        },
        Song {
            title: "Lantern Lake",
            genre: "FANTASY RPG",
            notes: lantern_lake(),
        },
        Song {
            title: "Redline",
            genre: "RACING",
            notes: redline(),
        },
    ]
});

// Work in musical subdivisions, converting absolute positions to milliseconds
// only when placing notes. A gate shorter than the step leaves a little air.
struct Score {
    ticks: u32,
    notes: Vec<TimedNote>,
}

impl Score {
    fn new(ticks: u32) -> Self {
        Self {
            ticks,
            notes: Vec::new(),
        }
    }

    fn time(&self, tick: u32) -> u32 {
        (tick * LENGTH_MS + self.ticks / 2) / self.ticks
    }

    fn note(&mut self, at: u32, instrument: Instrument, key: u8, ticks: u32, gate: u32) {
        if key == 0 {
            return;
        }
        let at_ms = self.time(at);
        let hz = (440. * 2_f64.powf((f64::from(key) - 69.) / 12.)).round() as u16;
        let duration_ms = ((self.time(at + ticks) - at_ms) * gate / 100) as u16;
        self.notes.push(TimedNote {
            at_ms,
            instrument,
            hz,
            duration_ms,
        });
    }

    fn line(&mut self, mut at: u32, instrument: Instrument, gate: u32, phrase: &[(u8, u32)]) {
        for &(key, ticks) in phrase {
            self.note(at, instrument, key, ticks, gate);
            at += ticks;
        }
    }

    fn noise(&mut self, tick: u32, hz: u16, duration_ms: u16) {
        self.notes.push(TimedNote {
            at_ms: self.time(tick),
            instrument: Noise,
            hz,
            duration_ms,
        });
    }

    fn finish(mut self) -> Vec<TimedNote> {
        self.notes.sort_by_key(|n| n.at_ms);
        self.notes
    }
}

// Platformer • C major, 144 bpm. Swing eighths on a triplet grid.
// A two-bar question, an answer a fourth higher, then a quick run home.
fn moss_hop() -> Vec<TimedNote> {
    let mut s = Score::new(6 * 12);
    #[rustfmt::skip]
    let tune: [&[(u8, u32)]; 6] = [
        &[(67,2),(72,1),(76,3),(79,2),(76,1),(72,2),(0,1)],
        &[(69,2),(72,1),(76,2),(72,1),(71,3),(67,3)],
        &[(72,2),(77,1),(81,3),(84,2),(81,1),(77,2),(0,1)],
        &[(76,2),(74,1),(72,2),(69,1),(74,3),(71,2),(67,1)],
        &[(69,2),(72,1),(76,2),(79,1),(81,2),(79,1),(76,2),(74,1)],
        &[(71,1),(74,1),(77,1),(79,2),(71,1),(72,6)],
    ];
    // Root, fifth, two offbeat chord tones.
    let chords = [
        (48, 55, 64, 67),
        (45, 52, 60, 64),
        (41, 48, 57, 60),
        (43, 50, 59, 62),
        (45, 52, 60, 64),
        (43, 50, 59, 65),
    ];
    for (bar, (root, fifth, third, top)) in chords.into_iter().enumerate() {
        let b = bar as u32 * 12;
        s.line(b, Bell, 95, tune[bar]);
        for beat in 0..4 {
            let t = b + beat * 3;
            if t >= 66 {
                break;
            }
            s.note(
                t,
                Triangle,
                [root, fifth, root + 12, fifth][beat as usize],
                2,
                88,
            );
            for key in [third, top] {
                s.note(t + 2, Pluck, key, 1, 95);
            }
            s.noise(
                t,
                if beat % 2 == 0 { 14000 } else { 3600 },
                if beat % 2 == 0 { 28 } else { 70 },
            );
        }
    }
    // Little answering chirps in the gaps after the two leaps.
    for (at, key) in [(11, 84), (35, 89)] {
        s.note(at, Triangle, key, 1, 60);
    }
    s.note(66, Triangle, 48, 6, 95);
    s.note(66, Bell, 64, 6, 100);
    s.note(66, Bell, 67, 6, 100);
    s.note(68, Bell, 84, 4, 100);
    s.finish()
}

// Fantasy RPG • 72 bpm, four bars of 3/4. A slow triangle motif over
// Dm9, Bbmaj7, Gm9 and Dm(add9). Plucked strings outline the chords
// and high bells answer on the offbeats.
fn lantern_lake() -> Vec<TimedNote> {
    let mut s = Score::new(4 * 12);
    let harmony = [
        (38, 57, [50, 57, 64, 65, 69, 72]),
        (34, 53, [46, 53, 57, 62, 65, 69]),
        (31, 58, [43, 50, 57, 58, 62, 65]),
        (38, 57, [50, 57, 62, 65, 69, 74]),
    ];
    for (bar, (bass, inner, harp)) in harmony.into_iter().enumerate() {
        let b = bar as u32 * 12;
        s.note(b, Triangle, bass, 12, 100);
        s.note(b, Bell, inner, 12, 100);
        for (i, key) in harp.into_iter().enumerate() {
            let at = b + i as u32 * 2;
            s.note(at, Pluck, key, 3.min(48 - at), 100);
            if i % 2 == 1 && at < 46 {
                s.note(at, Bell, key + 12, 4.min(48 - at), 100);
            }
        }
    }
    #[rustfmt::skip]
    s.line(0, Triangle, 96, &[
        (0,2),(69,4),(72,2),(76,3),(77,1),
        (74,6),(69,2),(65,4),
        (67,3),(69,1),(70,4),(74,2),(72,2),
        (69,4),(64,2),(65,2),(62,4),
    ]);
    s.note(45, Bell, 86, 3, 100);
    s.finish()
}

// Racer • A minor, 168 bpm. Sixteenth-note engine riff under a clipped
// pulse hook. Drop the engine for a beat before the final sprint.
fn redline() -> Vec<TimedNote> {
    let mut s = Score::new(7 * 16);
    #[rustfmt::skip]
    let hooks: [&[(u8, u32)]; 7] = [
        &[(0,6),(76,2),(79,2),(81,3),(0,1),(76,2)],
        &[(77,3),(76,1),(72,4),(0,2),(69,2),(72,2),(76,2)],
        &[(74,3),(0,1),(74,2),(77,2),(81,3),(79,1),(77,2),(74,2)],
        &[(71,2),(74,2),(79,4),(83,2),(81,2),(79,2),(76,2)],
        &[(0,2),(76,2),(0,2),(76,2),(79,2),(81,3),(0,1),(84,2)],
        &[(83,3),(80,1),(76,2),(71,2),(76,2),(80,2),(0,4)],
        &[(81,2),(76,2),(72,2),(69,2),(72,1),(76,1),(79,1),(81,1),(81,4)],
    ];
    for (bar, root) in [45, 41, 38, 43, 45, 40, 45].into_iter().enumerate() {
        let b = bar as u32 * 16;
        s.line(b, Pulse, 77, hooks[bar]);
        for i in 0..16 {
            let t = b + i;
            if (92..96).contains(&t) || t >= 108 {
                continue;
            }
            let offset = [0, 12, 0, 7, 0, 0, 12, 7][i as usize % 8];
            s.note(t, Triangle, root + offset, 1, 92);
            if i % 2 == 1 {
                s.note(t, Pluck, root + offset + 12, 1, 100);
                s.noise(t, 15500, 31);
            }
            match i {
                0 | 6 | 8 | 10 => {
                    s.note(t, Pluck, 35, 2, 96);
                    s.noise(t, 900, 32);
                }
                4 | 12 => s.noise(t, 5900, 126),
                _ => {}
            }
        }
    }
    for i in 92..96 {
        s.noise(i, 3700 + (i - 92) as u16 * 1800, 65);
    }
    s.noise(108, 12000, 270);
    s.note(108, Triangle, 45, 4, 100);
    s.note(108, Bell, 76, 4, 100);
    s.note(108, Bell, 84, 4, 100);
    s.finish()
}

#[test]
fn scores_fit_the_chip_and_finish_at_ten_seconds() {
    use burrowkit::{Burrowtone, SYNTH_VOICES};
    for song in SONGS.iter() {
        let (sound, mut mixer) = Burrowtone::offline();
        assert!(sound.sequence(&song.notes));
        let end = |n: &TimedNote| n.at_ms + u32::from(n.duration_ms);
        assert_eq!(song.notes.iter().map(end).max(), Some(LENGTH_MS));
        for note in &song.notes {
            let active = song
                .notes
                .iter()
                .filter(|n| n.at_ms <= note.at_ms && end(n) > note.at_ms)
                .count();
            assert!(
                active <= SYNTH_VOICES,
                "{} at {} ms",
                song.title,
                note.at_ms
            );
        }
        let mut peak = 0.0_f32;
        for frame in mixer.by_ref().take(super::export::FRAMES) {
            peak = peak.max(frame.abs());
        }
        assert!((0.1..1.).contains(&peak));
        assert!(mixer.take(4410).all(|x| x == 0.));
    }
}
