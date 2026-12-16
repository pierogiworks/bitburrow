#!/usr/bin/env bash
set -euo pipefail

mode=${1:-demo}
if (($#)); then shift; fi

# Match ELF magic, class, little-endian encoding and e_machine (bytes 18–19).
game_command() {
    local header
    header=$(od -An -tx1 -N20 -- "$1" | tr -d ' \n')
    case "$header" in
        7f454c460201*b700) game=(qemu-aarch64 -cpu cortex-a53 "$@") ;;
        7f454c460101*2800) game=(qemu-arm -cpu cortex-a15 "$@") ;;
        *) echo "Expected an ARM64 or ARM hard-float Linux executable: $1" >&2; exit 2 ;;
    esac
}

case "$mode" in
    demo) game_command /opt/demo-aarch64-linux-gnu ;;
    run|headless) game_command "$@" ;;
    test) ;;
    *) echo "Unknown simulator mode: $mode" >&2; exit 2 ;;
esac

export XDG_RUNTIME_DIR
XDG_RUNTIME_DIR=$(mktemp -d)
Xvfb "$DISPLAY" -screen 0 320x240x24 -nolisten tcp -noreset 2>/tmp/xvfb.log &
timeout 10 bash -c 'until xdpyinfo >/dev/null 2>&1; do sleep 0.05; done' || {
    cat /tmp/xvfb.log >&2
    echo "Virtual display failed to start" >&2
    exit 1
}

if [[ $mode == test ]]; then
    for binary in /opt/demo-*; do
        game_command "$binary" --test
        timeout 20 "${game[@]}" &
        pid=$!
        window=$(timeout 12 xdotool search --sync --onlyvisible --name '^Gem Run$')
        xdotool windowfocus "$window" key --delay 75 Right Right Right
        wait "$pid"
    done
    exit 0
fi

if [[ $mode == headless ]]; then exec "${game[@]}"; fi

# The native console holds stdin open for the lifetime of this game.
# Exit when it closes the pipe or when the game exits, whichever happens first.
cat <&0 >/dev/null &
watcher=$!
"${game[@]}" &
wait -n "$watcher" "$!"
