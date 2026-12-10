#!/usr/bin/env bash
# [runtime] lazy_media against a real core, a real RTMP publisher and the
# process table:
#
# * idle, no show process runs and no encoder calibration has started;
# * an RTMP publish wakes the show, and its picture reaches the programme;
# * once the publisher has gone for the linger time, the show is stopped.
#
# It prints the idle footprint (resident memory and threads of the core and
# its children) and the time from the publisher starting to the programme
# showing its picture.
#
#   dev/lazy-media.sh                       release binary
#   GMX=target/debug/godwinmix dev/lazy-media.sh
#
# Linux only (it reads /proc). Needs ffmpeg with libx264 and the ingest plugin
# staged at plugins/ingest/bin.
set -uo pipefail

REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TARGET="${CARGO_TARGET_DIR:-$REPO/target}"
GMX="${GMX:-$TARGET/release/godwinmix}"
TOKEN="lazy-media-0123456789abcdef"
LINGER=10

[ -d /proc/self ] || { echo "skipped: no /proc"; exit 0; }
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
mkdir -p "$WORK/home" "$WORK/plugins" "$WORK/media"
cat >"$WORK/godwinmix.toml" <<EOF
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
[runtime]
lazy_media = true
lazy_media_linger_seconds = $LINGER
[[tokens]]
id = "lazy"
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
# Any answer from the station, even "no show running", means it is up.
up() { curl -sS --max-time 2 -o /dev/null "$BASE/" 2>/dev/null; }
start_core() {
  "$GMX" --config "$WORK/godwinmix.toml" >>"$WORK/core.log" 2>&1 &
  CORE=$!
  for _ in $(seq 1 240); do up && return 0; sleep 0.5; done
  echo "the core did not come up: $(tail -3 "$WORK/core.log")" >&2
  exit 1
}
descendants() { echo "$1"; for c in $(pgrep -P "$1"); do descendants "$c"; done; }
# "<MB> <threads> <shows>" for the core and every process under it.
footprint() {
  local kb=0 th=0 shows=0
  for p in $(descendants "$CORE"); do
    kb=$((kb + $(awk '/VmRSS/{print $2}' /proc/$p/status 2>/dev/null || echo 0)))
    th=$((th + $(awk '/Threads/{print $2}' /proc/$p/status 2>/dev/null || echo 0)))
    tr '\0' ' ' </proc/$p/cmdline 2>/dev/null | grep -q -- "--show " && shows=$((shows + 1))
  done
  echo "$((kb / 1024)) $th $shows"
}

failed=0
check() { if [ "$2" = yes ]; then echo "ok    $1"; else echo "FAIL  $1: $3"; failed=$((failed + 1)); fi; }

start_core
# The key is made over the API, which wakes the show for a moment: the
# plugin is added, then the core is started again so the default channel is
# made, and the key is added after that.
"$GMX" plugin add "$REPO/plugins/ingest" >"$WORK/plugin.log" 2>&1 || { echo "plugin add failed" >&2; exit 1; }
kill "$CORE"; wait "$CORE" 2>/dev/null
start_core
KEY="$(rpc channel.key.add '{"channel":"live","label":"lazy"}' | python3 -c 'import json,sys;print(json.load(sys.stdin)["key"]["secret"])')"
sleep $((LINGER + 15))

read -r mb th shows <<<"$(footprint)"
echo "idle with lazy_media: ${mb} MB resident, ${th} threads, ${shows} show process(es)"
check "idle, no show process runs" "$([ "$shows" = 0 ] && echo yes || echo no)" "$shows running"
check "idle, the encoder calibration has not started" "$(grep -q "calibration done" "$WORK/core.log" && echo no || echo yes)" "$(grep -m1 "calibration done" "$WORK/core.log")"

T0=$(date +%s%N)
ffmpeg -hide_banner -loglevel error -re -f lavfi -i "testsrc2=size=640x360:rate=25" \
  -f lavfi -i "sine=frequency=440:sample_rate=48000" -t 60 \
  -c:v libx264 -preset ultrafast -tune zerolatency -g 25 -pix_fmt yuv420p -c:a aac -b:a 96k \
  -f flv "rtmp://127.0.0.1:$RP/live/main?psk=$KEY" >"$WORK/pub.log" 2>&1 &
PUB=$!
seen=""
taken=no
for _ in $(seq 1 300); do
  if [ "$taken" = no ]; then
    rpc program.take '{"source":"live-main"}' >/dev/null 2>&1 && taken=yes
  fi
  if [ "$taken" = yes ] && curl -fsS --max-time 2 -H "authorization: Bearer $TOKEN" "$BASE/api/v1/snapshot/program?force=true" -o "$WORK/p.jpg" 2>/dev/null; then
    y="$(ffmpeg -hide_banner -loglevel error -i "$WORK/p.jpg" -vf signalstats,metadata=print:key=lavfi.signalstats.YAVG:file=- -f null - 2>/dev/null | sed -n 's/.*YAVG=\([0-9]*\).*/\1/p' | head -1)"
    if [ "${y:-0}" -gt 40 ]; then seen=$(( ($(date +%s%N) - T0) / 1000000 )); break; fi
  fi
  sleep 0.05
done
check "a publish wakes the show and its picture reaches the programme" "$([ -n "$seen" ] && echo yes || echo no)" "nothing after 15 s"
[ -n "$seen" ] && echo "first programme picture ${seen} ms after the publisher started"

kill "$PUB" 2>/dev/null; wait "$PUB" 2>/dev/null; PUB=""
stopped=no
for _ in $(seq 1 $((LINGER + 30))); do
  sleep 1
  read -r mb th shows <<<"$(footprint)"
  [ "$shows" = 0 ] && { stopped=yes; break; }
done
check "the show stops once the stream has been gone for the linger time" "$stopped" "$shows still running"
exit "$failed"
