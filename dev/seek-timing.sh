#!/bin/sh
# Programme against Preview across a seek, on a real core.
#
# Starts the core in <bin dir> on a loopback port, adds a 1080p H.264 clip with
# its timecode burned in, makes a scene of it, takes it and arms it in Preview,
# lets it play, seeks it, and saves what /mjpeg/program and /mjpeg/preview
# show every second after (dev/seek-timing.py). The pairs are joined into one
# picture, <out dir>/strip.png, a row a second, Programme left, Preview right,
# cut to the timecode. The core's backstop warnings are counted too.
#
# On 0.3.37 Programme stayed on the old position for up to five seconds after
# the seek on a Windows laptop decoding 1080p, and slot-q filled to its
# backstop.
#
# usage: dev/seek-timing.sh <bin dir with godwinmix and gmx> <out dir> [port]
# needs: ffmpeg with libx264 and drawtext, python3, curl.
set -u
B=$1
O=$2
PORT=${3:-18094}
HERE=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$O"
CLIP="$O/tc1080.mp4"
FONT=$(fc-match -f '%{file}' 'DejaVu Sans:bold' 2>/dev/null || echo /usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf)
[ -f "$CLIP" ] || ffmpeg -hide_banner -loglevel error -y \
  -f lavfi -i "testsrc2=size=1920x1080:rate=30" -f lavfi -i "sine=frequency=440:sample_rate=48000" -t 60 \
  -vf "drawtext=fontfile=$FONT:timecode='00\:00\:00\:00':rate=30:fontsize=200:fontcolor=white:box=1:boxcolor=black:x=(w-tw)/2:y=(h-th)/2" \
  -c:v libx264 -preset veryfast -g 60 -bf 2 -pix_fmt yuv420p -c:a aac -movflags +faststart "$CLIP" || exit 1
head -328 "$HERE/../godwinmix.example.toml" | sed "s/^bind = \"0.0.0.0:8080\"/bind = \"127.0.0.1:$PORT\"/" > "$O/core.toml"
"$B/godwinmix" --config "$O/core.toml" > "$O/core.log" 2>&1 &
CORE=$!
trap 'kill $CORE 2>/dev/null; sleep 2; kill -9 $CORE 2>/dev/null' EXIT
export GODWINMIX_URL="http://127.0.0.1:$PORT"
for _ in $(seq 60); do curl -s -m 2 "$GODWINMIX_URL/api/status" >/dev/null && break; sleep 1; done
G="$B/gmx"
"$G" tool add_source "{\"name\": \"clip\", \"uri\": \"file://$CLIP\"}" >/dev/null
for _ in $(seq 30); do "$G" tool list_sources '{}' 2>/dev/null | grep -q '"state": "live"' && break; sleep 1; done
"$G" tool create_scene_from '{"name": "One", "sources": ["clip"]}' >/dev/null
"$G" tool take '{"scene": "One"}' >/dev/null
"$G" tool call_tool '{"name": "arm_preview", "arguments": {"scene": "One"}}' >/dev/null
sleep 6
python3 "$HERE/seek-timing.py" "$GODWINMIX_URL" "$O" "$G" > "$O/pairs.txt" 2>&1
echo "backstop warnings: $(grep -c 'byte or buffer backstop' "$O/core.log")"

# One row a second: Programme left, Preview right, cut to the timecode.
cd "$O" || exit 1
ins=""; fc=""; rows=""; i=0
for t in $(ls ./*-program.jpg | sed 's|^\./||; s/-program.jpg//'); do
  [ -f "$t-preview.jpg" ] || continue
  ins="$ins -i $t-program.jpg -i $t-preview.jpg"
  a=$i; b=$((i + 1))
  fc="$fc[$a:v]scale=480:270,crop=480:70:0:100[p$a];[$b:v]scale=480:270,crop=480:70:0:100[p$b];[p$a][p$b]hstack[r$a];"
  rows="$rows[r$a]"; i=$((i + 2))
done
# shellcheck disable=SC2086
ffmpeg -hide_banner -loglevel error -y $ins -filter_complex "${fc}${rows}vstack=inputs=$((i / 2))" strip.png && echo "wrote $O/strip.png"
