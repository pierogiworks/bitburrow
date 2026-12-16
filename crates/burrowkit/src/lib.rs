//! Shared display, two-player input, and sound for Bitburrow games.
mod audio;
mod display;
mod input;

use bevy::prelude::*;

pub use audio::{
    Burrowtone, Instrument, Priority, SAMPLE_RATE, SAMPLE_VOICES, SYNTH_VOICES, Sample, TimedNote,
};
pub use display::{GameCamera, HEIGHT, WIDTH};
pub use input::{Button, Controllers, Player, Slot};

/// Add after Bevy's DefaultPlugins. Games own the ordinary layer-zero world.
pub struct BurrowkitPlugin;

impl Plugin for BurrowkitPlugin {
    fn build(&self, app: &mut App) {
        display::install(app);
        input::install(app);
        audio::install(app);
    }
}

/// A desktop app with the same settings as the native console.
pub fn desktop(title: &str) -> App {
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: title.into(),
                    resolution: (u32::from(WIDTH) * 3, u32::from(HEIGHT) * 3).into(),
                    ..default()
                }),
                ..default()
            })
            .set(ImagePlugin::default_nearest())
            .set(bevy::log::LogPlugin {
                level: bevy::log::Level::ERROR,
                ..default()
            }),
    )
    .add_plugins(BurrowkitPlugin);
    app
}
