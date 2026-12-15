# Bitburrow — project brief for Codex

## Vision

Build **Bitburrow**, a free, open, software-defined game console for quick, approachable 2D games Doug can make and play with his kids. Publish it on GitHub so people can build, share, and remix games. Aim for the feeling of a cohesive mid-1990s arcade console: boot to a home screen, browse a library with a controller, play a game, and return home. The home screen and games should feel like parts of the same machine.

## Console rules

- **Engine:** Rust and Bevy for 2D games. Use a thin Bevy plugin named **Burrowkit** for shared console behavior. Game-specific logic stays in each game.
- **Display:** Fixed internal resolution of **320 × 240**, square pixels, **4:3**. Center the game on a widescreen TV without stretching it. Prefer crisp nearest-neighbor scaling and integer scaling when it fits. The surrounding area can be a decorative bezel with console or game art.
- **Palette:** All games use **ENDESGA 32 (EDG32)**. Carry the same palette into the launcher and console branding. Use bold color, readable silhouettes, and expressive pixel animation. Neo Geo and *Baseball Stars 2* are visual references for richness and scale.
- **Input:** Support one to four local players on ordinary wired USB gamepads. Expose a D-pad, four face buttons named by position, Start, and Select. Start and Select are primarily system/menu controls. Burrowkit does not expose shoulder buttons, triggers, or analog sticks to games. Games should be quick to learn and may use fewer than four buttons.
- **Audio:** Games use **Burrowtone**, a shared virtual sound chip with a limited set of capabilities. Each game can supply original music and effects within those capabilities.
- **Hardware:** Target smooth play on modest hardware. The likely first device is a **Raspberry Pi 3 with 32-bit Raspberry Pi OS**, still unconfirmed. Verify model, OS architecture and graphics compatibility on the actual device before locking the build target.

### Input and launcher defaults for the prototype

Use the D-pad to navigate, bottom face button to confirm, and right face button to go back. The first controller to press Start becomes Player 1 and controls the home menu. Other controllers press Start to join. If a player disconnects mid-round, pause and let a controller press Start to reclaim the vacant slot. Test with two mismatched wired pads. Provide a consistent quit-to-home action. If launch fails or the game exits unexpectedly, return to the library with a short explanation. Check menu text and selection visibility from the couch.

## Brand

![Bitburrow logo with a goggle-wearing mole at a joystick above the pixel wordmark](logo.png)

Use [`logo.png`](logo.png) for the Bitburrow logo. The transparent PNG is **288 × 192** and fits at native size on the 320 × 240 boot screen. Preserve its colors and transparency. Use nearest-neighbor scaling at integer multiples for larger displays.

Keep the console cozy, playful, and arcade-like. “A Pierogi Works console” can be a small maker’s mark. Try a short original Burrowtone boot sting.

The launcher uses the **Campfire Cartridge** palette from EDG32.

| Role | Color | Hex |
|---|---|---|
| Main surfaces | Midnight navy | `#262B44` |
| Focus indicators | Ember orange | `#F77622` |
| Text and light details | Warm cream | `#EAD4AA` |
| Selection and highlights | Gold | `#FEAE34` |

Other explored EDG32 schemes are optional references, in main / secondary / accent / accent order:

- **Mosslight:** `#265C42` / `#63C74D` / `#EAD4AA` / `#FEAE34`
- **Mall Arcade:** `#181425` / `#0099DB` / `#FF0044` / `#FEE761`
- **Frost Circuit:** `#193C3E` / `#2CE8F5` / `#C0CBDC` / `#F6757A`. Candidate for the snowball game's bezel.
- **Grape Shell:** `#68386C` / `#F6757A` / `#E8B796` / `#63C74D`

## Burrowtone

Give games a common instrument bank and allow short custom mono samples. A starting point is **six synth voices and two sample voices**, subject to testing. Burrowtone allocates voices and applies priority rules when full. A snowball hit should take precedence over an incidental footstep. The packager can check sample format, duration, and size after those limits are chosen.

Prototype with one melody and one impact sound mixed into a single custom Bevy audio source. Bevy's built-in playback can handle output. FunDSP is an optional Rust synthesis library. Test on the Pi before committing to a voice budget, sample format, or synthesis implementation.

## Burrow Carts

A **Burrow Cart** is a shareable `.burrow` file, proposed as an ordinary ZIP archive with a plain-text `manifest.toml`. A working example name is `snowball.burrow`.

