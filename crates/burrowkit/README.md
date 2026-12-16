# Burrowkit

Burrowkit is Bitburrow's shared Bevy plugin. It provides a 320 × 240 game canvas, two local player slots, and the Burrowtone sound mixer. Games own their scenes, rules, and pause behavior.

## Try both controllers

From the repository root, run the [controller and sound example](../../examples/controllers.rs) on a Linux desktop with Rust, Cargo, and the ALSA development files installed (`libasound2-dev` and `pkg-config` on Debian or Ubuntu). The example runs locally without Docker.

```sh
cargo run --locked --example controllers
```

Press **Enter** and **P** to join both players, or press **Start** on each gamepad. The first device to join becomes Player 1. Press the bottom face button to play a melody and the right face button to mix in a short impact. **F11** toggles fullscreen. **Esc** or holding **Select** and pressing **Start** exits the example.

| Console input | Keyboard layout A | Keyboard layout B |
| --- | --- | --- |
| D-pad | Arrow keys | I, J, K, L |
| Bottom, right, left, top | Z, X, A, S | N, M, U, O |
| Start | Enter | P |
| Select | Backspace | Y |

Both layouts work at once. A keyboard layout can also join alongside a gamepad. The button API exposes only the ten console controls.

## Build a native game

Use `burrowkit::desktop` for the console's desktop settings. It configures Bevy's default plugins and installs `BurrowkitPlugin`. If you configure your own Bevy app, install `BurrowkitPlugin` after `DefaultPlugins` with nearest-neighbor image filtering.

```rust
use bevy::prelude::*;
use burrowkit::{Burrowtone, Button, Controllers, Player};

fn main() {
    burrowkit::desktop("Sound check")
        .add_systems(Update, play)
        .run();
}

fn play(pads: Res<Controllers>, sound: Res<Burrowtone>, mut exit: MessageWriter<AppExit>) {
    if pads.home_requested() {
        exit.write(AppExit::Success);
        return;
    }
    if pads.needs_reconnect() {
        return;
    }
    if pads.buttons(Player::One).just_pressed(Button::FaceBottom) {
        sound.impact();
    }
}
```

- **Display.** Spawn ordinary Bevy sprites on layer 0. Burrowkit creates a `GameCamera` with the origin at the center and one world unit per pixel. Layer 1 presents the result to the window. Scaling uses the largest integer that fits, or a fractional scale for smaller windows.
- **Input.** Read `Controllers` in `Update`. Use `pressed` for movement and `just_pressed` for single actions. A same-frame tap produces both a press and a release. `slot(player)` reports `Open`, `Joined`, or `Disconnected`.
- **Reconnect.** When a pad disappears, its buttons release and its slot stays reserved. Pause the round while `needs_reconnect()` is true. Start on an unassigned device reclaims a disconnected slot before filling an open one. Call `reset()` to clear assignments for a new lobby.

The ARM simulator uses `Controllers::shared()` to combine keyboard layout A and gamepads into a single guest input stream. The two independent player slots and Burrowtone are available to native games.

## Burrowtone

Run the [native soundcard example](../../examples/soundcard.rs) from the repository root. It accepts keyboard layout A or a gamepad immediately, without joining a slot.

```sh
cargo run --locked --example soundcard
```

