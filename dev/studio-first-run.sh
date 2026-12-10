#!/usr/bin/env bash
# A fresh studio set up from its config, checked against a real core and a
# real RTMP publisher:
#
# * [ingest] advertise_* is what channel.list tells encoders, and no
#   machine address or ingest port leaks into it;
# * [ui] show_ingest_ports = false reaches the client as show_ports: false;
# * [ingest.channel_names] names the default channel and the input its
#   stream becomes;
# * [scenes] auto_add_first_input puts that input into the empty first scene
#   once it goes live.
#
#   dev/studio-first-run.sh                 release binary
#   GMX=target/debug/godwinmix dev/studio-first-run.sh
#
# Needs ffmpeg with libx264 and the ingest plugin staged at plugins/ingest/bin.
set -uo pipefail

REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TARGET="${CARGO_TARGET_DIR:-$REPO/target}"
GMX="${GMX:-$TARGET/release/godwinmix}"
TOKEN="first-run-0123456789abcdef"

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
[ingest]
advertise_rtmp = "rtmp://live.example.com"
advertise_rtmps = "rtmps://live.example.com:1936"
advertise_srt = "srt://live.example.com:9000"
[ingest.channel_names]
live = "Sunday service"
[ui]
show_ingest_ports = false
[scenes]
auto_add_first_input = true
[[tokens]]
id = "first-run"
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
up() { curl -fsS --max-time 2 -H "authorization: Bearer $TOKEN" "$BASE/api/v1/core/status" >/dev/null 2>&1; }
start_core() {
  "$GMX" --config "$WORK/godwinmix.toml" >>"$WORK/core.log" 2>&1 &
  CORE=$!
  for _ in $(seq 1 240); do up && return 0; sleep 0.5; done
  echo "the core did not come up: $(tail -3 "$WORK/core.log")" >&2
  exit 1
}

failed=0
check() { if [ "$2" = yes ]; then echo "ok    $1"; else echo "FAIL  $1: $3"; failed=$((failed + 1)); fi; }

start_core
"$GMX" plugin add "$REPO/plugins/ingest" >"$WORK/plugin.log" 2>&1 || { echo "plugin add failed" >&2; exit 1; }
kill "$CORE"; wait "$CORE" 2>/dev/null
start_core

LIST="$(rpc channel.list '{}')"
echo "$LIST" >"$WORK/list.json"
verdict="$(python3 - "$WORK/list.json" "$RP" <<'PY'
import json, sys
d = json.load(open(sys.argv[1])); port = sys.argv[2]
c = next(c for c in d["channels"] if c["id"] == "live")
servers = [a["server"] for a in c["publish"]["addresses"]] + [c["publish"]["server"]]
text = json.dumps({"publish": c["publish"], "hosts": d["hosts"], "urls": d["rtmp"]["urls"]})
bad = []
if c["publish"]["server"] != "rtmp://live.example.com/live": bad.append("server " + c["publish"]["server"])
if d.get("advertise", {}).get("srt") != "srt://live.example.com:9000": bad.append("advertise " + json.dumps(d.get("advertise")))
if d["hosts"] != ["live.example.com"]: bad.append("hosts " + json.dumps(d["hosts"]))
if ":" + port in text: bad.append("the ingest port shows")
if d.get("show_ports") is not False: bad.append("show_ports is not false")
if c["name"] != "Sunday service": bad.append("name " + c["name"])
print("yes" if not bad else "no " + "; ".join(bad))
PY
)"
check "channel.list advertises the configured addresses, hides the port and names the channel" "${verdict%% *}" "${verdict#* }"

KEY="$(rpc channel.key.add '{"channel":"live","label":"first-run"}' | python3 -c 'import json,sys;print(json.load(sys.stdin)["key"]["secret"])')"
ffmpeg -hide_banner -loglevel error -re -f lavfi -i "testsrc2=size=640x360:rate=25" \
  -f lavfi -i "sine=frequency=440:sample_rate=48000" -t 40 \
  -c:v libx264 -preset ultrafast -tune zerolatency -g 25 -pix_fmt yuv420p -c:a aac -b:a 96k \
  -f flv "rtmp://127.0.0.1:$RP/live/main?psk=$KEY" >"$WORK/pub.log" 2>&1 &
PUB=$!

named=no; placed=no
for _ in $(seq 1 40); do
  sleep 0.5
  rpc source.list '{}' >"$WORK/sources.json" 2>/dev/null
  rpc scene.list '{}' >"$WORK/scenes.json" 2>/dev/null
  named="$(python3 -c 'import json,sys
d=json.load(open(sys.argv[1])); d=d if isinstance(d,list) else d.get("sources",[]); s=[x for x in d if x.get("id")=="live-main"]
print("yes" if s and s[0].get("name")=="Sunday service" else "no")' "$WORK/sources.json" 2>/dev/null || echo no)"
  placed="$(grep -q "live-main" "$WORK/scenes.json" 2>/dev/null && echo yes || echo no)"
  [ "$named" = yes ] && [ "$placed" = yes ] && break
done
check "the stream's input is named Sunday service" "$named" "$(head -c 300 "$WORK/sources.json")"
check "the first input went into the empty first scene" "$placed" "$(head -c 300 "$WORK/scenes.json")"
exit "$failed"
