//! Native Burrowtone listening room. No guest, gamepad, or Docker required.
mod common;
#[path = "soundcard/export.rs"]
mod export;
#[path = "soundcard/songs.rs"]
mod songs;
#[path = "soundcard/voice.rs"]
mod voice;

use songs::SONGS;
use voice::LINES;

use bevy::prelude::*;
use burrowkit::{
    Burrowtone, Button, Controllers, Instrument, Priority, SAMPLE_RATE, SAMPLE_VOICES,
    SYNTH_VOICES, Sample,
};
use common::*;
use std::{f32::consts::TAU, sync::LazyLock};

const BANK: [(Instrument, &str); 5] = [
    (Instrument::Bell, "BELL"),
    (Instrument::Triangle, "TRIANGLE"),
    (Instrument::Pulse, "PULSE"),
    (Instrument::Pluck, "PLUCK"),
    (Instrument::Noise, "NOISE"),
];
const SCALE: [(&str, u16); 8] = [
    ("C4", 262),
    ("D4", 294),
    ("E4", 330),
    ("F4", 349),
    ("G4", 392),
    ("A4", 440),
    ("B4", 494),
    ("C5", 523),
];
const STING: &[(u16, u16)] = &[
    (392, 90),
    (523, 150),
    (0, 35),
    (659, 90),
    (587, 95),
    (784, 420),
];

// Two original mono clips made once on the game thread. An embedded game
// asset can supply the same signed PCM frames directly.
static DRUM: LazyLock<Vec<i16>> = LazyLock::new(|| {
    clip(|t| (TAU * (58. * t + 6. * (1. - (-32. * t).exp()))).sin() * (-6. * t).exp())
});
static CHIRP: LazyLock<Vec<i16>> = LazyLock::new(|| {
    clip(|t| (TAU * (520. + 340. * t) * t).sin() * (TAU * 2. * t).sin().powi(2) * (1. - t))
});

fn clip(wave: impl Fn(f32) -> f32) -> Vec<i16> {
    (0..SAMPLE_RATE)
        .map(|i| {
            let t = i as f32 / SAMPLE_RATE as f32;
            (wave(t) * 30000.) as i16
        })
        .collect()
}

#[derive(Resource, Default, PartialEq, Clone, Copy)]
struct Selection {
    item: usize,
    pitch: usize,
}

fn main() -> AppExit {
    let mut args = std::env::args_os().skip(1);
    if args.next().as_deref() == Some(std::ffi::OsStr::new("--export")) {
        let dir = args.next().unwrap_or_else(|| "music".into());
        return match export::export(std::path::Path::new(&dir)) {
            Ok(()) => AppExit::Success,
            Err(error) => {
                eprintln!("Could not export Burrowtone previews: {error}");
                AppExit::error()
            }
        };
    }
    burrowkit::desktop("Bitburrow • Burrowtone")
        .init_resource::<Selection>()
        .add_systems(Startup, setup)
        .add_systems(Update, (listen, draw).chain())
        .run()
}

fn listen(
    input: Res<Controllers>,
    keys: Res<ButtonInput<KeyCode>>,
    mut selection: ResMut<Selection>,
    sound: Res<Burrowtone>,
    mut exit: MessageWriter<AppExit>,
) {
    if input.home_requested() {
        exit.write(AppExit::Success);
        return;
    }
    let pressed = |button| input.shared().just_pressed(button);
    if pressed(Button::Select) {
        sound.stop_all();
        return;
    }
    // The D-pad reaches every sound. Number keys are desktop shortcuts.
    let first_line = BANK.len() + SONGS.len();
    let announcer = first_line + LINES.len();
    let items = announcer + 1;
    if pressed(Button::Left) {
        selection.item = (selection.item + items - 1) % items;
    }
    if pressed(Button::Right) {
        selection.item = (selection.item + 1) % items;
    }
    let shortcut = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
        KeyCode::Digit7,
    ]
    .iter()
    .position(|&key| keys.just_pressed(key));
    if let Some(index) = shortcut {
        selection.item = BANK.len() + index;
    }
    if let Some(&(instrument, _)) = BANK.get(selection.item) {
        if pressed(Button::Up) {
            selection.pitch = (selection.pitch + 1) % SCALE.len();
        }
        if pressed(Button::Down) {
            selection.pitch = (selection.pitch + SCALE.len() - 1) % SCALE.len();
        }
        if pressed(Button::FaceBottom) {
            sound.note(instrument, SCALE[selection.pitch].1, 600, Priority::Normal);
        }
    } else if shortcut.is_some() || pressed(Button::FaceBottom) {
        if let Some(song) = SONGS.get(selection.item - BANK.len()) {
            sound.stop_all();
            sound.sequence(&song.notes);
        } else if selection.item == announcer {
            bitburrow::announce(&sound);
        } else {
            LINES[selection.item - first_line].play(&sound);
        }
    }
    if pressed(Button::FaceTop) {
        sound.melody_on(Instrument::Bell, STING);
    }
    if pressed(Button::FaceLeft) {
        sound.sample(Sample::new(&DRUM).unwrap(), Priority::Normal);
    }
    if pressed(Button::Start) {
        sound.stop_all();
        for hz in [131, 196, 262, 330, 392] {
            sound.note(Instrument::Triangle, hz, 1200, Priority::Normal);
        }
        // An impact can displace this sixth voice without cutting the chord.
        sound.note(Instrument::Pluck, 494, 1200, Priority::Low);
        for pcm in [&DRUM, &CHIRP] {
            sound.sample(Sample::new(pcm).unwrap(), Priority::Normal);
        }
    }
    if pressed(Button::FaceRight) {
        sound.impact();
    }
}

