#!/usr/bin/env bash
#
# Prove a media file taken to Programme just after it is added plays from
# the take, in a real browser against a real core: dev/take-settle.mjs does
# the watching.
#
# Usage: dev/take-settle.sh [BINARY] [SOURCE_URI] [GAP_MS]
#   BINARY      the godwinmix to test; target/release/godwinmix by default
#   SOURCE_URI  a clip with the frame number drawn along its bottom; by default
#               a 60 s 1080p30 H.264 MP4 this script makes with ffmpeg
#               (VFR=1 drops a fifth of the frames at random, for a variable
#               frame rate file)
#   GAP_MS      how long to wait between arming the scene and the take; 0
#   CHROME      a Chrome or chrome-headless-shell; found on the PATH or in
#               the Playwright cache otherwise
#   GMX_TAKE_PRESET=1 starts the core with the clip in its config, and
#   GMX_TAKE_SEEK=MS seeks it there after the take and watches it land.
#   GMX_TAKE_PORT and GMX_TAKE_DEBUG_PORT pin the two ports; GMX_TAKE_LOG
#   names a file to keep the core's log in.
#
# Needs: curl, node 22 or later, ffmpeg with libx264, and Chrome.
set -euo pipefail
REPO="$(cd "$(dirname "$0")/.." && pwd)"
BIN="${1:-$REPO/target/release/godwinmix}"
URI="${2:-}"
GAP="${3:-0}"
BIN="$(cd "$(dirname "$BIN")" && pwd)/$(basename "$BIN")"
PORT="${GMX_TAKE_PORT:-18094}"
DEBUG_PORT="${GMX_TAKE_DEBUG_PORT:-9294}"
TOKEN="$(od -An -N12 -tx1 /dev/urandom | tr -d " \n")"
CHROME="${CHROME:-$(command -v chrome-headless-shell || command -v google-chrome || command -v chromium || true)}"
if [ -z "$CHROME" ]; then
    CHROME="$(ls -d "$HOME"/.cache/ms-playwright/chromium_headless_shell-*/*/chrome-headless-shell \
        "$HOME"/AppData/Local/ms-playwright/chromium_headless_shell-*/*/chrome-headless-shell.exe 2>/dev/null | tail -1 || true)"
fi
[ -x "$CHROME" ] || { echo "no Chrome found; set CHROME" >&2; exit 2; }

WORK="$(mktemp -d)"
pids=()
cleanup() {
    for p in "${pids[@]}"; do kill "$p" 2>/dev/null || true; done
    wait 2>/dev/null || true
    # GMX_TAKE_LOG keeps the core's log for reading afterwards.
    [ -n "${GMX_TAKE_LOG:-}" ] && cp "$WORK/core.log" "$GMX_TAKE_LOG"
    rm -rf "$WORK"
}
trap cleanup EXIT

if [ -z "$URI" ]; then
    URI="$WORK/frames.mp4"
    # Twelve boxes, bit k of the frame number white or black, on a black strip.
    BOXES=""
    for k in $(seq 0 11); do
        BOXES="$BOXES,drawbox=x=$((40 + k * 120)):y=900:w=100:h=100:color=white:t=fill:enable='mod(floor(n/$((1 << k))),2)'"
    done
    DROP=()
    [ "${VFR:-0}" = 1 ] && DROP=(-vf "select='lt(random(0),0.8)'" -fps_mode vfr)
    ffmpeg -v error -y -f lavfi -i "testsrc2=size=1920x1080:rate=30,drawbox=x=20:y=880:w=1480:h=140:color=black:t=fill$BOXES" \
        -f lavfi -i sine=frequency=440:sample_rate=48000 -t 60 "${DROP[@]}" \
        -c:v libx264 -preset veryfast -pix_fmt yuv420p -g 60 -c:a aac "$URI" \
        || { echo "could not make a test clip (needs ffmpeg with libx264); pass a media file" >&2; exit 2; }
fi

# A Windows core reads a Windows path.
[ -f "$URI" ] && command -v cygpath >/dev/null && URI="$(cygpath -m "$URI")"
CONFIG="$WORK/godwinmix.toml"
command -v cygpath >/dev/null && CONFIG="$(cygpath -m "$CONFIG")"
cat >"$WORK/godwinmix.toml" <<TOML
[control]
bind = "127.0.0.1:$PORT"
token = "$TOKEN"
TOML
# GMX_TAKE_PRESET=1 starts the core with the clip already in its config.
if [ -n "${GMX_TAKE_PRESET:-}" ]; then
    printf '\n[[sources]]\nid = "take"\nuri = "%s"\n' "$URI" >>"$WORK/godwinmix.toml"
fi
(cd "$WORK" && exec "$BIN" --config "$CONFIG") >"$WORK/core.log" 2>&1 &
pids+=($!)
for _ in $(seq 60); do
    curl -fsS -H "Authorization: Bearer $TOKEN" "http://127.0.0.1:$PORT/api/v1/core/info" >/dev/null 2>&1 && break
    sleep 0.5
done
if ! curl -fsS -H "Authorization: Bearer $TOKEN" "http://127.0.0.1:$PORT/api/v1/core/info" >/dev/null 2>&1; then
    echo "the core did not answer; its log:" >&2
    tail -20 "$WORK/core.log" >&2
    exit 2
fi
# No --user-data-dir: on some Linux machines a named profile directory stalls
# the first navigation, and the headless shell makes a throwaway one itself.
"$CHROME" --headless --no-sandbox --mute-audio --no-first-run --no-proxy-server \
    --remote-debugging-port="$DEBUG_PORT" about:blank >"$WORK/chrome.log" 2>&1 &
pids+=($!)
node "$REPO/dev/take-settle.mjs" "$DEBUG_PORT" "http://127.0.0.1:$PORT" "$TOKEN" "$URI" "$GAP"
