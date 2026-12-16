use bevy::{
    camera::{RenderTarget, visibility::RenderLayers},
    image::ImageSampler,
    prelude::*,
    render::render_resource::TextureFormat,
    window::{MonitorSelection, PrimaryWindow, WindowMode},
};

pub const WIDTH: u16 = 320;
pub const HEIGHT: u16 = 240;

/// The camera a game can move around its world. One unit is one console pixel.
#[derive(Component)]
pub struct GameCamera;

#[derive(Component)]
struct Screen;

pub(super) fn install(app: &mut App) {
    app.add_systems(PreStartup, setup)
        .add_systems(Update, fit_screen);
}

fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let mut target = Image::new_target_texture(
        WIDTH.into(),
        HEIGHT.into(),
        TextureFormat::Bgra8UnormSrgb,
        None,
    );
    target.sampler = ImageSampler::nearest();
    let canvas = images.add(target);

    commands.spawn((
        GameCamera,
        Camera2d,
        Msaa::Off,
        Camera {
            order: -1,
            ..default()
        },
        RenderTarget::Image(canvas.clone().into()),
    ));

    // Only the presentation camera sees the canvas, avoiding a feedback loop.
    let output = RenderLayers::layer(1);
    commands.spawn((Screen, Sprite::from_image(canvas), output.clone()));
    commands.spawn((
        Camera2d,
        Msaa::Off,
        output,
        Camera {
            clear_color: ClearColorConfig::Custom(Color::srgb_u8(24, 20, 37)),
            ..default()
        },
    ));
}

fn scale(w: f32, h: f32) -> f32 {
    let fit = (w / f32::from(WIDTH)).min(h / f32::from(HEIGHT));
    if fit >= 1.0 { fit.floor() } else { fit }
}

fn fit_screen(
    keys: Res<ButtonInput<KeyCode>>,
    mut window: Single<&mut Window, With<PrimaryWindow>>,
    mut screen: Single<&mut Transform, With<Screen>>,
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

#[test]
fn fits_physical_pixels() {
    assert_eq!(scale(1920., 1080.), 4.);
    assert_eq!(scale(960., 720.), 3.);
    assert_eq!(scale(160., 180.), 0.5);
    assert_eq!(scale(800., 120.), 0.5);
}
