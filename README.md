<p align="center">
  <img src="logo.png" width="288" height="192" alt="Bitburrow — a goggle-wearing mole at a joystick above the pixel wordmark">
</p>

# Bitburrow

Bitburrow is a software-defined arcade console for quick 2D games. The idea is to make games with the kids, plug a couple of controllers into a Raspberry Pi, and play together on the living room TV.

The goal is a free, open platform where anyone can build, share, and remix games that feel at home on the same mid-’90s arcade machine.

**Status — Planning.** This repository contains the console design, roadmap, and logo. There’s no playable build yet. The next step is to run a small Bevy scene on the Pi and test the TV display and a wired controller.

## First game — a snowball fight

Two players share one top-down arena. Move with the D-pad and press the bottom face button to throw a snowball in the direction you’re facing.

The first milestone is a full round on the TV, from picking the game in the library to returning home with the controller. The initial performance target is 60 fps.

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