fn setup(commands: Commands, images: ResMut<Assets<Image>>) {
    let mut base = background("BURROWTONE");
    rect(&mut base, 12, 92, 130, 89, INK);
    rect(&mut base, 150, 92, 158, 89, INK);
    text(&mut base, 207, 102, "SYNTH", ORANGE);
    text(&mut base, 283, 102, "PCM", BLUE);
    rect(&mut base, 0, 190, 320, 50, INK);
    text(
        &mut base,
        160,
        196,
        "Z PLAY   X HIT   A DRUM   S STING",
        GOLD,
    );
    text(
        &mut base,
        160,
        211,
        "ENTER ALL   BACKSPACE STOP   F11 FULL",
        CREAM,
    );
    text(
        &mut base,
        160,
        226,
        "1-3 SONGS 4-6 PIP 7 ANNOUNCER ESC EXIT",
        BLUE,
    );
    show(commands, images, base);
}

type Meters = [u8; SYNTH_VOICES + SAMPLE_VOICES];

fn draw(
    selection: Res<Selection>,
    sound: Res<Burrowtone>,
    panel: Res<Panel>,
    mut images: ResMut<Assets<Image>>,
    mut last: Local<Option<(Selection, Meters)>>,
) {
    let levels = sound.levels();
    let state = (*selection, levels);
    if *last == Some(state) {
        return;
    }
    *last = Some(state);
    let mut frame = panel.base.clone();
    if let Some(&(_, name)) = BANK.get(selection.item) {
        text(&mut frame, 77, 102, "INSTRUMENT", CREAM);
        text(&mut frame, 77, 119, &format!("< {name:^8} >"), GOLD);
        text(&mut frame, 77, 143, "PITCH  UP/DN", CREAM);
        let (pitch, hz) = SCALE[selection.pitch];
        text(&mut frame, 77, 160, &format!("{pitch}  {hz} HZ"), GOLD);
    } else if let Some(song) = SONGS.get(selection.item - BANK.len()) {
        let index = selection.item - BANK.len();
        text(
            &mut frame,
            77,
            102,
            &format!("< SONG 0{} >", index + 1),
            CREAM,
        );
        text(&mut frame, 77, 119, &song.title.to_uppercase(), GOLD);
        text(&mut frame, 77, 143, song.genre, BLUE);
        text(&mut frame, 77, 160, "10 SECONDS", CREAM);
    } else if selection.item == BANK.len() + SONGS.len() + LINES.len() {
        text(&mut frame, 77, 102, "< ANNOUNCER >", CREAM);
        text(&mut frame, 77, 123, "BITBURROW,", GOLD);
        text(&mut frame, 77, 140, "VIRTUAL", BLUE);
        text(&mut frame, 77, 154, "CONSOLE", BLUE);
    } else {
        let index = selection.item - BANK.len() - SONGS.len();
        text(
            &mut frame,
            77,
            98,
            &format!("< PIP 0{} >", index + 1),
            CREAM,
        );
        let level = levels[SYNTH_VOICES..].iter().copied().max().unwrap();
        portrait(&mut frame, level);
        text(&mut frame, 77, 165, LINES[index].caption, GOLD);
    }
    for (i, level) in levels.into_iter().enumerate() {
        let pcm = i >= SYNTH_VOICES;
        let x = 162 + 18 * i as u32 + if pcm { 5 } else { 0 };
        let color = if pcm { BLUE } else { ORANGE };
        for bar in 0..15 {
            let fill = if bar >= level {
                STEEL
            } else if bar >= 13 {
                GOLD
            } else {
                color
            };
            rect(&mut frame, x - 6, 158 - 3 * u32::from(bar), 13, 2, fill);
        }
        text(&mut frame, x, 166, &(i + 1).to_string(), CREAM);
    }
    images.get_mut(&panel.handle).unwrap().data = Some(frame.into_raw());
}

// Pip's mouth follows the sample meters, including the breaks between syllables.
fn portrait(frame: &mut image::RgbaImage, level: u8) {
    let sprite = [
        "  ooo     ooo  ",
        " ogggooooogggo ",
        " oggoooooooggo ",
        "  oooogggoooo  ",
        " ooooooooooooo ",
        " oo##ooooo##oo ",
        " oo##ccccc##oo ",
        " ooccc###cccoo ",
        " occcc###cccco ",
        "  ccccc#ccccc  ",
        "   ccccccccc   ",
        "    ccccccc    ",
    ];
    for (row, pixels) in sprite.iter().enumerate() {
        for (col, pixel) in pixels.bytes().enumerate() {
            let paint = match pixel {
                b'o' => ORANGE,
                b'g' => GOLD,
                b'c' => CREAM,
                b'#' => INK,
                _ => continue,
            };
            rect(
                frame,
                47 + col as u32 * 4,
                111 + row as u32 * 4,
                4,
                4,
                paint,
            );
        }
    }
    let height = 2 + u32::from(level) / 2;
    rect(frame, 71, 149, 12, height, INK);
    if height > 5 {
        rect(frame, 73, 149 + height - 3, 8, 3, ORANGE);
    }
}
