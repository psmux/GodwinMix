# How far behind each way of watching is

A channel's watch page can play a link four ways (`docs/how-to/choose-a-delivery-way.md`).
This page is what each one costs in delay, measured glass to glass, and why.

## How it was measured

Glass to glass means from the moment a frame is made to the moment a browser
shows it. `crates/godwinmix/examples/clock_source.rs` paints the time it made
each frame into the top of the picture as 48 cells (44 bits of milliseconds
and a 4 bit check), encodes it with x264 (ultrafast, zerolatency, no B frames,
a keyframe a second, 1280x720 at 30 fps, 2.5 Mb/s) with AAC sound, and
publishes it over RTMP into a channel on a station, as OBS would. The station
serves the channel's watch link every way.

The watch page with `?bench=1` (`ui/watch/bench.js`) reads the cells back off
every frame it shows: off the canvas for the fast mode, and off the `<video>`
at the time `requestVideoFrameCallback` says the frame reaches the screen for
the others. It subtracts the painted time from the server's clock, which the
page learns from `/watch/clock` (the source runs on the server's machine, so
that is the source's clock too). A frame whose check does not add up is
thrown away. `dev/latency/run.mjs` opens the page in Chrome for each way,
drops the first 8 to 10 seconds, records 60 seconds (about 1800 frames) and
prints the median and 95th percentile.

* Server: Windows 11, 16 cores, a debug build of this branch, GStreamer 1.28.6.
* Loopback: Chrome 158 headless on the same machine.
* LAN: Chrome headless on a second Windows machine on the same wired network
  (192.0.2.x in the examples), through a plain TCP relay on the server for
  HTTP and WebSockets (a firewall on the server admitted node only), WebRTC
  media straight to the station.
* Link: `hls://?segment_ms=1000&part_ms=200`, then `part_ms=100`.

## The numbers

Milliseconds, glass to glass, 60 seconds per way.

| Way | Loopback median | Loopback p95 | LAN median | LAN p95 | Target |
|---|---|---|---|---|---|
| Fast | 54.5 | 61.5 | 57.3 | 66.3 | under 120 |
| WebRTC | 69.7 | 80.7 | 67.4 | 76.2 | under 200 |
| LL-HLS, 200 ms parts, 0.6 s hold back | 905 | 907 | 880 | 889 | under 1500 |
| LL-HLS, 100 ms parts, 0.3 s hold back | 410 | 420 | 472 | 1821 | under 1500 |
| LL-HLS, 100 ms parts, 0.45 s hold back (shipped) | | | 644 | 660 | under 1500 |
| HLS (1 s segments, hls.js defaults) | 3130 | 3137 | 2878 to 3125 (two runs) | 2879 to 3126 | |

A second LAN run of the fast mode and WebRTC, with 100 ms parts on the link,
gave Fast 60.0 / 68.0 and WebRTC 57.6 / 74.2: on a LAN the two are within
a few ms of each other run to run, and both far under their targets.

Every target was met. The one LL-HLS setting that missed (a 0.3 s hold back,
p95 1.8 s across the LAN) did so because one late part stalled playback and
hls.js then sat two seconds back for most of the minute; the page now holds
back 0.45 s at least and catches up at up to 1.3 times speed, which held
0.64 s with no stall. The LAN adds almost nothing on a wired network: the
numbers are within the run to run spread of the loopback ones (a few ms).

For comparison, the figures publicly reported for these protocols in general
use, not measured here:

| Protocol | Typical delay reported |
|---|---|
| HLS with 6 s segments and default players | 15 to 30 s |
| HLS tuned with short segments | 3 to 6 s |
| LL-HLS as deployed through CDNs | 2 to 5 s |
| WebRTC over the internet | 200 to 500 ms |
| WebSocket delivery with a browser side decoder | 100 to 300 ms |

## Time to first picture

How long a viewer who opens the watch page waits for the first frame, from
the page's navigation to the first frame whose painted clock could be read.
`dev/latency/first.mjs` opens the page again and again in Chrome, with the
clock source sending a keyframe every 2 s (a common encoder default) and
joins spread at random across the keyframe interval. A debug build on one
machine, in ms:

| Who joins | Before | After |
|---|---|---|
| Fast, the first viewer of a link (its pipeline built for them), 8 joins | median 1496, 1103 to 2268 | median 501, 428 to 644 |
| Fast, while another viewer keeps the pipeline built, 5 joins | median 97 | median 105 |
| WebRTC, while the pipeline is built, 5 joins | median 1926 | median 1851, 571 to 3398 |
| WebRTC, the first viewer of a link, 5 joins | not measured | median 3810, 3734 to 5361 |

The first viewer used to wait for the encoder's next keyframe: up to the
whole interval, 2 s here, on top of loading the page. A station passes the
encoder's stream through and cannot ask it for a keyframe, so the watch
link now keeps the picture since its newest keyframe while nobody watches
it by WebRTC or Fast, and hands that group to the pipeline when the first
such viewer builds it. Fast decodes the group at once and draws its last
frame, then plays on. Measured at the socket, the first keyframe reached a
new Fast viewer 577, 1673 and 1665 ms after it connected before, and 42, 8
and 6 ms after. What is left, about 450 ms, is the page itself: loading its
modules, opening the socket and starting the decoder.

Keeping the group costs a reference to each frame the packager already
holds, one keyframe interval of the stream's memory at most (600 frames),
and nothing while somebody watches, since the pipeline keeps its own.

A `whep/output` of a show is fed by an encoder the mixer runs, so a Fast
viewer who joins it with no keyframe kept asks that encoder for one, the
same way a WebRTC viewer's PLI does.

WebRTC still waits for the next keyframe: the group cannot be sent to a
viewer whose connection is not up yet, and the browser decodes nothing
before a keyframe. The way to shorten it is a shorter keyframe interval at
the encoder; at 1 s the wait is half what it is above. The first WebRTC
viewer of a link waits longer still, 3.8 s here: building the pipeline,
the offer and answer, ICE and DTLS all come before that keyframe wait, and
none of it was looked into for this.

## Where the time goes

**Fast, about 55 ms.** Encoding one 720p frame with x264 zerolatency, the
RTMP hop into the ingest plugin, the relay and the packager reading FLV,
one parse and an appsink in the watch link's pipeline, a WebSocket hop from
the packager through the station, WebCodecs decoding, and the wait for the
screen's next refresh (up to 16.7 ms at 60 Hz). Nothing waits on purpose: no
jitter buffer, no reordering, the frame is drawn in the decoder's callback.
A viewer that falls more than half a second behind asks for the next
keyframe and starts from there.

**WebRTC, about 70 ms.** The same path to the watch link's pipeline, then RTP
packetising, SRTP, and the browser's jitter buffer, held to its minimum with
`jitterBufferTarget = 0` and `playoutDelayHint = 0`. The 10 to 15 ms over the
fast mode is that buffer and the packetising. On a network that loses
packets WebRTC asks for them again (NACK); the fast mode rides TCP, which
does the same at the cost of a stall, and then skips to a keyframe if the
stall left it behind.

**LL-HLS, 0.4 to 0.9 s.** A part is published only when it is complete, so
a frame waits up to one part length on the server; the player's blocking
playlist reload and the part fetch cost a round trip each; and hls.js holds
back a set distance from the live edge so that a late part does not stall
playback. That hold back is most of it: three parts. With 200 ms parts it is
0.6 s and the result was 0.9 s; with 100 ms parts and a 0.3 s hold back the
result was 0.41 s on loopback but stalled once across the LAN, so the page
holds back 0.45 s at least: 0.64 s across the LAN. Shorter parts mean more requests
per viewer per second (ten at 100 ms), which a CDN handles and a station
serving a few hundred viewers itself also does.

**HLS, about 3 s.** hls.js plays three segments behind the live edge by
default, three seconds with one second segments. Longer segments, the usual 2
to 6 s, multiply that.

## What fell short, and what is open

* The page's own "behind" figure is measured from the moment a frame reached
  the server, not from the camera, so it reads lower than these numbers by
  the encoder and the hop into the station (about 50 ms here). For HLS it is
  taken from the playlist's `PROGRAM-DATE-TIME`. It is there so a viewer can
  compare ways, which it does.
* The fast mode needs a secure page (HTTPS, or `localhost`) for WebCodecs.
  On plain `http://` from another machine the page plays WebRTC instead; the
  bench told Chrome to treat the test address as secure.
* A new WebRTC viewer of a channel waits for the encoder's next keyframe (a
  `whep/output` forces one). With a keyframe a second that is up to a second
  of black before the first picture, not added delay once playing. Fast no
  longer waits: see Time to first picture above.
* WebTransport was not built: the server has no HTTP/3 stack today, and the
  WebSocket path already lands within a frame or two of the screen's refresh.
* The bench numbers are from a debug build on a wired LAN. A release build
  and a lossy Wi-Fi link were not measured.
