<p align="center">
  <img src="logo.png" width="288" height="192" alt="Bitburrow — a goggle-wearing mole at a joystick above the pixel wordmark">
</p>

# Bitburrow

Bitburrow is a software-defined arcade console for quick 2D games. The idea is to make games with the kids, plug a couple of controllers into a Raspberry Pi, and play together on the living room TV.

The goal is a free, open platform where anyone can build, share, and remix games that feel at home on the same mid-’90s arcade machine.

**The desktop simulator is complete.** Play **Gem Run** in the native Rust and Bevy console or launch your own ARM Linux game. Docker and QEMU run the game behind the console window. The next milestone is testing graphics and a wired controller on the Raspberry Pi 3 Model B.

## Try the simulator

On a Linux desktop with Rust, Cargo, and a local Docker Engine running, start Bitburrow from the repository root. The first launch builds the console and the Docker image.

```sh
./pi-sim demo
```

Press **Enter** or **Start** at the title screen. Use the arrow keys or D-pad to collect five gems. **R** restarts the round and **F11** toggles fullscreen. Press **Esc** or hold **Select** and press **Start** to return to the title screen. Repeat to quit.

| To try | Command |
| --- | --- |
| Launch a trusted ARM Linux game | `./pi-sim run ./path/to/game` |
| Check both 32-bit and 64-bit ARM builds of Gem Run | `./pi-sim test` |
| Test Rust scaling, input, and the connection to Docker | `cargo test --locked -- --include-ignored` |

The [simulator guide](simulator/README.md) covers setup, controller mappings, headless tests, and hardware limitations.

## Hardware baseline

Bitburrow targets the [Raspberry Pi 3 Model B](https://www.raspberrypi.com/products/raspberry-pi-3-model-b/) with a 1.2 GHz quad-core CPU, 1 GB of RAM, and VideoCore IV graphics. The prototype will run from microSD, connect to the TV over HDMI, and use two of the four USB 2.0 ports for wired gamepads.

## Planned game — a snowball fight

Two players will share one top-down arena. The D-pad moves your character and the bottom face button throws a snowball in the direction you’re facing.

The goal is a full round on the TV, from picking the game in the library to returning home with the controller. The initial performance target is 60 fps on the Pi 3 Model B.

## Designing for Bitburrow

| Feature | Console design |
| --- | --- |
| Display | 320 × 240 pixels, scaled to fit the TV at 4:3 |
| Art | The same [ENDESGA 32 palette](https://lospec.com/palette-list/endesga-32) across the launcher and games |
| Controls | A D-pad, four face buttons, Start, and Select on a wired USB gamepad |
| Players | Two for the first game, with up to four local players planned |

Games will use Rust and Bevy. **Burrowkit**, a shared Bevy plugin, will handle display settings, controller assignments, and audio routing. **Burrowtone** will give each game a common virtual sound chip for its own music and effects.

The proposed **Burrow Cart** format packages a game as a single `.burrow` file. Underneath, it’s an ordinary ZIP archive with a plain-text `manifest.toml`, so anyone can open it and see what’s inside.

## Project docs

- [Project brief](Bitburrow-Codex-Brief.md) covers the console rules, visual identity, technical design, and open decisions.
- [Roadmap](TODO.md) lists the completed simulator work, the next hardware checks, and the plans for games and developer tools.
