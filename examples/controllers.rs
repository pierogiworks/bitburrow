//! A native two-player controller and sound check. No guest, Docker, or game logic.
mod common;
use bevy::prelude::*;
use burrowkit::{Burrowtone, Button, Controllers, Player, Slot};
use common::*;

fn main() -> AppExit {
    burrowkit::desktop("Bitburrow • Controller check")
        .add_systems(Startup, setup)
        .add_systems(Update, (listen, update_screen))
        .run()
}

fn listen(input: Res<Controllers>, sound: Res<Burrowtone>, mut exit: MessageWriter<AppExit>) {
    if input.home_requested() {
        exit.write(AppExit::Success);
    }
    if input.needs_reconnect() {
        return;
    }
    for player in [Player::One, Player::Two] {
        let pad = input.buttons(player);
        if pad.just_pressed(Button::FaceBottom) {
            sound.melody(&[(392, 80), (494, 80), (587, 80), (784, 180)]);
        }
        if pad.just_pressed(Button::FaceRight) {
            sound.impact();
        }
    }
}

fn setup(commands: Commands, images: ResMut<Assets<Image>>) {
    let mut base = background("BURROWKIT PAD TEST");
    rect(&mut base, 0, 201, 320, 39, INK);
    text(&mut base, 160, 209, "BOTTOM  MELODY    RIGHT  IMPACT", GOLD);
    text(&mut base, 160, 224, "F11  FULLSCREEN     ESC  EXIT", CREAM);
    show(commands, images, base);
}

type PanelState = [(Slot, Vec<Button>); 2];

fn update_screen(
    panel: Res<Panel>,
    input: Res<Controllers>,
    mut images: ResMut<Assets<Image>>,
    mut last: Local<Option<PanelState>>,
) {
    let state = [Player::One, Player::Two].map(|player| {
        let pad = input.buttons(player);
        (
            input.slot(player),
            pad.get_pressed().copied().collect::<Vec<_>>(),
        )
    });
    if last.as_ref() == Some(&state) {
        return;
    }
    let mut frame = panel.base.clone();
    for (i, (status, buttons)) in state.iter().enumerate() {
        let cx = 83 + 154 * i as u32;
        let color = [ORANGE, BLUE][i];
        let label = match status {
            Slot::Open => "OPEN",
            Slot::Joined => "READY",
            Slot::Disconnected => "REJOIN",
        };
        text(&mut frame, cx, 93, &format!("P{}  {label}", i + 1), color);
        // Stepped housing and recessed button wells.
        for (y, c) in [(114, INK), (110, STEEL)] {
            rect(&mut frame, cx - 60, y, 120, 52, c);
            rect(&mut frame, cx - 66, y + 6, 132, 40, c);
        }
        for (button, dx, dy) in [
            (Button::Up, 0, -10),
            (Button::Down, 0, 10),
            (Button::Left, -10, 0),
            (Button::Right, 10, 0),
        ] {
            let x = (cx as i32 - 41 + dx) as u32;
            let y = (136 + dy) as u32;
            rect(&mut frame, x - 6, y - 6, 12, 12, INK);
            rect(
                &mut frame,
                x - 4,
                y - 4,
                8,
                8,
                if buttons.contains(&button) {
                    color
                } else {
                    NAVY
                },
            );
        }
        for (button, dx, dy) in [
            (Button::FaceLeft, 26, 0),
            (Button::FaceTop, 39, -13),
            (Button::FaceRight, 52, 0),
            (Button::FaceBottom, 39, 13),
        ] {
            let x = cx + dx;
            let y = (136 + dy) as u32;
            let pressed = buttons.contains(&button);
            for row in 0..=12 {
                let edge = [4, 2, 1, 1, 0, 0, 0, 0, 0, 1, 1, 2, 4][row as usize];
                rect(
                    &mut frame,
                    x - 6 + edge,
                    y - 6 + row,
                    13 - 2 * edge,
                    1,
                    if pressed { GOLD } else { INK },
                );
            }
            rect(
                &mut frame,
                x - 2,
                y - 2,
                5,
                5,
                if pressed { CREAM } else { color },
            );
        }
        for (x, b) in [(cx - 13, Button::Select), (cx + 2, Button::Start)] {
            rect(
                &mut frame,
                x,
                140,
                11,
                5,
                if buttons.contains(&b) { GOLD } else { INK },
            );
        }
    }
    text(
        &mut frame,
        160,
        180,
        if input.needs_reconnect() {
            "PAUSED  PRESS START TO REJOIN"
        } else if state.iter().any(|(slot, _)| *slot == Slot::Open) {
            "JOIN  START / ENTER / P"
        } else {
            "BOTH PLAYERS CONNECTED"
        },
        CREAM,
    );
    images.get_mut(&panel.handle).unwrap().data = Some(frame.into_raw());
    *last = Some(state);
}
