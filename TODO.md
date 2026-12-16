# Bitburrow TODO

**Next milestone** — Use Burrowkit to build a playable two-player snowball round on the Linux desktop. Launch the game from the library, finish a round, and return home.

The Raspberry Pi 3 Model B remains the design baseline. [Hardware tests are deferred](#deferred-hardware-tests) and can wait while desktop development continues.

## Completed desktop simulator

- [x] Set the CanaKit Raspberry Pi 3 Model B as the [hardware baseline](Bitburrow-Codex-Brief.md#hardware-baseline).
- [x] Build the [native Rust and Bevy console](src/main.rs) with a 320 × 240 display, nearest-neighbor scaling, and fullscreen toggle.
- [x] Show [the logo](logo.png) at its native 280 × 52 size above the **Press Start** prompt.
- [x] Play the [announcer](music/bitburrow-virtual-console.wav) once when the native console starts. Keep the title screen quiet on return from a game.
- [x] Launch Gem Run from the title screen, map keyboard and gamepad controls, and stop the game on return to the title screen or window close.
- [x] Run trusted ARM Linux executables interactively or headlessly in [Docker and QEMU](simulator/README.md) with networking disabled.
- [x] Automate the [32-bit and 64-bit ARM smoke tests and Rust display and input checks](simulator/README.md#run-the-checks).

## 1. Prepare native desktop development

- [ ] Pin the Rust toolchain for the existing Rust and Bevy project.
- [ ] Add `dev` to run the launcher and games natively on the Linux desktop with graphics, audio, and controllers.

## 2. Build the two-player snowball game with Burrowkit

- [x] Start [Burrowkit](crates/burrowkit/README.md) as a thin Bevy plugin. Share render settings, controller slots and actions, and Burrowtone audio routing. Keep snowball gameplay in the game.
- [x] Define the console input API around the D-pad, four face buttons named by position, Start, and Select. Use Start and Select primarily for system and menu actions. Keep shoulder buttons, triggers, and analog sticks outside the game API.
- [x] Assign two player slots in Start order. Support two keyboard layouts and gamepads. Release held buttons on disconnect and allow a replacement device to reclaim a slot.
- [x] Add a [native controller and sound check](examples/controllers.rs) that runs without Docker.
- [ ] Build an original top-down snowball fight with two local players, one arena, cartoony characters, and lightly 2.5D staging.
- [ ] Use ENDESGA 32 (EDG32) for the game art. Aim for bold colors, readable silhouettes, and expressive pixel animation.
- [ ] Map movement to the D-pad and throws to the bottom face button. Throw in the direction the character faces.
- [ ] Add an audible impact, clear hit feedback, and a round ending. Verify that two players can finish a round.
- [x] Mix an original melody and impact effect into one custom Burrowtone source. Verify desktop playback through a virtual audio output.

## 3. Build the home screen and test the desktop console loop

- [ ] Start directly in a fullscreen home screen with a simple game library and a snowball game entry.
- [ ] Apply the Campfire Cartridge palette to the launcher. Use midnight navy `#262B44` for main surfaces, ember orange `#F77622` for focus indicators, warm cream `#EAD4AA` for text, and gold `#FEAE34` for selection and highlights.
- [ ] Give Player 1 control of the home menu. Use the D-pad to navigate, the bottom face button to confirm, and the right face button to go back.
- [ ] Choose and implement a consistent quit-to-home action. Return to the library with a short explanation if a launch fails or a game exits unexpectedly.
- [ ] Pause the snowball round while Burrowkit reports a disconnected player. Show a rejoin prompt and resume after the player reclaims the slot.

## 4. Develop the console identity and audio prototype

- [x] Choose the [Bitburrow logo](logo.png).
- [ ] Try the “A Pierogi Works console” maker’s mark alongside the logo.
- [ ] Choose a decorative bezel treatment for the area around gameplay. Try Frost Circuit as an optional palette for the snowball game bezel.
- [ ] Decide on the startup animation and whether to use the boot sting in the launcher.
- [x] Preview an original boot sting and display all eight voice levels in the [native soundcard example](examples/soundcard.rs).
- [x] Compose [three ten-second game themes](README.md#listen-to-three-game-themes) using only Burrowtone synth voices. Play them live and export mono WAV previews.
- [x] Try [three character voice lines](README.md#hear-pip-talk) on a sample channel while music plays.
- [x] Play the [console announcement](README.md#hear-the-announcer) as three consecutive clips on a single sample channel.
- [x] Provide five [Burrowtone instruments](crates/burrowkit/README.md#burrowtone) and short custom mono samples. Run six synth voices and two sample voices together on the desktop.
- [x] Implement voice allocation and priorities when channels fill. Verify that a snowball impact takes precedence over a footstep.

## 5. Define Burrow Carts and Cart Check

- [ ] Decide the `manifest.toml` schema and versioning strategy for an inspectable `.burrow` ZIP. Include the format version, title, author, supported targets and entry points, source or links, and code and asset license information.
- [ ] Specify optional cover art, assets, and builds. Decide save conventions and how embedded assets fit into packaging.
- [ ] Package `snowball.burrow` with a native build for the verified Pi target. Use trusted native builds during early testing because they run with the launcher user’s permissions.
- [ ] Publish the cart format and an example others can inspect, unpack, and build with ordinary ZIP and TOML tools. Keep packaging open and free of encryption, signing, and DRM.
- [ ] Build Cart Check as a shared validator for the CLI, launcher, GitHub checks, and agent skills. Inspect archive and manifest structure, supported targets and entry points, and palette and audio rules that can be checked from the package.
- [ ] Show author, source, license, and check results without running the game. Make the reported checks specific to format and compatibility.
- [ ] Add support for multiple native builds in one cart if needed for another platform. Have the launcher select the matching target and entry point.

## 6. Expand and prepare for public contributions

- [ ] Extend the controller system to support one to four local players. Test slot assignment, joining, and reconnect behavior with four wired gamepads.
- [ ] Maintain one versioned console spec for Burrowkit, the examples, Cart Check, and agent instructions. Use the snowball game as the reference implementation.
- [ ] Build a second game to see which shared features belong in Burrowkit before expanding its API.
- [ ] Choose code and asset licenses and publish Bitburrow as a free, open GitHub project that people can build, share, and remix.
- [ ] Decide when to release the public SDK and contribution tools. Add a contributor guide, a starter template, and one local check command that also runs in GitHub CI.
- [ ] Add a **Scaffold a game** agent skill that starts from the template, follows the spec, and runs Cart Check.
- [ ] Add a **Review a game** agent skill that runs Cart Check, flags potential bypasses of the SDK in code review, and produces a short controller, couch readability, and hardware playtest checklist.
- [ ] Base “tested on Pi” claims on actual device runs. Record the hardware, OS, and game build used for each verified result.
- [ ] Decide which platforms to support next and whether to explore a portable WebAssembly runtime with a console-owned API after the native prototype.

## Deferred hardware tests

When hardware testing resumes, start with the Pi 3 Model B and TV. Keep these checks open until they have been run on the device.

### Confirm the target and run a smoke test

- [ ] Record the board revision (`cat /proc/device-tree/model`), OS release (`cat /etc/os-release`), and userspace architecture (`dpkg --print-architecture`) on the Pi. Select the Rust build target and Docker image to match.
- [ ] Add build settings for the confirmed Pi target.
- [ ] Add `build-pi` to build with Docker and the target OS libraries, then export Pi builds or a cart to a local output directory.
- [ ] Add `deploy-pi` to copy builds over SSH for native runs on the Pi.
- [ ] Check whether Bevy can initialize a hardware-accelerated renderer on VideoCore IV. Record the Bevy version, backend, adapter, and any startup errors. If only software rendering works or initialization fails, test a renderer compatible with the Pi 3.
- [ ] Deploy a tiny fullscreen Bevy scene. Render a fixed 320 × 240 viewport with square pixels, center it at 4:3 on the widescreen TV, and use nearest-neighbor scaling with integer scaling when it fits.
- [ ] Move an object with one wired USB gamepad. Record what works and any graphics, input, or audio blockers on the Pi.

### Verify the console loop on the TV

- [ ] Verify the logo and title prompt on the Pi and TV. Check colors, transparency, and sharp scaling.
- [ ] On the actual TV, test with two mismatched wired USB pads. Check joining, the full round, return to the library, failure recovery, and mid-round disconnect and reconnect.
- [ ] Check menu text and selection visibility from the couch. Verify the centered, unstretched 4:3 gameplay and sharp pixel scaling.
- [ ] Measure frame rate and peak memory use on the Pi 3 Model B during a full round. Compare against the 60 fps target and 1 GB of shared RAM. Check for visible stutter and audio dropouts.
- [ ] Test Bevy playback with six synth voices and two sample voices on the Pi.
- [ ] Choose the voice budget, synthesis approach, and sample format, duration, and size limits after Pi testing. Evaluate FunDSP if useful.
