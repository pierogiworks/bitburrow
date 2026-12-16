//! Native Bitburrow desktop console. The ARM game never sees the desktop display.
mod guest;

use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use burrowkit::{Button, Controllers, HEIGHT, WIDTH};
use font8x8::UnicodeFonts;
use guest::Guest;
use std::ffi::OsString;

#[derive(Resource)]
struct Console {
    game: Vec<OsString>,
    guest: Option<Guest>,
    screen: Handle<Image>,
}

fn main() -> AppExit {
    let mut game: Vec<_> = std::env::args_os().skip(1).collect();
    if game.is_empty() {
        game.push("demo".into());
    }
    if !matches!(game[0].to_str(), Some("demo") if game.len() == 1)
        && !(game[0] == "run" && game.len() >= 2)
    {
        eprintln!("Usage: bitburrow [demo | run PATH_TO_ARM_GAME [ARG ...]]");
        return AppExit::error();
    }
    if let Err(err) = guest::build() {
        eprintln!("{err:#}");
        return AppExit::error();
    }
    burrowkit::desktop("Bitburrow")
        .insert_resource(Console {
            game,
            guest: None,
            screen: default(),
        })
        .add_systems(Startup, setup)
        .add_systems(Update, play)
        .run()
}

// Compose the title at console resolution, centering the logo above the prompt.
fn title(label: &str) -> Vec<u8> {
    let mut pixels =
        image::RgbaImage::from_pixel(WIDTH.into(), HEIGHT.into(), image::Rgba([38, 43, 68, 255]));
    let logo = image::load_from_memory(include_bytes!("../logo.png"))
        .expect("embedded logo")
        .into_rgba8();
    let x = (i64::from(WIDTH) - i64::from(logo.width())) / 2;
    let y = (200 - i64::from(logo.height())) / 2;
    image::imageops::overlay(&mut pixels, &logo, x, y);
    let left = (usize::from(WIDTH) - label.len() * 16) / 2;
    for (i, c) in label.chars().enumerate() {
        for (row, bits) in font8x8::BASIC_FONTS.get(c).unwrap().iter().enumerate() {
            for col in 0..8 {
                if bits & (1 << col) != 0 {
                    for dy in 0..2 {
                        for dx in 0..2 {
                            pixels.put_pixel(
                                (left + i * 16 + col * 2 + dx) as u32,
                                (208 + row * 2 + dy) as u32,
                                image::Rgba([254, 174, 52, 255]),
                            );
                        }
                    }
                }
            }
        }
    }
    for pixel in pixels.pixels_mut() {
        pixel.0.swap(0, 2);
    }
    pixels.into_raw()
}

