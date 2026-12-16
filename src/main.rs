//! Native Bitburrow desktop console. The ARM game never sees the desktop display.
mod guest;

use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    window::{MonitorSelection, WindowMode},
};
use font8x8::UnicodeFonts;
use guest::{Guest, HEIGHT, WIDTH};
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
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(bevy::log::LogPlugin {
                    level: bevy::log::Level::ERROR,
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Bitburrow".into(),
                        resolution: (960, 720).into(),
                        ..default()
                    }),
                    ..default()
                })
                .set(ImagePlugin::default_nearest()),
        )
        .insert_resource(ClearColor(Color::srgb_u8(24, 20, 37)))
        .insert_resource(Console {
            game,
            guest: None,
            screen: default(),
        })
        .add_systems(Startup, setup)
        .add_systems(Update, (fit_screen, play).chain())
        .run()
}

// Compose the title at console resolution, including the original 288 × 192 mark.
fn title(label: &str) -> Vec<u8> {
    let mut pixels =
        image::RgbaImage::from_pixel(WIDTH.into(), HEIGHT.into(), image::Rgba([38, 43, 68, 255]));
    let logo = image::load_from_memory(include_bytes!("../logo.png"))
        .expect("embedded logo")
        .into_rgba8();
    image::imageops::overlay(&mut pixels, &logo, 16, 4);
    let left = (320 - label.len() * 16) / 2;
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
    commands.spawn((Camera2d, Msaa::Off));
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
    if console.game[0] == "demo" {
        println!("Bitburrow — Enter or Start to play, F11 for fullscreen, Esc to go back or quit.");
    } else {
        println!("Bitburrow — F11 for fullscreen, Esc to quit.");
    }
}

fn scale(w: f32, h: f32) -> f32 {
    let fit = (w / f32::from(WIDTH)).min(h / f32::from(HEIGHT));
    if fit >= 1.0 { fit.floor() } else { fit }
}

fn fit_screen(
    keys: Res<ButtonInput<KeyCode>>,
    mut window: Single<&mut Window>,
    mut screen: Single<&mut Transform, With<Sprite>>,
) {
    if keys.just_pressed(KeyCode::F11) {
        window.mode = match window.mode {
            WindowMode::Windowed => WindowMode::BorderlessFullscreen(MonitorSelection::Current),
            _ => WindowMode::Windowed,
        };
    }
    let zoom = scale(
        window.physical_width() as f32,
        window.physical_height() as f32,
    );
    screen.scale = Vec3::splat(zoom / window.scale_factor());
}

// Xvfb uses the standard evdev X11 keycodes. Merge keyboard and pad so a
// release from one source cannot cancel a button still held on the other.
fn controls(keys: &ButtonInput<KeyCode>, pad: Option<&Gamepad>) -> Vec<u8> {
    use GamepadButton::*;
    use KeyCode::*;
    let mut pressed = Vec::new();
    for (key, button, code) in [
        (ArrowLeft, DPadLeft, 113),
        (ArrowRight, DPadRight, 114),
        (ArrowUp, DPadUp, 111),
        (ArrowDown, DPadDown, 116),
        (KeyZ, South, 52),
        (KeyX, East, 53),
        (KeyA, West, 38),
        (KeyS, North, 39),
        (Enter, Start, 36),
        (Backspace, GamepadButton::Select, 22),
    ] {
        if keys.pressed(key)
            || keys.just_pressed(key)
            || pad.is_some_and(|p| p.pressed(button) || p.just_pressed(button))
        {
            pressed.push(code);
        }
    }
    for (key, code) in [(KeyR, 27), (Space, 65), (KeyW, 25), (KeyD, 40)] {
        if keys.pressed(key) || keys.just_pressed(key) {
            pressed.push(code);
        }
    }
    pressed
}

fn play(
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<&Gamepad>,
    mut console: ResMut<Console>,
    mut images: ResMut<Assets<Image>>,
    mut exit: MessageWriter<AppExit>,
) {
    // Some keyboards advertise an idle gamepad. Use a pad with active buttons.
    let pad = pads
        .iter()
        .find(|p| p.get_pressed().next().is_some() || p.get_just_pressed().next().is_some());
    let demo = console.game[0] == "demo";
    let back = keys.just_pressed(KeyCode::Escape)
        || pad.is_some_and(|p| {
            p.pressed(GamepadButton::Select) && p.just_pressed(GamepadButton::Start)
        });
    if back {
        if console.guest.take().is_some() && demo {
            images.get_mut(&console.screen).unwrap().data = Some(title("PRESS START"));
        } else {
            exit.write(AppExit::Success);
        }
        return;
    }
    if console.guest.is_none() {
        let start = keys.just_pressed(KeyCode::Enter)
            || pad.is_some_and(|p| p.just_pressed(GamepadButton::Start));
        if demo && !start {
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
    match guest.update(controls(&keys, pad)) {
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
    fn fits_physical_pixels() {
        assert_eq!(scale(1920., 1080.), 4.);
        assert_eq!(scale(960., 720.), 3.);
        assert_eq!(scale(160., 180.), 0.5);
    }

    #[test]
    fn releases_keys_and_preserves_quick_taps() {
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::ArrowRight);
        keys.release(KeyCode::ArrowRight);
        assert_eq!(controls(&keys, None), [114]);
        keys.clear();
        assert!(controls(&keys, None).is_empty());
    }

    #[test]
    #[ignore = "builds and runs the Docker image"]
    fn native_display_and_input() -> anyhow::Result<()> {
        use std::time::{Duration, Instant};
        guest::build()?;
        let mut game = Guest::launch(&["demo".into()])?;
        let mut keys = ButtonInput::default();
        let mut wait_for = |x: usize, keys: &ButtonInput<KeyCode>| -> anyhow::Result<()> {
            let start = Instant::now();
            loop {
                if let guest::Update::Frame(frame) = game.update(controls(keys, None))? {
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
        wait_for(48, &keys)?;
        keys.press(KeyCode::ArrowRight);
        wait_for(64, &keys)?;
        keys.release(KeyCode::ArrowRight);
        keys.clear();
        keys.press(KeyCode::KeyR);
        wait_for(48, &keys)
    }
}
