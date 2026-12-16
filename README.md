<p align="center">
  <img src="logo.png" width="288" height="192" alt="Bitburrow — a goggle-wearing mole at a joystick above the pixel wordmark">
</p>

# Bitburrow

Bitburrow is a software-defined arcade console for quick 2D games. The idea is to make games with the kids, plug a couple of controllers into a Raspberry Pi, and play together on the living room TV.

The goal is a free, open platform where anyone can build, share, and remix games that feel at home on the same mid-’90s arcade machine.

**Status — Prototyping.** The native Rust and Bevy console can launch a test game in the Docker simulator. The game library and snowball game are still in planning. The first hardware test will check whether Bevy can use the Pi’s GPU to draw a small scene on the TV.

## Try the simulator

On a Linux desktop with Rust, Cargo, and Docker installed, start Bitburrow from the repository root.

```sh
./pi-sim demo
```

In the Bitburrow window, press **Enter** or **Start** to play Gem Run. Use the arrow keys or D-pad to collect five gems. **R** restarts the round, **F11** toggles fullscreen, and **Esc** returns to the title screen. Press **Esc** again to quit.

Run `./pi-sim test` for automated 32-bit and 64-bit ARM checks. See the [simulator guide](simulator/README.md) to test your own ARM Linux game. The desktop runs Bevy and the ARM game uses software graphics. Performance and GPU compatibility still need testing on the Pi.

## Hardware baseline

Bitburrow targets the [Raspberry Pi 3 Model B](https://www.raspberrypi.com/products/raspberry-pi-3-model-b/) with a 1.2 GHz quad-core CPU, 1 GB of RAM, and VideoCore IV graphics. The prototype will run from microSD, connect to the TV over HDMI, and use two of the four USB 2.0 ports for wired gamepads.

## First game — a snowball fight

Two players share one top-down arena. Move with the D-pad and press the bottom face button to throw a snowball in the direction you’re facing.

The first milestone is a full round on the TV, from picking the game in the library to returning home with the controller. The initial performance target is 60 fps on the Pi 3 Model B.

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
- [Roadmap](TODO.md) tracks the work from the first Raspberry Pi test through the playable prototype and public game development tools.
