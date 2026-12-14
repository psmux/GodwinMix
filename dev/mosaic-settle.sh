#!/usr/bin/env bash
#
# Prove the monitors stay lit at 125% display scaling, in a real browser,
# against a real core: dev/mosaic-settle.mjs does the watching.
#
# Usage: dev/mosaic-settle.sh [BINARY] [SOURCE_URI]
#   BINARY      the godwinmix to test; target/release/godwinmix by default
#   SOURCE_URI  what to add; by default a 40 s 720p H.264 MP4 of colour bars
#               this script makes with gst-launch-1.0. It has to be a media
#               file: a test:// source joins the grid at once and never set
#               the loop off, a file source connects first and gets its cell
#               a moment later.
#   CHROME      a Chrome or chrome-headless-shell; found on the PATH or in
#               the Playwright cache otherwise
#   GMX_SETTLE_PORT and GMX_SETTLE_DEBUG_PORT pin the two ports.
#
# Needs: curl, node 22 or later, gst-launch-1.0 with x264enc, and Chrome.
set -euo pipefail
REPO="$(cd "$(dirname "$0")/.." && pwd)"
BIN="${1:-$REPO/target/release/godwinmix}"
URI="${2:-}"
BIN="$(cd "$(dirname "$BIN")" && pwd)/$(basename "$BIN")"
PORT="${GMX_SETTLE_PORT:-18093}"
DEBUG_PORT="${GMX_SETTLE_DEBUG_PORT:-9293}"
TOKEN="$(od -An -N12 -tx1 /dev/urandom | tr -d " \n")"
CHROME="${CHROME:-$(command -v chrome-headless-shell || command -v google-chrome || command -v chromium || true)}"
if [ -z "$CHROME" ]; then
    CHROME="$(ls -d "$HOME"/.cache/ms-playwright/chromium_headless_shell-*/*/chrome-headless-shell 2>/dev/null | tail -1 || true)"
fi
[ -x "$CHROME" ] || { echo "no Chrome found; set CHROME" >&2; exit 2; }

WORK="$(mktemp -d)"
pids=()
cleanup() {
    for p in "${pids[@]}"; do kill "$p" 2>/dev/null || true; done
    wait 2>/dev/null || true
    rm -rf "$WORK"
}
trap cleanup EXIT

if [ -z "$URI" ]; then
    URI="$WORK/bars.mp4"
    gst-launch-1.0 -q videotestsrc num-buffers=1200 pattern=smpte \
        ! video/x-raw,width=1280,height=720,framerate=30/1 ! x264enc speed-preset=veryfast \
        ! h264parse ! mp4mux ! filesink location="$URI" \
        || { echo "could not make a test clip (needs x264enc); pass a media file" >&2; exit 2; }
fi

cat >"$WORK/godwinmix.toml" <<TOML
[control]
bind = "127.0.0.1:$PORT"
token = "$TOKEN"
TOML
(cd "$WORK" && exec "$BIN" --config "$WORK/godwinmix.toml") >"$WORK/core.log" 2>&1 &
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
node "$REPO/dev/mosaic-settle.mjs" "$DEBUG_PORT" "http://127.0.0.1:$PORT" "$TOKEN" "$URI"
