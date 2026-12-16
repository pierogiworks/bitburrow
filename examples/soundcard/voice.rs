//! Pip's synthesized reactions. Prepare the samples outside the audio callback.
use burrowkit::{Burrowtone, Priority, SAMPLE_RATE, Sample};
use std::{
    f32::consts::{PI, TAU},
    sync::LazyLock,
};

pub struct Line {
    pub caption: &'static str,
    pub filename: &'static str,
    pub pcm: Vec<i16>,
}

impl Line {
    pub fn play(&'static self, sound: &Burrowtone) -> bool {
        sound.sample(Sample::new(&self.pcm).unwrap(), Priority::High)
    }
}

// First three formant frequencies in Hz for the same small character.
type Vowel = [f32; 3];
const AH: Vowel = [940., 1550., 3150.];
const EE: Vowel = [360., 2790., 3480.];
const UH: Vowel = [750., 1430., 3100.];
const OH: Vowel = [590., 1040., 3020.];
const OO: Vowel = [380., 850., 2890.];

// Time in milliseconds, pitch in Hz, vowel, voiced level, breath level.
type Point = (u32, f32, Vowel, f32, f32);

#[rustfmt::skip]
pub static LINES: LazyLock<[Line; 3]> = LazyLock::new(|| [
    Line {
        caption: "HIYA!",
        filename: "pip-hiya.wav",
        // A breathy H, sweeping from "ah" through "ee" into a short "ya".
        pcm: speak(&[
            (0,   295., AH, 0.00, 0.00),
            (45,  306., AH, 0.00, 0.55),
            (89,  325., AH, 0.85, 0.15),
            (156, 378., AH, 1.00, 0.02),
            (239, 415., EE, 0.75, 0.01),
            (291, 395., EE, 0.35, 0.01),
            (342, 423., EE, 0.60, 0.01),
            (416, 462., AH, 1.00, 0.02),
            (535, 340., UH, 0.80, 0.03),
            (608, 298., UH, 0.00, 0.00),
        ]),
    },
    Line {
        caption: "UH-OH...",
        filename: "pip-uh-oh.wav",
        // A startled pickup, a glottal stop, then a long falling "oh".
        pcm: speak(&[
            (0,   325., UH, 0.00, 0.00),
            (24,  371., UH, 0.85, 0.02),
            (125, 412., UH, 0.95, 0.02),
            (185, 380., UH, 0.00, 0.00),
            (292, 315., OH, 0.00, 0.00),
            (318, 329., OH, 0.95, 0.02),
            (411, 288., OH, 1.00, 0.01),
            (604, 220., OH, 0.80, 0.02),
            (741, 202., OO, 0.55, 0.04),
            (819, 190., OO, 0.00, 0.00),
        ]),
    },
    Line {
        caption: "WOO-HOO!",
        filename: "pip-woo-hoo.wav",
        // Rounded lips, a little scoop, then an airy leap into a cheer.
        pcm: speak(&[
            (0,   250., OO, 0.00, 0.00),
            (56,  283., OO, 0.62, 0.02),
            (154, 333., OO, 1.00, 0.02),
            (252, 303., OO, 0.78, 0.02),
            (310, 280., OO, 0.00, 0.11),
            (373, 395., OO, 0.00, 0.68),
            (431, 463., OO, 0.82, 0.18),
            (541, 535., OO, 1.00, 0.02),
            (688, 509., OO, 0.97, 0.01),
            (816, 401., OO, 0.72, 0.02),
            (906, 359., OO, 0.00, 0.00),
        ]),
    },
]);

fn speak(points: &[Point]) -> Vec<i16> {
    let rate = SAMPLE_RATE as f32;
    let mut phase = 0.0;
    let mut seed = 417_u32;
    let mut memory = [[0.; 2]; 3];
    let mut waves = Vec::new();
    let mut peak = 0.0_f32;
    let mut dc = 0.;
    // Wider, softer resonances at higher frequencies.
    let radii = [145., 195., 280.].map(|width| (-PI * width / rate).exp());
    for pair in points.windows(2) {
        let (start, pitch, vowel, level, breath) = pair[0];
        let (end, next_pitch, next_vowel, next_level, next_breath) = pair[1];
        let begin = start * SAMPLE_RATE / 1000;
        let finish = end * SAMPLE_RATE / 1000;
        for i in begin..finish {
            let t = (i - begin) as f32 / (finish - begin) as f32;
            let blend = |a: f32, b: f32| a + (b - a) * t;
            let step = blend(pitch, next_pitch) / rate;
            phase += step;
            let pulse = phase.floor();
            phase -= pulse;

            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let air = seed as i32 as f32 / i32::MAX as f32;
            let source =
                (pulse - step) * blend(level, next_level) + air * 0.15 * blend(breath, next_breath);
            let mut value = 0.;
            for j in 0..3 {
                let angle = TAU * blend(vowel[j], next_vowel[j]) / rate;
                let r = radii[j];
                let [prev, older] = memory[j];
                let y = source * angle.sin() + r * (2. * angle.cos() * prev - r * older);
                memory[j] = [y, prev];
                value += y * [1., 0.62, 0.26][j];
            }
            // Gently compress the peaks for playback over music, then
            // remove any DC offset remaining after the nonlinear stage.
            let value = (value * 1.35).tanh();
            dc += 0.006 * (value - dc);
            // Gate the resonator tails in pauses and at the final boundary.
            let envelope = (4. * blend(level + breath, next_level + next_breath)).min(1.);
            let value = (value - dc) * envelope;
            peak = peak.max(value.abs());
            waves.push(value);
        }
    }
    waves
        .into_iter()
        .map(|v| (v * 31000. / peak).round() as i16)
        .collect()
}

#[test]
fn each_line_fits_one_sample_voice_and_leaves_the_song_running() {
    for line in LINES.iter() {
        assert!((1..=SAMPLE_RATE as usize).contains(&line.pcm.len()));
        assert_eq!(line.pcm.first(), Some(&0));
        assert_eq!(line.pcm.last(), Some(&0));

        let (solo, reference) = Burrowtone::offline();
        let (mixed, playback) = Burrowtone::offline();
        let score = &super::songs::SONGS[0].notes;
        assert!(solo.sequence(score));
        assert!(mixed.sequence(score));
        assert!(line.play(&mixed));
        let mut peak = 0.0_f32;
        for (i, (song, output)) in reference
            .zip(playback)
            .take(SAMPLE_RATE as usize)
            .enumerate()
        {
            assert!(output.abs() < 1.);
            if i < line.pcm.len() {
                peak = peak.max((song - output).abs());
            } else {
                assert_eq!(song, output);
            }
        }
        assert!(peak > 0.1);
    }
}
