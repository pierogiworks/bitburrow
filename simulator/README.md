# Bitburrow Pi simulator

The [native Rust console](../src/main.rs) runs on the Linux desktop. Bevy draws the title screen and game window, scales the 320 × 240 picture with nearest-neighbor filtering, and handles keyboard and controller input. [Docker](Dockerfile) runs the ARM game on a private Xvfb display. The console reads the pixels and sends input over a local Unix socket. Each session has networking disabled and publishes no ports.

## Play Gem Run

Use a Linux desktop with a current stable Rust toolchain, Cargo, Bash, and a local Docker Engine. Bevy needs a graphics adapter supported by wgpu and an X11 or Wayland session. The first launch builds the Rust app and Docker image. Run either command from the repository root.

```sh
./pi-sim demo
cargo run --locked
```

Press **Enter** or **Start** at the Bitburrow title screen. Use the arrow keys or D-pad to collect five gems. **R** restarts the round. **F11** toggles fullscreen. Press **Esc** to return to the title screen and again to quit. On a controller, hold **Select** and press **Start** to go back. Closing the window stops the session.

## Run the checks

```sh
./pi-sim test
cargo test --locked -- --include-ignored
```

The first command needs only Bash and Docker. It tests the [SDL2 demo](demo.c) on 32-bit and 64-bit ARM, sends three right-arrow presses through X11, and checks for a gem pickup. The second command tests the Rust scaling and input code and exercises the [display connection](../src/guest.rs) against the Docker demo. Neither test opens a desktop window.

## Bring your own game

Put a trusted ARM Linux executable and its assets together in a dedicated directory. Use a build that supports X11 and keyboard input. For example, if the executable is `dist/snowball`, run one of the following.

```sh
./pi-sim run ./dist/snowball
./pi-sim headless ./dist/snowball --self-test
```

The simulator detects the ARM architecture from the executable. It mounts the entire containing directory read-only at `/game`, starts there, and forwards any arguments to the game. Use relative asset paths. Write temporary saves to `$HOME` or `/tmp`. They disappear when the container exits.

- **run** opens the native console and launches the supplied game directly. **Esc** closes the session.
- **headless** uses the same virtual display with networking disabled. It returns the game's exit status. Supply a game mode that exits on its own for automation. The example assumes the game implements `--self-test`.
- **build** builds the image without launching a game. The image includes the SDL2, X11, and Mesa runtimes. Add any extra ARM library dependencies to the [Dockerfile](Dockerfile) and rebuild.

The prototype maps one set of console controls to the following keys inside the game. It also forwards **R**, **W**, **D**, and **Space**.

| Gamepad | Key |
| --- | --- |
| D-pad | Arrow keys |
| Bottom, right, left, top | Z, X, A, S |
| Start, Select | Enter, Backspace |

## What the results mean

[QEMU user mode](https://www.qemu.org/docs/master/user/main.html) translates ARM instructions and uses the host Linux kernel. The guest application runs against Debian libraries. This does not boot a Raspberry Pi OS image.

- **64-bit ARM** uses the Cortex-A53 model from the Pi 3. **32-bit ARM** uses Cortex-A15 as an approximation for ARMv7 hard-float builds because `qemu-arm` lacks a Cortex-A53 model. The demo defaults to 64-bit. Choose the actual deployment build after checking the Pi's installed OS.
- Docker limits the entire container to 1 GiB of memory and four CPUs worth of host time. The native Bevy console runs outside this budget. Timing, CPU speed, and available RAM differ from the physical board.
- Xvfb provides a 320 × 240 display. Mesa software rendering requests OpenGL 2.1 and OpenGL ES 2.0 version overrides to approximate the [VC4 driver](https://docs.mesa3d.org/drivers/vc4.html). Extensions and actual GPU behavior can differ. The SDL2 demo draws in software and does not exercise Bevy, wgpu, or Vulkan.
- Audio is silent. The ARM game receives keyboard events from the desktop console. Verify real USB controllers, disconnects, HDMI output, audio, hardware acceleration, and the 60 fps target on the [Pi 3 Model B](../Bitburrow-Codex-Brief.md#hardware-baseline).