fn setup(mut commands: Commands, mut console: ResMut<Console>, mut images: ResMut<Assets<Image>>) {
    console.screen = images.add(Image::new(
        Extent3d {
            width: WIDTH.into(),
            height: HEIGHT.into(),
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        title("PRESS START"),
        TextureFormat::Bgra8UnormSrgb,
        RenderAssetUsages::default(),
    ));
    commands.spawn(Sprite::from_image(console.screen.clone()));
    // Let the first frame and audio buffer start before the opening syllable.
    commands.delayed().secs(0.1).queue(|world: &mut World| {
        bitburrow::announce(world.resource());
    });
    if console.game[0] == "demo" {
        println!("Bitburrow — Enter or Start to play, F11 for fullscreen, Esc to go back or quit.");
    } else {
        println!("Bitburrow — F11 for fullscreen, Esc to quit.");
    }
}

// The guest adapter owns X11 keycodes. Native games only see Burrowkit buttons.
fn controls(buttons: &ButtonInput<Button>, keys: &ButtonInput<KeyCode>) -> Vec<u8> {
    use Button::*;
    let mut pressed = Vec::new();
    for (button, code) in [
        (Left, 113),
        (Right, 114),
        (Up, 111),
        (Down, 116),
        (FaceBottom, 52),
        (FaceRight, 53),
        (FaceLeft, 38),
        (FaceTop, 39),
        (Start, 36),
        (Select, 22),
    ] {
        if buttons.pressed(button) || buttons.just_pressed(button) {
            pressed.push(code);
        }
    }
    // Extra keyboard shortcuts supported by existing ARM games.
    use KeyCode::{KeyD, KeyR, KeyW, Space};
    for (key, code) in [(KeyR, 27), (Space, 65), (KeyW, 25), (KeyD, 40)] {
        if keys.pressed(key) || keys.just_pressed(key) {
            pressed.push(code);
        }
    }
    pressed
}

fn play(
    keys: Res<ButtonInput<KeyCode>>,
    controllers: Res<Controllers>,
    mut console: ResMut<Console>,
    mut images: ResMut<Assets<Image>>,
    mut exit: MessageWriter<AppExit>,
) {
    let demo = console.game[0] == "demo";
    if controllers.home_requested() {
        if console.guest.take().is_some() && demo {
            images.get_mut(&console.screen).unwrap().data = Some(title("PRESS START"));
        } else {
            exit.write(AppExit::Success);
        }
        return;
    }
    if console.guest.is_none() {
        if demo && !controllers.shared().just_pressed(Button::Start) {
            return;
        }
        match Guest::launch(&console.game) {
            Ok(guest) => {
                console.guest = Some(guest);
                images.get_mut(&console.screen).unwrap().data = Some(title("LOADING"));
            }
            Err(err) => {
                eprintln!("{err:#}");
                exit.write(AppExit::error());
            }
        }
        return;
    }
    let guest = console.guest.as_mut().unwrap();
    match guest.update(controls(controllers.shared(), &keys)) {
        Ok(guest::Update::Frame(frame)) => {
            images.get_mut(&console.screen).unwrap().data = Some(frame)
        }
        Ok(guest::Update::Starting) => {}
        Ok(guest::Update::Exited(status)) => {
            if !status.success() {
                eprintln!("Game exited with {status}");
            }
            exit.write(AppExit::from_code(status.code().unwrap_or(1) as u8));
        }
        Err(err) => {
            eprintln!("Game display failed: {err:#}");
            exit.write(AppExit::error());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn startup_plays_the_announcement_once() {
        use bevy::time::{TimePlugin, TimeUpdateStrategy};
        use burrowkit::Burrowtone;
        use std::time::Duration;

        let (sound, mut audio) = Burrowtone::offline();
        let mut app = App::new();
        app.add_plugins(TimePlugin)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                150,
            )))
            .insert_resource(sound)
            .init_resource::<Assets<Image>>()
            .insert_resource(Console {
                game: vec!["demo".into()],
                guest: None,
                screen: default(),
            })
            .add_systems(Startup, setup);

        app.update();
        assert_eq!(audio.next(), Some(0.0));
        app.update();
        let (reference, expected) = Burrowtone::offline();
        assert!(bitburrow::announce(&reference));
        let frames = bitburrow::announcement_frames();
        assert!(audio.by_ref().take(frames).eq(expected.take(frames)));

        app.update();
        assert!(audio.take(frames).all(|frame| frame == 0.));
    }

    #[test]
    fn releases_keys_and_preserves_quick_taps() {
        let mut keys = ButtonInput::default();
        keys.press(Button::Right);
        keys.release(Button::Right);
        assert_eq!(controls(&keys, &default()), [114]);
        keys.clear();
        assert!(controls(&keys, &default()).is_empty());
    }

    #[test]
    #[ignore = "builds and runs the Docker image"]
    fn native_display_and_input() -> anyhow::Result<()> {
        use std::time::{Duration, Instant};
        guest::build()?;
        let mut game = Guest::launch(&["demo".into()])?;
        let mut keys = ButtonInput::default();
        let mut wait_for = |x: usize, pressed: Vec<u8>| -> anyhow::Result<()> {
            let start = Instant::now();
            loop {
                if let guest::Update::Frame(frame) = game.update(pressed.clone())? {
                    let index = (144 * WIDTH as usize + x) * 4;
                    // The pink pixel at the mole's nose moves with the player.
                    if frame[index..index + 4] == [122, 117, 246, 255] {
                        return Ok(());
                    }
                }
                anyhow::ensure!(
                    start.elapsed() < Duration::from_secs(12),
                    "Missing player at {x}"
                );
                std::thread::sleep(Duration::from_millis(16));
            }
        };
        wait_for(48, vec![])?;
        keys.press(Button::Right);
        wait_for(64, controls(&keys, &default()))?;
        let mut reset = ButtonInput::default();
        reset.press(KeyCode::KeyR);
        wait_for(48, controls(&default(), &reset))
    }
}