| Action | Keyboard | Gamepad |
| --- | --- | --- |
| Cycle through instruments, songs, and voice lines | Left / Right | D-pad left / right |
| Change pitch from C4 through C5 | Up / Down | D-pad up / down |
| Play the selection | Z | Bottom |
| Play [Moss Hop, Lantern Lake, or Redline](../../README.md#listen-to-three-game-themes) | 1, 2, or 3 | Choose a song and press Bottom |
| Trigger [Pip's greeting, warning, or cheer](../../README.md#hear-pip-talk) | 4, 5, or 6 | Choose a line and press Bottom |
| Play [“Bitburrow, virtual console”](../../music/bitburrow-virtual-console.wav) | 7 | Choose Announcer and press Bottom |
| Trigger a high-priority impact | X | Right |
| Play a custom drum sample | A | Left |
| Preview the original bell boot sting | S | Top |
| Play six synth notes and two samples | Enter | Start |
| Stop all sounds | Backspace | Select |
| Exit | Esc | Hold Select and press Start |

Press **Enter**, then **X** while the chord rings. The impact takes the low-priority pluck on meter 6. The other five notes continue with the two blue sample channels. The meters show the peak of each voice every 1/60 second. The boot sting is a preview in this example.

Press **1**, then **4** to layer a voice line over the music. The [voice example](../../examples/soundcard/voice.rs) generates three original clips once on the game thread and submits each as a high-priority `Sample`. Pip's mouth follows the louder of the two sample meters, so other samples can also move it.

The native console and the soundcard example share [three embedded announcer clips](../../assets/announcer) prepared offline with the CMU Flite US English RMS voice. The pronunciation cue was “Bit Burrow”. The line has a slight pitch drop, compression, and a short room echo. Playback and WAV export use Burrowtone alone.

### Use sound in a game

Request `Res<Burrowtone>` in a Bevy system. Trigger a cue once per event, such as a button press or a collision. Bevy plays one continuous 44.1 kHz mono stream.

```rust
use burrowkit::{Burrowtone, Instrument, Priority, Sample};

fn round_start(sound: &Burrowtone, drum: Sample) {
    sound.melody_on(Instrument::Bell, &[(392, 90), (0, 30), (523, 250)]);
    sound.note(Instrument::Triangle, 131, 370, Priority::Normal);
    sound.sample(drum, Priority::Normal);
}

fn footstep(sound: &Burrowtone) {
    sound.note(Instrument::Noise, 700, 60, Priority::Low);
}
```

- **Instruments** include a square-wave `Pulse`, a softer `Triangle`, a rapidly fading sawtooth `Pluck`, a `Bell` with a fading overtone, and decaying `Noise`. For noise, the frequency sets how often the random value changes.
- **Scores** are static slices of `(Hz, milliseconds)` pairs. A zero frequency gives a rest. Zero-duration entries are skipped. `melody()` uses Pulse and `melody_on()` selects an instrument. Both replace the current score, which uses one normal-priority synth voice. An empty score stops only the melody. `stop_all()` clears both banks.
- **Polyphonic music** uses `sequence()` with a static slice of `TimedNote` values sorted by `at_ms`. Notes with the same start time form a chord. Each note uses a normal-priority synth voice. The mixer schedules them on its audio clock. Starting another sequence replaces pending notes and lets active notes finish. The [soundcard demo](../../examples/soundcard.rs) calls `stop_all()` first to switch songs immediately.
- **Offline rendering** uses `Burrowtone::offline()` to get a command handle and the same mixer that Bevy uses. Read one mono frame per iterator step. The [WAV exporter](../../examples/soundcard/export.rs) takes 441,000 frames per track and writes signed 16-bit PCM.
- **Custom samples** use `Sample::new(&'static [i16])` with signed mono PCM frames at 44,100 Hz. Supply decoded frames without a file header. The constructor returns `None` for empty clips or more than one second of audio (44,100 frames, 88,200 bytes). The example generates two clips once on the game thread.
- **Longer phrases** use `sample_chain()` with a nonempty static slice of validated samples. Burrowtone plays them consecutively on one voice with one priority. Include pauses in the audio. Stopping or stealing that voice cancels the rest of the phrase.
- **Voice allocation** uses free slots first. In a full bank, a cue replaces the oldest voice at the lowest priority unless the new cue has still lower priority. Stealing a melody ends its score. `impact()` triggers a high-priority noise burst. Synths and samples never compete for each other's slots.
- **Queue capacity** is 32 pending commands. Sending never waits. `note()`, `sample()`, and `stop_all()` report whether the command entered the queue. Voice allocation happens later. A full queue drops new commands, including impacts.

These limits are desktop defaults. Final voice counts and sample rules await [Pi testing](../../TODO.md#deferred-hardware-tests).

## Checks

Run `cargo test --locked -p burrowkit` for display, controller, and mixer tests. The mixer tests render directly into memory, including priority conflicts, sample limits, peak levels, and silence after playback. The [simulator checks](../../simulator/README.md#run-the-checks) cover the ARM guest separately.

Run `cargo test --locked --example soundcard` to verify that the [three scores](../../examples/soundcard/songs.rs) fit the six synth voices, end at ten seconds, and return to silence. The same command checks that each voice line fits one sample slot and leaves the song running.