- Give the manifest a format version, game title, author, and supported build targets with an entry point for each. A cart can include cover art, assets, builds, and source or links. Include code and asset license information.
- Publish the format and an example. People should be able to inspect, unpack, and build a cart with ordinary tools. The format requires no encryption, signing, or DRM.
- Start with a native build for the tested Pi target. Native executables are platform-specific. A later cart can bundle multiple builds under one filename and let the launcher pick the matching one. Embedding assets in the executable is an option.
- A future WebAssembly runtime could let one compiled game run on multiple devices through a console-owned API. That is a separate architecture decision and outside the first prototype.
- A native cart runs code with the launcher user's permissions. Treat the open package as a distribution format. Limit early native carts to trusted builds.

**Cart Check** is a follow-up validator. Share the same checker across the CLI, launcher, GitHub checks, and agent skills. Check manifest and archive structure, supported targets and entry points, inspectable palette/audio rules, and show author, source, and license information without running the game. Report what was actually checked, such as “Format and compatibility checks passed.” A pass does not verify executable behavior.

## Burrowkit and contributors

Start with shared rendering configuration, standard controller slots and actions, and Burrowtone routing. Games still use Bevy for normal gameplay. Keep one versioned console spec as the reference for the SDK, examples, checker, and agent instructions. Use the snowball game as the reference implementation. Let a second game confirm where more shared abstractions are warranted.

For public release, add a contributor guide, a starter template, and one local check command that also runs in GitHub CI. Plan two agent skills:

1. **Scaffold a game:** start from the template, follow the versioned spec, and run the checker.
2. **Review a game:** run the checker, flag potential runtime bypasses in code review, and produce a short controller, readability, and hardware playtest checklist.

A thin SDK enforces rules for features routed through it. Native games with direct Bevy access can bypass it. Reserve a “tested on Pi” claim for actual on-device tests.

## Development and deployment

Keep day-to-day work on the Linux desktop. Use one source tree and a pinned Rust toolchain with platform-specific build settings.

- **`dev`** runs the launcher and games natively on the desktop for fast feedback with normal graphics, audio, and controllers.
- **`build-pi`** uses Docker with the target's OS libraries to export the launcher and game builds or cartridge into a local output directory. Set the ARM target once the Pi and OS are confirmed.
- **`deploy-pi`** copies the build to the Pi over SSH for a native run. Docker standardizes builds. The Pi and TV verify graphics, performance, controllers, and audio.

## First proof of concept

1. **Hardware smoke test.** Identify the Pi and ship a tiny fullscreen Bevy scene first. Render at 320 × 240, scale it to the TV, and move an object with one wired pad. Record what runs and any graphics, audio, or input blockers before expanding.
2. **First playable loop.** Make an original top-down snowball fight with lightly 2.5D pixel-art staging, cartoony characters, one arena, and two players. Move with the D-pad and throw in the facing direction with the bottom face button. Use an audible hit effect and enough feedback to finish one round.
3. **Console loop.** Boot directly into a simple Campfire Cartridge-themed home screen. Pick the game with a controller, play a round, and quit back to the library. Keep gameplay centered and unstretched. Test controller disconnect and reconnect, and verify the selection and text from the couch.
4. **Performance.** Use 60 fps as an initial test target and check for visible stutter or audio dropouts on the confirmed Pi. Record what was measured and what remains unverified.

Keep four-player play, mature cartridge tooling, full audio capabilities, a public SDK/agent workflow, and wider platform support as follow-ups. The first deliverable is a playable console loop on the actual TV.

## Open decisions

- Exact Pi model, Raspberry Pi OS architecture, Bevy version, and graphics configuration.
- Bezel treatment and startup animation.
- Burrowtone voice counts, sample limits, and synthesis implementation.
- Cartridge manifest schema and versioning details, save conventions, and code and asset licenses.
- Timing for public contribution tools and a possible portable bytecode runtime.

## References

- [ENDESGA 32 palette](https://lospec.com/palette-list/endesga-32)
- [Bevy custom audio source example](https://bevy.org/examples/audio/decodable/)
- [FunDSP](https://docs.rs/fundsp/latest/fundsp/)
- [Bevy embedded assets](https://docs.rs/bevy/latest/bevy/asset/macro.embedded_asset.html)
- [Docker multi-platform builds](https://docs.docker.com/build/building/multi-platform/)
- [Raspberry Pi OS documentation](https://www.raspberrypi.com/documentation/computers/os.html)
