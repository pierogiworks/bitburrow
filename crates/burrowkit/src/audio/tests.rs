use super::*;

fn render(start: impl FnOnce(&Burrowtone), frames: usize) -> Vec<f32> {
    let (sound, chip) = channel();
    start(&sound);
    chip.decoder().take(frames).collect()
}

const TENTH: usize = SAMPLE_RATE as usize / 10;

#[test]
fn mixes_independent_voices_and_returns_to_silence() {
    let melody = |sound: &Burrowtone| sound.melody(&[(0, 0), (440, 200), (0, 100)]);
    let solo = render(melody, 3 * TENTH);
    let mixed = render(
        |sound| {
            melody(sound);
            sound.impact();
        },
        solo.len(),
    );
    assert_ne!(solo[..TENTH], mixed[..TENTH]);
    assert_eq!(solo[TENTH..], mixed[TENTH..]);
    assert!(solo.iter().any(|x| x.abs() > 0.1));
    assert!(solo[2 * TENTH..].iter().all(|x| *x == 0.));
}

#[test]
fn instruments_have_distinct_output_and_end_on_time() {
    use Instrument::*;
    let sounds = [Pulse, Triangle, Pluck, Bell, Noise].map(|instrument| {
        render(
            |s| {
                assert!(s.note(instrument, 440, 100, Priority::Normal));
            },
            TENTH + 1,
        )
    });
    for (i, wave) in sounds.iter().enumerate() {
        assert!(wave.iter().any(|x| x.abs() > 0.05));
        assert_eq!(wave[TENTH], 0.);
        assert!(!sounds[..i].contains(wave));
    }
}

#[test]
fn impact_steals_footstep_and_rejects_a_later_footstep() {
    let chord = |sound: &Burrowtone| {
        for hz in [131, 196, 262, 330, 392] {
            sound.note(Instrument::Triangle, hz, 300, Priority::Normal);
        }
    };
    let full = render(
        |sound| {
            chord(sound);
            sound.note(Instrument::Noise, 700, 60, Priority::Low);
            sound.impact();
            sound.note(Instrument::Noise, 700, 60, Priority::Low);
        },
        TENTH,
    );
    let clean = render(
        |sound| {
            chord(sound);
            sound.impact();
        },
        TENTH,
    );
    assert_eq!(full, clean);
    assert_ne!(full, render(chord, TENTH));
}

#[test]
fn sample_bank_steals_oldest_peer_and_releases_slots() {
    let (sound, chip) = channel();
    let mut mixer = chip.decoder();
    for pcm in [&[16384, 1], &[8192, 2], &[4096, 3]] {
        assert!(sound.sample(Sample::new(pcm).unwrap(), Priority::High));
    }
    sound.sample(Sample::new(&[i16::MIN]).unwrap(), Priority::Low);
    assert_eq!(mixer.next(), Some(0.375 * 0.12));
    assert_eq!(mixer.next(), Some(5. / 32768. * 0.12));
    sound.sample(Sample::new(&[i16::MIN]).unwrap(), Priority::Low);
    assert_eq!(mixer.next(), Some(-0.12));
    assert_eq!(mixer.next(), Some(0.));
}

#[test]
fn all_eight_voices_fit_and_stop_together() {
    let (sound, chip) = channel();
    let mut mixer = chip.decoder();
    for _ in 0..SYNTH_VOICES {
        assert!(sound.note(Instrument::Pulse, 220, 100, Priority::Normal));
    }
    for _ in 0..SAMPLE_VOICES {
        assert!(sound.sample(Sample::new(&[i16::MIN; TENTH]).unwrap(), Priority::Normal));
    }
    let window = SAMPLE_RATE as usize / 60;
    let frames = mixer.by_ref().take(window).collect::<Vec<_>>();
    assert!(frames.contains(&-0.96));
    assert!(frames.iter().all(|x| x.abs() < 1.));
    assert_eq!(sound.levels(), [15; VOICES]);
    assert!(sound.stop_all());
    assert!(mixer.take(window).all(|x| x == 0.));
    assert_eq!(sound.levels(), [0; VOICES]);
}

