# Choose how viewers watch a channel

A channel's watch link can reach a browser four ways. The watch page picks
the fastest one the browser and the link allow, and a viewer can pick another.

| Way | How far behind, on a LAN | What it costs the server | Reaches |
|---|---|---|---|
| Fast | about 0.05 to 0.1 s | one WebSocket and one copy of each frame per viewer, no encoding | Chrome, Edge and Firefox with WebCodecs |
| WebRTC | about 0.07 to 0.15 s | an encrypted session per viewer, 50 at most per link | every current browser |
| LL-HLS | about 0.65 s with 100 ms parts, 0.9 s with 200 ms | plain HTTP, cached like any file | every current browser, CDNs |
| HLS | about 3 s | plain HTTP | everything |

`docs/explanation/delivery-latency.md` has the measured numbers and what
makes up each one.

## As the operator

### Choose the ways a link offers

In the operator UI, open the channel's Watch link tile (or add one). Under
**Ways viewers can watch**, tick Fast, WebRTC, LL-HLS and HLS as you want
them, with the delay each costs beside it; a way this build cannot carry is
greyed out. With LL-HLS ticked, set the part length, 100 to 333 ms. The
line under them says how often the encoder sends a keyframe, once it is
sending. Press **Save the ways**; a viewer who opens the page after that gets
them.

From the command line, send the ways to `channel.destination.set`. The rest
of the link's address stays as it is:

```sh
gmx ctl channel.destination.set '{"id": "sunday", "destination": "watch-link",
  "ways": ["webrtc", "llhls", "hls"], "part_ms": 200}'
```

The ways ride on the watch link's address, beside its other settings, so a
whole address does the same. Leave `ways` out and every way this build
carries is offered:

```sh
gmx ctl channel.destination.set '{"id": "sunday", "destination": "watch-link",
  "server": "hls://?ways=webrtc,llhls,hls&segment_ms=1000&part_ms=200"}'
```

The words are `fast`, `webrtc`, `llhls` and `hls`. HLS is always offered:
it is what every other way falls back to. A way left out is refused at the
server too, not only hidden on the page.

WebRTC and Fast need GStreamer's WebRTC elements (`webrtcbin`, `nicesrc`).
A build without them offers LL-HLS and HLS only, and the page says nothing
about the other two.

### Tune it for the lowest delay

* **Keyframe interval.** Set the encoder publishing to the channel to a
  keyframe every second (in OBS: Keyframe Interval 1). A new WebRTC viewer
  waits for the next keyframe, an HLS segment can only start on one, and
  LL-HLS with one second segments needs them that often. Fast mode starts a
  viewer on the newest keyframe the link has kept, so it does not wait, even
  when nobody was watching before. The link's tile in the operator UI shows
  the interval the encoder is sending.
  A station passes a channel's video through as the encoder made it, so the
  interval is the encoder's to set, not the channel's. A show made in the
  mixer sets its own with `program.keyframe_interval_secs` (Settings,
  Program, Keyframe interval): 1 to 10 s, 2 by default, 1 for the least
  delay.
* **Segment and part length.** For LL-HLS, `segment_ms=1000&part_ms=100`
  for the least delay (about 0.65 s), or `part_ms=200` for half the requests
  per viewer (about 0.9 s). Parts may be 100 to 333 ms and at most half a
  segment. A link that offers LL-HLS and names no part length gets 333 ms.
  The watch page holds hls.js three parts behind the live edge, 0.45 s at
  least.
* **No B frames** at the encoder. GodwinMix's own encoders never make them;
  check OBS's x264 options (`bframes=0`) or use a hardware encoder's low
  latency preset.

Nothing is encoded again for WebRTC or Fast: the picture is the encoder's own,
and the sound is made Opus once for every viewer of the link. The pipeline
that does this is built when the first WebRTC or Fast viewer arrives and
taken down a minute after the last one leaves.

### What a viewer needs

The same watch link and key as HLS. The page asks:

| Address | What it is |
|---|---|
| `/watch/ways/<channel>/<link>` | the ways offered and the part length, no key needed |
| `/hls/channel/<channel>/<link>/index.m3u8?key=` | HLS and LL-HLS |
| `/whep/channel/<channel>/<link>?key=` | WebRTC (WHEP, `POST` the offer) |
| `/fast/channel/<channel>/<link>?key=` | Fast (a WebSocket) |
| `/watch/clock` | the server's clock, for the delay the page shows |

WebRTC media uses UDP ports the system picks, so a firewall between the
viewer and the station must let UDP through, or a TURN server must be set
(`docs/how-to/watch-over-webrtc.md`). Fast and the HLS ways use the control
port only.

## As the viewer

The control under the player says which way is playing and lets you pick
another: **Auto**, **Fast**, **WebRTC**, **LL-HLS** or **HLS**. Your pick is
remembered in this browser. Beside it, the page shows how far behind the
server's clock the picture on your screen is, for example `0.08 s behind`.

Auto tries Fast, then WebRTC, then LL-HLS, then HLS. If the way you picked
cannot play (the browser has no WebCodecs, the network blocks WebRTC, the
codec is one the browser cannot decode) the page goes on to the next slower
way by itself and says so under the player. It does not go back to a faster
way on its own; when the network comes back (the browser reports it is
online again) it starts over from your pick, as it does when you pick again.

In Fast mode the sound starts on the first click on the picture, because
browsers keep a page silent until it is touched.

Fast needs the page served over HTTPS (or opened on the station's own
machine as `localhost`): browsers give WebCodecs and AudioWorklet to secure
pages only. On plain `http://` from another machine Auto skips Fast and plays
WebRTC. Put the station behind a reverse proxy with a certificate
(`docs/how-to/reverse-proxy.md`) to offer Fast to everyone.

### For an embed

Add `mode` to the watch page's address to choose the way for everyone who
opens it, whatever they picked before:

```html
<iframe src="https://example.com/watch/?channel=sunday&link=watch-link&key=...&mode=webrtc"
        allow="autoplay; fullscreen" style="width:100%;aspect-ratio:16/9;border:0"></iframe>
```

`mode` takes `auto`, `fast`, `webrtc`, `llhls` or `hls`.

## Measure it yourself

`dev/latency/` stands up a station with a channel fed by a clock source and
measures each way in Chrome:

```sh
cargo build -p godwinmix --bin godwinmix --example clock_source -p gmx-ingest
node dev/latency/station.mjs --bind 0.0.0.0 --port 8790      # prints the watch address
node dev/latency/run.mjs --url 'http://192.0.2.10:8790/watch/?channel=bench&link=watch-link&key=...' --secs 60
```

Run `run.mjs` on a second machine to measure across the network. It prints
the median and 95th percentile per way.
