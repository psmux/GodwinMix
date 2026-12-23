#!/usr/bin/env bash
# Publish RTMP at several frame rates into a real core and check that real
# pictures, not black, reach the programme. Each rate is published with ffmpeg
# to the default channel, its source is taken to the programme, and the
# programme snapshot's average brightness is measured with ffmpeg's
# signalstats. testsrc2 is bright and colourful; black is near 16.
#
#   dev/ingest-rates.sh                     25 and 60 fps, release binary
#   RATES="24000/1001 25 30000/1001 50 60" dev/ingest-rates.sh
#   GMX=target/debug/godwinmix dev/ingest-rates.sh
#
# Needs ffmpeg with libx264 and the ingest plugin's binary staged at
# plugins/ingest/bin (dev/harness/stage-plugins.sh). The canvas is 30 fps.
# Exits non zero when a rate shows no picture.
set -uo pipefail

REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TARGET="${CARGO_TARGET_DIR:-$REPO/target}"
GMX="${GMX:-$TARGET/release/godwinmix}"
RATES="${RATES:-25 60}"
TOKEN="ingest-rates-0123456789abcdef"

for tool in ffmpeg curl python3; do
  command -v "$tool" >/dev/null || { echo "skipped: $tool is not installed"; exit 0; }
done
[ -x "$GMX" ] || { echo "no binary at $GMX; build it or set GMX" >&2; exit 2; }
[ -x "$REPO/plugins/ingest/bin/gmx-ingest" ] || { echo "stage the ingest plugin first: dev/harness/stage-plugins.sh" >&2; exit 2; }

free_port() { python3 -c 'import socket;s=socket.socket();s.bind(("127.0.0.1",0));print(s.getsockname()[1]);s.close()'; }
WORK="$(mktemp -d)"
CP="$(free_port)"
RP="$(free_port)"
BASE="http://127.0.0.1:$CP"
AUTH=(-H "authorization: Bearer $TOKEN")
mkdir -p "$WORK/home" "$WORK/plugins" "$WORK/media"
cat >"$WORK/godwinmix.toml" <<EOF
[canvas]
width = 1280
height = 720
fps = 30
[control]
bind = "127.0.0.1:$CP"
[control.tls]
enabled = false
[media]
dir = "$WORK/media"
[plugins.ingest]
bind = "127.0.0.1"
rtmp_port = $RP
open_door = false
[[tokens]]
id = "rates"
secret = "$TOKEN"
scopes = ["read", "operate", "admin"]
EOF

CORE=""
PUB=""
cleanup() {
  [ -n "$PUB" ] && kill "$PUB" 2>/dev/null
  [ -n "$CORE" ] && kill "$CORE" 2>/dev/null
  wait 2>/dev/null
  rm -rf "$WORK"
}
trap cleanup EXIT

export GODWINMIX_HOME="$WORK/home" GODWINMIX_PLUGINS_DIR="$WORK/plugins"
export GODWINMIX_URL="$BASE" GODWINMIX_TOKEN="$TOKEN"
rpc() { "$GMX" ctl rpc "$1" "$2"; }
up() { curl -fsS --max-time 2 "${AUTH[@]}" "$BASE/api/v1/core/status" >/dev/null 2>&1; }

start_core() {
  "$GMX" --config "$WORK/godwinmix.toml" >>"$WORK/core.log" 2>&1 &
  CORE=$!
  # A first start measures the machine for the encoder governor, which
  # takes a while on a busy one.
  for _ in $(seq 1 240); do up && return 0; sleep 0.5; done
  echo "the core did not come up: $(tail -3 "$WORK/core.log")" >&2
  exit 1
}

start_core
"$GMX" plugin add "$REPO/plugins/ingest" >"$WORK/plugin.log" 2>&1 || { echo "plugin add failed: $(tail -3 "$WORK/plugin.log")" >&2; exit 1; }
# The default channel is made at a start that finds the plugin installed.
kill "$CORE"; wait "$CORE" 2>/dev/null
start_core
KEY="$(rpc channel.key.add '{"channel":"live","label":"rates"}' | python3 -c 'import json,sys;print(json.load(sys.stdin)["key"]["secret"])')"
[ -n "$KEY" ] || { echo "no key for the default channel" >&2; exit 1; }

# The average luma of the programme now, 0 when there is no snapshot.
brightness() {
  curl -fsS --max-time 5 "${AUTH[@]}" "$BASE/api/v1/snapshot/program?force=true" -o "$WORK/p.jpg" 2>/dev/null || { echo 0; return; }
  ffmpeg -hide_banner -loglevel error -i "$WORK/p.jpg" -vf signalstats,metadata=print:key=lavfi.signalstats.YAVG:file=- -f null - 2>/dev/null \
    | sed -n 's/.*YAVG=\([0-9.]*\).*/\1/p' | head -1 | cut -d. -f1
}

failed=0
for rate in $RATES; do
  ffmpeg -hide_banner -loglevel error -re -f lavfi -i "testsrc2=size=640x360:rate=$rate" \
    -f lavfi -i "sine=frequency=440:sample_rate=48000" -t 40 \
    -c:v libx264 -preset ultrafast -tune zerolatency -g 30 -pix_fmt yuv420p -c:a aac -b:a 96k \
    -f flv "rtmp://127.0.0.1:$RP/live/main?psk=$KEY" >"$WORK/pub.log" 2>&1 &
  PUB=$!
  took=no
  for _ in $(seq 1 40); do
    sleep 0.5
    if rpc program.take '{"source":"live-main"}' >/dev/null 2>&1; then took=yes; break; fi
  done
  best=0
  if [ "$took" = yes ]; then
    for _ in $(seq 1 16); do
      sleep 0.5
      y="$(brightness)"
      [ "${y:-0}" -gt "$best" ] && best=$y
      [ "$best" -gt 40 ] && break
    done
  fi
  kill "$PUB" 2>/dev/null; wait "$PUB" 2>/dev/null; PUB=""
  failures="$(grep -c "feed pipeline failed" "$WORK/core.log")"
  if [ "$took" = yes ] && [ "$best" -gt 40 ]; then
    echo "ok    $rate fps: the programme shows the picture (average luma $best)"
  else
    echo "FAIL  $rate fps: taken=$took, average luma $best, feed failures in the log so far $failures"
    failed=$((failed + 1))
  fi
  rpc program.take '{"source":"black"}' >/dev/null 2>&1 || true
  # Let the stream go before the next rate starts.
  sleep 3
done
exit "$failed"
