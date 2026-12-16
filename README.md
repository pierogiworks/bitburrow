<p align="center">
  <img src="logo.png" width="280" height="52" alt="Bitburrow pixel wordmark">
</p>

# Bitburrow

Bitburrow is a software-defined arcade console for quick 2D games. The idea is to make games with the kids, plug a couple of controllers into a Raspberry Pi, and play together on the living room TV.

The goal is a free, open platform where anyone can build, share, and remix games that feel at home on the same mid-’90s arcade machine.

**The desktop simulator is complete.** Play **Gem Run** in the native Rust and Bevy console or launch your own ARM Linux game. Docker and QEMU run the game behind the console window. Next up is a playable two-player snowball fight on the Linux desktop using Burrowkit.

## Try Burrowkit

The [Burrowkit plugin](crates/burrowkit/README.md) gives native Bevy games a fixed-resolution canvas, two player slots, and a shared sound mixer. On Linux, install Rust, Cargo, and the ALSA development files. Both examples run without Docker.

```sh
cargo run --locked --example controllers
```

Press **Enter** and **P** to join two players on the keyboard, or **Start** on each pad. Try **Z** for a melody and **X** for an impact. Press **Esc** to exit.

### Try the Burrowtone soundcard

```sh
cargo run --locked --example soundcard
```

Use **Left / Right** to pick an instrument and **Up / Down** to choose a pitch. Play a note with **Z**, an impact with **X**, a drum sample with **A**, or the boot sting with **S**. Press **Enter** to fill all eight voices, then **X** to hear a hit take over the lowest-priority voice. **Backspace** stops playback. See the [soundcard controls and game API](crates/burrowkit/README.md#burrowtone).

### Listen to three game themes

Press **1**, **2**, or **3** in the soundcard demo, or cycle past the instruments with the D-pad and press the bottom face button. Each ten-second theme uses only Burrowtone's synth voices. The [original scores](examples/soundcard/songs.rs) play live, leaving both sample voices free for game effects.

| Key | WAV preview | Game genre | Arrangement |
| --- | --- | --- | --- |
| 1 | [Moss Hop](music/moss-hop.wav) | Platformer | A bouncing bell tune with swung eighths and offbeat plucks |
| 2 | [Lantern Lake](music/lantern-lake.wav) | Fantasy RPG | A slow waltz with a triangle melody and high bell responses |
| 3 | [Redline](music/redline.wav) | Arcade racer | A clipped pulse lead over sixteenth-note bass and noise drums |

### Hear Pip talk

Press **4**, **5**, or **6** in the soundcard demo, or select a Pip line with the D-pad and press the bottom face button. Try **1** followed by **4** to hear Pip greet you over *Moss Hop*.

| Key | WAV preview | Delivery |
| --- | --- | --- |
| 4 | [Hiya!](music/pip-hiya.wav) | A bright greeting |
| 5 | [Uh-oh…](music/pip-uh-oh.wav) | A startled pause and a worried drop in pitch |
| 6 | [Woo-hoo!](music/pip-woo-hoo.wav) | A rising victory cheer |

[Pip's voice](examples/soundcard/voice.rs) uses changing vowel resonances, pitch, and breath to make short, stylized speech sounds. Each line fits on one Burrowtone sample channel, leaving all six synth voices available for music.

### Hear the announcer

The native console plays [“Bitburrow, virtual console”](music/bitburrow-virtual-console.wav) once at startup. Returning to the title screen keeps it quiet. To replay the line in the soundcard demo, press **7** or select **Announcer** and press the bottom face button.

Regenerate the song and voice previews without a display or audio device with `cargo run --locked --example soundcard -- --export`. Append a directory after `--export` to write them somewhere other than `music/`.

## Try the simulator

The simulator also requires a running local Docker Engine. Start Bitburrow from the repository root. The first launch builds the console and the Docker image.

```sh
./pi-sim demo
```

Press **Enter** or **Start** at the title screen. Use the arrow keys or D-pad to collect five gems. **R** restarts the round and **F11** toggles fullscreen. Press **Esc** or hold **Select** and press **Start** to return to the title screen. Repeat to quit.

| To try | Command |
| --- | --- |
| Launch a trusted ARM Linux game | `./pi-sim run ./path/to/game` |
| Check both 32-bit and 64-bit ARM builds of Gem Run | `./pi-sim test` |
| Test Rust scaling, input, audio, and the connection to Docker | `cargo test --locked -- --include-ignored` |

The [simulator guide](simulator/README.md) covers setup, controller mappings, headless tests, and hardware limitations.

## Hardware baseline

Bitburrow targets the [Raspberry Pi 3 Model B](https://www.raspberrypi.com/products/raspberry-pi-3-model-b/) with a 1.2 GHz quad-core CPU, 1 GB of RAM, and VideoCore IV graphics. The planned setup uses microSD storage, an HDMI TV, and two of the four USB 2.0 ports for wired gamepads. [Hardware testing is on hold](TODO.md#deferred-hardware-tests) while the desktop prototype takes shape.

## Planned game — a snowball fight

Two players will share one top-down arena. The D-pad moves your character and the bottom face button throws a snowball in the direction you’re facing.

The desktop milestone covers choosing the game from the library, finishing a round, and returning home. The eventual performance target is 60 fps on the Pi 3 Model B.

## Designing for Bitburrow

| Feature | Console design |
| --- | --- |
| Display | 320 × 240 pixels, scaled to fit the TV at 4:3 |
| Art | The same [ENDESGA 32 palette](https://lospec.com/palette-list/endesga-32) across the launcher and games |
| Controls | A D-pad, four face buttons, Start, and Select on a wired USB gamepad |
| Players | Two for the first game, with up to four local players planned |

Native games use **Burrowtone** through Burrowkit. The desktop mixer has six synth voices, two mono sample voices, and five shared instruments. ARM games in the simulator still run silently.

The proposed **Burrow Cart** format packages a game as a single `.burrow` file. Underneath, it’s an ordinary ZIP archive with a plain-text `manifest.toml`, so anyone can open it and see what’s inside.

## Project docs

- [Project brief](Bitburrow-Codex-Brief.md) covers the console rules, visual identity, technical design, and open decisions.
- [Roadmap](TODO.md) tracks desktop development, deferred hardware tests, and plans for developer tools.