#[test]
fn replacing_or_stopping_a_score_leaves_other_notes_alone() {
    let (sound, chip) = channel();
    let mut mixer = chip.decoder();
    sound.note(Instrument::Triangle, 220, 300, Priority::Normal);
    sound.melody(&[(440, 100), (660, 200)]);
    mixer.by_ref().take(TENTH).for_each(drop);
    sound.melody(&[(880, 200)]);
    mixer.by_ref().take(TENTH).for_each(drop);
    assert_eq!(sound.levels().iter().filter(|v| **v != 0).count(), 2);
    sound.melody(&[]);
    let last = mixer.take(TENTH).collect::<Vec<_>>();
    let expected = render(
        |s| {
            s.note(Instrument::Triangle, 220, 300, Priority::Normal);
        },
        3 * TENTH,
    );
    assert_eq!(last, expected[2 * TENTH..]);
}

#[test]
fn validates_cues_and_bounds_pending_work() {
    let (sound, _chip) = channel();
    assert!(Sample::new(&[]).is_none());
    assert!(Sample::new(&[0; SAMPLE_RATE as usize]).is_some());
    assert!(Sample::new(&[0; SAMPLE_RATE as usize + 1]).is_none());
    for (hz, ms) in [(0, 50), (22050, 50), (440, 0)] {
        assert!(!sound.note(Instrument::Bell, hz, ms, Priority::Normal));
    }
    for _ in 0..QUEUE_SIZE {
        assert!(sound.note(Instrument::Pulse, 440, 100, Priority::Low));
    }
    assert!(!sound.note(Instrument::Pulse, 440, 100, Priority::Low));
}

#[test]
fn sequence_matches_individual_notes_on_the_audio_clock() {
    const FIRST: TimedNote = TimedNote {
        at_ms: 0,
        instrument: Instrument::Triangle,
        hz: 220,
        duration_ms: 100,
    };
    const SECOND: TimedNote = TimedNote {
        at_ms: 37,
        instrument: Instrument::Bell,
        hz: 660,
        duration_ms: 50,
    };
    let (s, mut mixer) = Burrowtone::offline();
    assert!(!s.sequence(&[SECOND, FIRST]));
    assert!(!s.sequence(&[TimedNote { hz: 0, ..FIRST }]));
    assert!(s.sequence(&[FIRST, SECOND]));
    let (manual, mut reference) = Burrowtone::offline();
    manual.note(Instrument::Triangle, 220, 100, Priority::Normal);
    for frame in 0..TENTH {
        if frame == 37 * SAMPLE_RATE as usize / 1000 {
            manual.note(Instrument::Bell, 660, 50, Priority::Normal);
        }
        assert_eq!(mixer.next(), reference.next());
    }
    assert!(s.sequence(&[FIRST, SECOND]));
    assert!(mixer.by_ref().take(100).any(|x| x != 0.));
    assert!(s.stop_all());
    assert!(mixer.take(TENTH).all(|x| x == 0.));
}

#[test]
fn sample_chain_uses_one_voice_and_has_no_gaps() {
    static CLIPS: [Sample; 3] = [
        Sample(&[4096, 8192]),
        Sample(&[12288]),
        Sample(&[16384, 20480]),
    ];
    let (sound, mut mixer) = Burrowtone::offline();
    assert!(!sound.sample_chain(&[], Priority::High));
    assert!(sound.sample_chain(&CLIPS, Priority::High));
    assert!(sound.sample(Sample(&[4096; 5]), Priority::Normal));
    for sum in [2, 3, 4, 5, 6, 0] {
        assert_eq!(mixer.next(), Some(sum as f32 / 8. * 0.12));
    }
    assert!(sound.sample_chain(&CLIPS, Priority::High));
    assert_ne!(mixer.next(), Some(0.));
    assert!(sound.stop_all());
    assert!(mixer.take(6).all(|x| x == 0.));
}
