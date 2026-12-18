# Where GodwinMix stands

## Low latency watching, 2026-12-18

**Built, on `feat/low-latency-delivery`.** A channel's watch page plays four
ways and picks the fastest that works: Fast (encoded frames over a WebSocket,
WebCodecs, an AudioWorklet), WebRTC (WHEP), LL-HLS and HLS. The picker,
`?mode=`, the remembered pick and the fallback are in `ui/watch/`; the
server side is `whep/fast` and `whep/live` in the core, the packager's
`live` slot and the station's `/whep/channel/...` and `/fast/channel/...`
routes, admitted with the link's HLS key. A link's address chooses its ways
(`ways=`) and part length (`part_ms=`). How to set it up:
`docs/how-to/choose-a-delivery-way.md`.

**Measured,** glass to glass with a clock painted into the picture
(`dev/latency/`), 60 s per way, a debug build, 720p30 with a keyframe a
second. Median and p95 in ms:

| Way | Loopback | LAN, second machine |
|---|---|---|
| Fast | 54.5 / 61.5 | 57.3 / 66.3, again 60.0 / 68.0 |
| WebRTC | 69.7 / 80.7 | 67.4 / 76.2, again 57.6 / 74.2 |
| LL-HLS, 200 ms parts | 905 / 907 | 880 / 889 |
| LL-HLS, 100 ms parts (shipped hold back 0.45 s) | 410 / 420 at 0.3 s | 644 / 660 |
| HLS, 1 s segments | 3130 / 3137 | 3125 / 3126, again 2878 / 2879 |

Every target (Fast under 120, WebRTC under 200, LL-HLS under 1500) held.
LL-HLS at a 0.3 s hold back stalled once across the LAN (p95 1821), so the
page holds back 0.45 s at least. Why each way costs what it does:
`docs/explanation/delivery-latency.md`.

**Found on the way.** With NACK on, webrtcbin answered with
`a=ssrc-group:FID 0 <rtx>`: the payloader's SSRC was not known yet, and
Chrome decoded every frame into a stream no track showed (`readyState` 0).
Each viewer's payloader now gets a random SSRC that the codec preferences
name too.

**Tests.** `cargo test -p godwinmix --lib --examples`: 597 passed (the ways
and the clock source among them). `cargo test -p godwinmix-core --lib`: 1391
passed, 2 failed: an RTSP replug test passed when run again alone, and
`replay::tests::real::a_real_angle_holds_whole_seconds_of_its_source`
fails the same way on the base commit 4dfb99e5, so it is not this branch's.
The ui harness: 1135 passed, 0 failed, 13 of them the watch page's ways.

After the operator UI ways, the first picture work and the merge of the
Linux packaging branch: `cargo test -p godwinmix-core --lib` 1393 passed, 1
failed (the replay test above, also failing on main). `cargo test -p
godwinmix --lib --examples` 603 passed. The ui harness (`dev/ui-tests.sh`)
1144 passed, 0 failed, 9 of them the ways on the watch link's tile; on this
Windows machine the run takes longer than the script's 180 s page limit and
was run with 900. `cargo test -p godwinmix --tests`: 711 passed, 8 failed.
Two were unit tests fixed since (603 pass). `hls_channel` failed under load
and passes alone. Five fail alone on main 4dfb99e5 the same way, so they are
not this branch's: `channel_feed`, `channel_off`, `direct_restart`,
`hls_late_picture` and `hls_picture`, each a relay or a converted stream
that never arrives within its wait on this machine.

**Open.** The fast mode needs HTTPS for WebCodecs on any address but
`localhost`; on plain http the page plays WebRTC. WebTransport is not built.
No release build or lossy Wi-Fi was measured. A new WebRTC viewer of a
channel still waits up to a keyframe interval for its first picture: the
station cannot ask the encoder for one.

**Ways in the operator UI.** A channel's Watch link tile has "Ways viewers
can watch": Fast, WebRTC, LL-HLS and HLS ticked as wanted (HLS always, the
two that need WebRTC elements greyed out on a build without them), each with
the delay it costs, the LL-HLS part length (100 to 333 ms), and the encoder's
keyframe interval with a hint that 1 s is best. Behind it,
`channel.destination.set` takes `ways` and `part_ms` and writes them into
the link's address beside what it already says; the destination answers
`watch {ways, segment_ms, part_ms}`, and a channel stream's video says
`keyframe_ms`, measured by the ingest listener.

**First picture on join.** A watch link keeps the picture since its newest
keyframe while nobody watches it by WebRTC or Fast, and hands it to the
pipeline the first such viewer builds, so Fast draws at once. A Fast viewer
of a `whep/output` with no keyframe kept asks the encoder for one. Measured
with `dev/latency/first.mjs`, 2 s keyframes, a debug build, the first Fast
viewer of a link waited 1496 ms median (1103 to 2268) before and 501 ms
(428 to 644) after, from opening the page to the first frame; at the socket
the first keyframe came 0.6 to 1.7 s after connecting before and within 42
ms after. A joining WebRTC viewer is unchanged, 1.9 s median at 2 s
keyframes. The bench's Chrome now runs with no back and forward cache: with
it, a page left for about:blank kept its WebSocket open and every join after
the first found the pipeline built.

## The Linux packages get WebRTC, CMAF, livesync and dav1d elements, 2026-12-18

Ubuntu and Debian do not package gst-plugins-rs, so until 0.3.39 the Linux
.deb, AppImage and server archives had no `cmafmux`, no `livesync`, no WHIP or
WHEP plugin elements and no `dav1ddec`. The baseline image now builds them:
`dev/linux-baseline/build-gst-plugins-rs.sh` compiles dav1d 1.5.5 and, from the
gst-plugins-rs tag `gstreamer-1.28.10`, rswebrtc (WHIP and WHEP signallers only,
rustls on ring), webrtchttp, isobmff (where `cmafmux` lives now), livesync and
dav1d, one cargo run each so every plugin asks for the oldest GStreamer it can.
GStreamer in the image moves from 1.28.9 to 1.28.10. libnice, DTLS, SRTP and
`webrtcbin` were already in the runtime and stay required.

* The .deb and the AppImage carry them in the trimmed runtime;
  `bundle-gstreamer.sh --rust-plugins` fails a baseline build without them.
* The server archives carry them in `gstreamer-1.0/` beside the mixer, which
  the mixer adds to GST_PLUGIN_PATH. On the system's GStreamer each loads from
  its own minimum: `livesync` and `dav1ddec` from 1.20, WHIP and WHEP from 1.22,
  `cmafmux` from 1.26. So on Ubuntu 22.04 (1.20) the archive's server still
  lacks WHIP, WHEP and `cmafmux`, on Debian 12 (1.22) and Ubuntu 24.04 (1.24)
  it lacks `cmafmux`, and on Debian 13 it has all of them. `whep/output` uses
  `webrtcbin`, which needs `gstreamer1.0-nice` on the server; the docs now say
  to install it, and `ca-certificates`, without which `whepclientsrc` panics
  when it is created. The .deb now depends on `ca-certificates`.
* `dev/check-bundled-elements.sh` makes `webrtcbin`, the nice, DTLS and SRTP
  elements, the four WHIP and WHEP elements, `cmafmux`, `livesync` and
  `dav1ddec`, then runs livesync into cmafmux and svtav1enc into dav1ddec. The
  compat matrix (Ubuntu 22.04 and 24.04, Debian 12 and 13, amd64 and arm64)
  runs it on the installed .deb, the unpacked AppImage and the server archive
  on the distribution's GStreamer; the 1.20 server job runs it too, and the
  Nehalem job makes the new elements under QEMU.
* The Collect step copied linuxdeploy's two AppImages into the artifact along
  with GodwinMix's, and v0.3.39 published three linuxdeploy files as release
  assets. It now takes GodwinMix's AppImage only.

Sizes, 0.3.39 against this branch (MB as the workflow prints them, the
packages in bytes / 10^6):

| | amd64 before | amd64 after | arm64 before | arm64 after |
|---|---|---|---|---|
| trimmed runtime | 148.6 | 169.2 | 124.9 | 141.5 |
| .deb | 299.4 | 308.4 | 301.9 | 309.8 |
| AppImage | 336.0 | 344.7 | 332.8 | 340.0 |
| server archive | 32.4 | 41.2 | 30.3 | 37.8 |

The Linux runtime budget in linux-packages.yml is 175 MB, up from 160: the
new plugins and libdav1d are 21 MB (rswebrtc 9.4, webrtchttp 6.0, libdav1d
2.8, isobmff 1.4, livesync 0.6, dav1d 0.5). The official Windows and macOS
runtimes already carry the Rust plugins inside 160.

Still open: the container image (Debian 13's GStreamer 1.26) carries no
gst-plugins-rs, so it has no WHIP or WHEP plugin elements, `livesync`,
`cmafmux` or `dav1ddec`.

## An intermittent heap corruption on Windows, 2026-10-29

**Found, 2026-10-30.** With Windows Error Reporting set to keep full dumps
(`HKLM\SOFTWARE\Microsoft\Windows\Windows Error Reporting\LocalDumps`,
`DumpType` 2), one run of the core suite left five dumps (the core library,
`overlay`, `encoder_late`, `recording_live`, `virtual_set`). All five stop in
the same place: `catalogue::preload::load` loads the qsv plugin,
`gst_plugin_qsv_register` opens oneVPL (`libmfx64_gen`), and releasing a D3D11
decode context frees memory inside the Intel driver (`igd11dxva64`,
`igddxvacommon64`) that fails the heap check. No other thread was in
GStreamer or in GodwinMix. The fix ranks `h264-qsv` under Media Foundation in
`codecs.toml`, so nothing loads the qsv plugin unless the config asks for it.
`late_start` crashed 9 times in 30 before and none in 20 after. The notes
below are what was known before the dumps.

Found while testing 0.3.21 on the Zenbook Duo (Core Ultra 9 285H, Arc 140T,
Windows 11), and present in 0.3.20 as well: about one run in five, a process
that starts the engine ends with `0xc0000374` (STATUS_HEAP_CORRUPTION).

* `cargo test -p godwinmix-core --test embed` crashed 1 run in 5 at the 0.3.20
  commit (fe1bd38a) and at every wave 2 merge point tried, so it is not from
  wave 2. The whole core library and five integration targets that start a
  mixer (`embed`, `no_libav`, `overlay_html`, `overlay_template`,
  `virtual_set`) crashed the same way in one full run.
* A station started on a fresh folder lost its show once, 1.6 s after start,
  just after "selected codec backends from the catalogue" and while the
  station was calibrating the encoders. The station started it again at once
  and nothing else was lost.
* The installed desktop app's log on the same machine, a week of use, has no
  such exit. It calibrated once and keeps the result, which fits a guess that
  two threads opening the Windows hardware encoders (Media Foundation, Quick
  Sync, D3D11) at once is the trigger. The `embed` test does not calibrate, so
  that guess does not explain everything.
* Under full page heap (`gflags /p /enable <test>.exe /full`) and `cdb` it did
  not happen in six runs. Next: more runs under page heap, the catalogue's
  encoder probe serialised, and the probe run alone in a loop.

## What CI failed on main after the transitions merge, 2026-10-06

Branch `fix/ci-main`, draft pull request #2, from main at `d5bcb319`. The
build and platforms runs for `2b869013` were red on every platform. Each
failure below says what it was, what changed, and how it was checked.

**An import with nothing else running panicked.** `fx.import` of a shader
draws its preview strip, the strip asks whether GL runs, and the GL probe
built a `VideoInfo` before anything had started GStreamer. The probe and
`Gl::start` now start GStreamer themselves. The test that found it
(`a_shader_with_a_uniform_and_no_default_is_refused_by_name`) is the only
one in the file that never called `gst::init`, which is how the import path
got exercised cold.

**The GPU shader test failed where there is no GPU.** On the no GPU Linux job
and the Windows runner `glupload` builds and then never answers. The probe
already treated that as no GL (three seconds without an answer), but the
test started GL directly and asserted on it. It now asks the probe first; where
the probe says no, it prints why it skipped the GPU half and checks what a
take really runs there, the software version through `ShaderMix`.

**A shader take on macOS looked like a cut, and it was the test.** On the
macOS runner `glitch-slice` showed the old scene at every look and then the
new one. It looked like the GPU, and three rounds went into the GPU path:
`ShaderMix` draws the software version (or a dissolve) until the GPU has
answered and whenever its newest answer is more than three frames old; the
GL appsrc keeps one frame and drops the older (`leaky-type=downstream`);
the GL probe asks two progress values on one pipeline and checks both
answers; and each shader is asked once, at the canvas size, to draw
progress 0.5 before a take uses the GPU (`probe::moves`), falling back to
the software way when it draws the old picture alone. `Gl`'s answer
handling moved to `gl_answers.rs`. None of that changed the macOS result,
and with shaders forced onto the CPU there it looked the same, so it was
never the GPU. The test looked at three points, and `glitch-slice` changes
each of its 24 bands over at a moment from a sine hash, which is not the
same to the last bit on every CPU: on the Apple silicon runner the three
bands those points sat in changed at nearly one moment, between two looks.
The test now looks at one point in every band. The GPU changes stay: they
are each a real guard (a slow or wrong GPU now shows the software
transition rather than a frozen old picture), and this laptop's GPU passes
all of them.

**The Icecast sender could die before its first sample.** The diagnostics
added on this branch showed it on a macOS runner: 108,552 bytes of programme
read, every pad linked and with caps, nothing sent, no error. The sender
thread was started before the pipeline, and an appsink that has not started
answers `is_eos` with true, so a thread that asked first took that for the
end and left. It now starts after the pipeline plays, and believes `is_eos`
only while the sink is playing. A race of that kind fits what the runs
showed: one of the two sender tests in a run, never the same one, and only
on Unix runners. Icecast health now says which side it waits for before the mount is
dialled, and `stats` carries `bytes_received`. `mount.rs` was split
(`mount_http.rs`) to stay under 150 lines.

**A source live on sound alone was never judged stalled.** The stall storm
test's diagnostics read "the last picture was None ms ago and the source
reads Live": on a loaded runner the test source went live on its first sound,
the test paused it before its first picture, and `is_stalled` only ever
looked at the picture. A source that sends only sound and then stops was
never restarted either. `SourceHealth::is_stalled` now uses the sound for a
source that has sent no picture yet; `state::tests` has the case.

**The RIST output test's receiver was the fault.** It decoded with
`caps=video/x-raw(ANY)`, so the decoded sound had nowhere to go and its
unlinked pad stopped the receiver after one to three frames ("streaming
stopped, reason not-linked" from `rist_rtp_udpsrc0`, on Windows and macOS).
Before the receiver listened on 127.0.0.1 it showed nothing at all on
Windows, so it listens there now, as the carriage test that never failed
does. The receiver now sends each stream to a sink of its own, linked in a
`pad-added` handler (the launch parser's delayed linking left one pad
unlinked on macOS); a launch line doing the same over this machine's LAN
address decoded 235 frames in 8 seconds.

**An RTMP output on Windows could not take a byte-stream programme.** On the
Windows runner `output.add` and `output.set` of an RTMP output were refused
now and then: "linking out-...-mux-vq-0 into out-...-mux-0: Pads do not have
common format". Linking against the pad templates alone made the attach
succeed and then no buffer ever reached the output, so that was reverted,
and the link error was made to name both sides instead. The next run said
it: the queue offered `video/x-h264, stream-format=byte-stream` (the form
the programme encoder had settled on with its first consumer) and `flvmux`
takes only `stream-format=avc`. The RTMP output now has its own `h264parse`
(or `h265parse`) in front of the muxer, which converts the one into the
other; the mixer and output tests pass with it here. The test now waits for the first buffer
`GODWINMIX_TIMING_SLACK` times longer, which is fair but does not cure it.

**A remuxed stream lost its last second when it stopped.** The remux size
change test was treated as a timing problem in the last round and again on
this branch; with the wait raised to six seconds a Linux runner still wrote
0 of the 45 pictures after the size change, and Windows 20. Printing what
the file held just before the end of stream answered it: 8 of the 45. The
rest sat in `matroskamux`'s open cluster, which is written when the next
cluster starts or the stream ends, and `Remux::drop` sent the end of stream
and set the pipeline to NULL straight after it. Here the end of stream won
that race; on a loaded runner NULL did, and no wait before the drop could
help. `drop` now waits up to three seconds for the end of stream to reach
the sink (the bus watch records it) before it stops the pipeline. Any
relayed or listening RTMP source that ends had the same loss.

**A direct input could wait for good on a sender restarted with a new
layout.** On macOS the gst restart test's third sender (new PIDs, program
7) was running, the input read its program and 2.3 Mbit/s, and gave no
frame for 35 s, in most macOS runs of this branch. The new streams stood by
for the old ones' pads to go, and on that runner the old pads were never
removed. A stream standing by with buffers to give now takes its slot when
the holder has given nothing for two seconds (`streams::claim_if_quiet`,
with a unit test); a second stream in a live program, whose holder keeps
giving, still stands by.

**The RIST input test read the stats too early.** Its keyframes had
arrived; the stats, published once a second, still said connecting. It now
waits for both.

**DASH pull on macOS is left out, with the reason printed.** On every macOS
run the DASH half stayed connecting with no error. Here, with ffmpeg 9.0.2
writing the same live DASH, a trace showed `dashdemux2` fetch four segments,
then fetch the manifest every second and never ask for a segment again,
while `dashdemux` on the same server took 680 buffers in 15 seconds. The
macOS runner has Homebrew's ffmpeg 9.0.1. That is the demuxer and this
encoder, so the test skips DASH on macOS and says so; HLS is still checked.
Whether the ingest should prefer `dashdemux` for live DASH is open. The
test also gives ffmpeg a forward slash path, since on Windows its DASH muxer
wrote the segments into the working directory.

**Tests that asked too much of a shared runner.** The fx take tests use
`34 ms × 3 × GODWINMIX_TIMING_SLACK`, as the overlay clip test does, and
measure from the take on, printing the worst interval before it. The HEVC
transcode test and the direct plan test read for their window times the
slack. The frame bus sound test uses 100 ms chunks: a reader more than eight
chunks behind skips ahead by design, and with 10 ms chunks a reader held up
80 ms on macOS did. The isolation test accepts the restarted show's
rendition at half to one and a half times its first price (528 against 808
millicores on a Linux runner), which still tells one share from none and from
two. The smoke test expects the 14 standard and 6 minimal MCP tools the
server has had since `call_tool` joined the hot lists.

**More of the same, found on the way.** The two project tests take turns:
they share one secret store on purpose, both make `sunday-service` with
`key-1` in it, and run together one replaced the other's key between its
export and its reveal. The two rung keyframe test compares
keyframes only up to the big rung's last one, since on macOS the small
rung's 5020 ms keyframe had arrived and the big one's not when the lists
were read. The LL-HLS viewer test asks for the master again while it
answers 503, as a player does. The wall test waits for calibration
two minutes times the slack (a three core macOS runner was still calibrating
at two). The mosaic latency test asks `mv-comp` again for two seconds before
it calls a failed latency query a failure, since on Windows a tile was still
attaching when it first asked. The restart tests say whether the sender was
still running when nothing arrived; it was, which led to the stand by fix
above.

**Still open, with what is known.**

* The SRT player test on Windows: the player connects (41 µs round trip)
  and receives nothing, and the hub shows why: the publisher is "live" with
  one reader and 0 bytes, no video and no audio. The SRT connection from the
  test's encoder is accepted and its media never arrives. Other SRT publisher
  tests pass on the same runner. It failed in four Windows mixer jobs in a
  row and then passed in the last three, and passes here three runs in three
  with the SRT tests moved to the LAN address (loopback UDP is broken on this
  machine). The test now waits for the encoder's pictures before the player
  starts and says so when they never come. One guess to check: the
  listener's port is picked by binding and dropping a socket, and on Windows
  a later socket bound to the same port with `SO_REUSEADDR` (as `udpsrc`
  sets it) takes its datagrams.
* `hls_direct` on the Windows runner, three times: the governor refused an
  8 millicore AAC encode for four minutes with 0 to 7 millicores free and
  "not measured yet". The rest of the suite had the four cores. That is the
  governor doing what it says on a full machine; the test would need its
  own machine, or a way to tell the governor it is a test.
* Access violations (0xC0000005) on the Windows platforms runner: the `node`
  test binary twice (after six of seven tests, the seventh being
  `cutting_the_socket_fails_the_sources_and_reconnecting_restores_them`) and
  the core library tests once (after the `node::clock` tests). A native
  crash with nothing printed first, never in the mixer job on the same OS.
  Not looked into; a crash dump from the runner is the next step.
* `switch::a_slow_switch_answers_at_once_and_finishes_as_a_task` on the
  Windows runner, once: the switch task failed with "show quiet is still
  starting after 15 seconds" (`station::relay::START_WAIT`). The error says
  to try again; the task does not, and the test does not either.
* The station tests on the macOS platforms runner in the last two rounds:
  `wall` still calibrating after 360 s (three cores, VideoToolbox listed),
  `orphans` with three show processes still running 15 s after their
  station went, and `switch::compositing_turns_on...` with "the ingest
  plugin, which runs shows without compositing, is not running". All three
  passed on macOS in the rounds before, the station binary took 660 s and
  more, and the job ran past two hours; whether a change on this branch or
  main's merges plays a part was not settled.
* The LL-HLS viewer test on macOS answered 503 for a minute once (the master
  never had segments); it now prints the answer and the output's status.
* The platforms job's limit is now 120 minutes. On 2026-10-07 the Windows
  job passed its tests (46 minutes), the smoke test and the runtime budget,
  and was stopped by the 90 minute limit inside `cargo tauri build`, after
  ten minutes spent installing the Tauri CLI with no cache. macOS jobs ran
  past the limit or lost the runner ("The hosted runner lost communication
  with the server") in most rounds of this branch, which is the runner.
* (Found and fixed.) The Windows headless check of the desktop app failed
  after "every device plugin the app carries is loaded" with no FAIL line.
  With the exit code printed in hex it read "exit code 0x", empty, and the
  step's failure was printed before the check's own output: the app is a
  windowed executable, PowerShell does not wait for one, and
  `$LASTEXITCODE` was never set. The step now runs it with
  `Start-Process -Wait -PassThru` and reads its exit code.

**Diagnostics left in.** The SRT player test prints what libsrt counted on
the player's socket and the hub's side of the stream. An output's link
error names the caps on both sides. The Windows headless check prints its
exit code in hex. The Icecast tests print what the sender saw.

**Where CI stands.** Last full round on `88763161`: build run 37614632790,
platforms run 37614632675. Build: clippy, clients, the no GPU job and the
Linux and Windows mixers pass; the macOS mixer lost its runner. Platforms:
Linux passes everything; Windows failed on one access violation in the core
library tests; macOS ran out of its two hours inside the tests with the
three station failures above. In the round before (`850bdcfc`, build run
37604255701) all three mixer jobs passed, macOS included, for the first
time on this branch; the no GPU job failed there only on the planning time
bound, which has the slack now.

## The camera that showed up late, 2026-10-06

Branch `fix/preview-latency`. "The preview video appears so delayed. Everything
from my cam is appearing so delayed." It was, by more than half a second for
good, and the page added more on top.

**Measured.** A debug core on this laptop, a source writing the wall clock into
every frame as a barcode, read back out of what the page is sent (stamped on
arrival, decoded afterwards), out of the programme over SRT, and out of the
page itself in headless Chrome. Medians in milliseconds, two rounds each.
With the source's first 1.5 s of frames arriving at once, as the camera's do:
the source tile 1649 to 1708 before and 201 to 202 after, the programme tile
1676 and 235, Studio preview 1515 to 1570 and 212, the programme output 1648
and 257. With the source on time: the tile 102 to 111 and 68, the programme
tile 188 and 187, the preview 96 to 98 and 82. The installed app's own log
put its webcam 582, 606 and 932 ms ahead of when its frames arrived, on three
starts; its mosaic held the webcam's tile queue full while it ran.

**What it was.**

* *Placement.* A container source (the camera and the screen on Windows, a web
  page, an `exec:` source) is put on the programme's timeline when its first
  segment arrives, and stays there. The camera's first frames wait in the pipe
  while the core links the decoder and arrive in a burst, so every later frame
  was due as long after it arrived as that first one had waited, and the
  compositors held it that long. Now each frame entering the programme pipeline
  is measured, and a live source whose every frame waited more than 200 ms for
  two seconds is moved back by the least wait less 40 ms, with a log line;
  queued frames are then late and dropped. Picture and sound move together. A
  source that fills up again straight after is not live and is left alone with
  a warning; a seekable one is never moved (`mixer::catch_up`).
* *The mosaic.* Every tile had a second `videorate` at the rate it already came
  at, holding each tile a frame, and the programme tile was stamped 100 ms
  before it arrived, so the mosaic waited for its next frame before drawing.
  Both are gone. In the core's own test (640x360) the source tile went from
  113 to 144 ms to 34 to 35, the preview from 34 to 49 to 35 to 48; the
  programme tile went from 34 to 36 to 65, because it no longer holds the whole
  mosaic back.
* *The page.* The Sources panel attaches every tile on each render, and each
  attach repainted every canvas, the programme monitor included: 1018 monitor
  paints in 15 s for 120 frames. Now an attach paints its own canvas. The
  monitor went from 200 to 140 ms median, 491 to 181 worst.

Not a cause: the preview path has no video encoder (JPEG over `/rpc`, two
frames deep, newest kept), so there was no GOP, B frame or HLS segment to cut;
the programme encoders already run without B frames.

**Tests.** `mixer::catch_up` (the decision on numbers, and the offset reaching
the pad below with the next buffer), `tests/catch_up.rs` (the zero-dep Python
plugin with its first 1.5 s sent at once: caught up by 1531 to 1542 ms, 40 ms
of lead after, still live), `multiview::latency_tests` (the running time read
back out of the tile, the programme tile and the preview, against budgets of
90, 120 and 90 ms; the old mosaic failed the tile's), and a UI test that
attaching a tile leaves the monitor's canvas alone.

**Not done.** The real camera was in use by the installed app and was not
opened; its sidecar ran with `videotestsrc`, which came up 10 to 300 ms ahead
here, once caught up by 243 ms. The fix has not run in the installed app. The
programme tile moves between about 70 and 190 ms from run to run with nothing
changed, by where the programme's and the mosaic's eight frames a second fall
against each other. The programme compositor still waits for its latest input
up to its one second budget. In the browser a frame's message is read about
60 ms after a plain socket reads it. `mixer::tests::full_pool` failed once in
a loaded run of the whole `mixer::` suite and passed three times alone; the UI
suite's `Make the scene`, `scrolling down` and echo timing tests fail the same
with and without this branch. [How late the picture
is](docs/explanation/how-late-the-picture-is.md) has every stage.

## What the v0.2.0 installers left out, 2026-10-06

The desktop installers carry a trimmed GStreamer. Its self check asked for
eight elements, so a plugin that was never copied, or was copied and could not
load, went out unnoticed. Read out of the published v0.2.0 files (the Windows
`.msi` unpacked and its runtime asked with nothing else on the path, and the
plugin files listed in the macOS app and the `.deb`):

* **A phone camera could not connect on any of the three.** WebRTC needs the
  SRTP and DTLS plugins and libnice. The SRTP plugin was in none of the
  installers. On macOS and Linux libnice's plugin was missing as well (it is
  a package of its own, `libnice-gstreamer` on Homebrew and
  `gstreamer1.0-nice` on Ubuntu, and the build machines did not have it), so
  the WHEP browser preview did not work there either. On Windows the DTLS
  plugin was in the installer and failed to load.
* **No VP8 or VP9 decoding on any of the three.** A WebM file did not open, and
  neither did a WebM stinger with alpha.
* **Windows:** besides the above, the old RTMP plugin failed to load and
  `curlhttpsrc` was missing. WebP pictures do not open on Windows at all,
  because the official Windows GStreamer has no WebP decoder.
* **Linux:** no `x264enc`, so HLS output and file conversion failed; no
  `cmafmux` and no `livesync` (they come from gst-plugins-rs, which Ubuntu
  does not package); no WHIP or WHEP plugin elements for the same reason; no
  ALSA. The plugins for SRT and RTMP output, cameras, pictures and text were
  there, and the SRT and RTMP ones passed that release's check.
* **macOS:** WebP pictures did not open. The WebP plugin was copied without
  `libsharpyuv` and `libwebp` (the v0.2.0 build log warns about both), so it
  could not load. Besides that, WebRTC and VP8/VP9, the plugin files the mixer
  uses were there. Only the old eight element check was run on them.

What was fixed on branch `fix/release-bundles`:

* The Windows runner has GNU strip in `C:\mingw64`, and `dev/gst_symbols.py`
  handed it every DLL. On the official 1.28.6 MSVC runtime that rewrite broke
  OpenSSL: loading `gstsrt.dll` or `gstdtls.dll` on the runner failed with
  `WinError 998, invalid access to memory location`, and fourteen plugins
  were blacklisted (srt, dtls, webrtc, nice, soup, curl, rtmp, png,
  gdkpixbuf, rsvg, pango, opengl, svtav1, x265). This laptop has no GNU strip
  and used `llvm-objcopy`, which is why the same script passed here. Now a
  Windows file is stripped only if it carries a COFF symbol table or DWARF
  sections, which in that runtime is four MinGW DLLs; the MSVC ones are
  copied untouched.
* The release, platforms and runtime workflows install `gstreamer1.0-nice`,
  `gstreamer1.0-plugins-ugly`, `gstreamer1.0-alsa` and
  `gstreamer1.0-pipewire` on Linux and `libnice-gstreamer` on macOS, and the
  trimmer reads Homebrew's shared plugin directory (`--extra-plugins`), where
  that formula puts its plugin.
* The self check in both bundle scripts now asks for 31 elements: the mix and
  outputs, the four WebRTC ones, the demuxers, parsers and decoders a file or
  stream opens with, the picture decoders and the four GL elements the shader
  transitions use (`webpdec` on macOS and Linux only). On a failure it prints
  the plugin files GStreamer could not load. `--headless-check` asks for the
  WebRTC four too.
* On macOS the trimmer resolved the Homebrew prefix to its Cellar path and
  then never searched Homebrew's other libraries, so an `@rpath` import such
  as `libsharpyuv` was skipped with a warning. It now finds the Homebrew root
  from the Cellar, and a macOS tree that still imports anything from outside
  itself after relocation fails the build by name instead of passing on a
  machine that happens to have Homebrew.
* `runtime.yml` builds and checks the trimmed tree on all three platforms, in
  about fifteen minutes rather than the release's hour.
* One runtime budget, 160 MB, in release.yml, platforms.yml, runtime.yml and
  the two bundle scripts. platforms.yml still said 130, which the full 1.28
  runtimes no longer fit.

Trimmed sizes on the runners: Windows 154.6 MB, Linux 146.4 MB, macOS
109.3 MB. Release rehearsal 37405481320 passed every job (publish skipped,
as on any rehearsal), including the macOS standalone check and the Windows
installer budget: the NSIS installer is 195 MB and the `.msi` 271 MB against
300, the `.dmg` 224 MB, the AppImage 448 MB and the `.deb` 441 MB.

On Windows, WebP needs a WebP plugin the official runtime does not ship. The
Linux gap this section listed (`cmafmux`, `livesync`, the WHIP and WHEP plugin
elements and `dav1ddec`) is closed in 0.3.40; see the section on Linux WebRTC
elements above.
## Transitions under load, 2026-10-06

Branch `fix/transition-under-load`. The frame rate test for the new
transitions failed under load (3 runs in 13 here, and on the macOS runner):
the old scene stood still for the whole window and the new one appeared only
when the transition settled, so a viewer saw a freeze and then a cut. It was
three faults, not one, and none of them was the test's timing.

**A reused binding that never wrote.** A `GstDirectControlBinding` writes a
property only when the curve's value differs from the last one it wrote, and
each pad property keeps one binding for good. The incoming pad of a slide or
a wipe sits at alpha 1 for the whole window; the same pad came in at alpha 1
the time before, and an apply has hidden it by hand since. The binding still
remembered 1, so it never wrote 1 again, and the pad stayed at 0 until the
settle wrote it directly. The old guard moved each curve's first point by a
millionth, which only works if the compositor's first sync lands before the
curve's second point, 17 ms in; a compositor behind the clock is a frame or
two past that. Seen here before the change: the case that failed was the
second wipe, whose pad the first had already driven, and the last tenth of
its window was black (old scene gone, new one not drawn).
Now every bind resets the binding's remembered value to the `G_MAXDOUBLE` a
new one starts with, while it is disabled (`transition::forget`). The three
tests in `mixer/transition/tests_binding.rs` sync a reused binding late, past
the window and before it, by hand, with no pipeline; the first two failed
before the change.

**The compositor stopped every frame of a wipe to ask the encoder.** A wipe
or a box trims the incoming picture with the slot's crop, so that slot's caps
change every frame and `videoaggregator` renegotiates its output every frame.
Each renegotiation sends an ALLOCATION query downstream, which waits at every
`queue` until it has drained: here, the encoder's queue. Measured on a
320x180 debug core, a one second wipe sent 30 of them, the longest 67 ms on a
quiet machine and 113 ms with fourteen x264 encodes running beside it, and
the compositor took no buffer from any slot while each one waited (one run
counted 0 frames through the incoming crop in half a second). The output caps
never change, so neither does the answer: `mixer::allocation` keeps the first
answer for a set of caps on the compositor's src pad and gives it again, and
forgets it on a RECONFIGURE from downstream (an output attached or taken
away). An answer that offers a pool object is never kept, so a GPU path asks
every time as it did. `a_wipe_does_not_send_the_encoder_an_allocation_query_every_frame`
counts what reaches the encoder: 30 before, 1 now.

**The window could start before the curves were on.** The window starts on
the frame after the last one the compositor pushed, read before the curves
are built. Under load the mixer thread was held off long enough that the
compositor made the whole window with nothing bound: red at every tenth of a
300 ms wipe, the new scene first drawn 1166 ms in, which is the macOS
symptom. `Mixer::bind_in_time` checks once the curves are bound, and if the
compositor got there first it moves every curve on by the frames it missed
and binds them again; a curve is a function of the window's start, so the
move is exact. A transition on a starved machine now starts a little late and
plays whole. The layout glide uses the same call.

**The tests.** Each transition test now reads the programme on the
compositor's own timeline: it settles once the compositor has made a frame
past the window, reads the lower third's position on the frame composed half
way through its motion, checks the wipe's crop on the crop's own frame at the
middle, and counts the slot's frames against what reached the slot rather
than against the wall clock. They also wait for the sources to be live and
for their slots to have passed a frame before taking: a slot with no frame
has no picture to crop, so a wipe onto it falls back to a fade and the
picture arrives part way through, which is right for the programme and not
what the test is about.

**Measured.** With fourteen 1080p `x264enc speed-preset=slow` encodes on this
laptop's 16 threads, `mixer::transition` before the change: of the 6 runs
that finished, the frame rate test failed 1 exactly as reported and the wipe
crop test failed 1. After all of it: 19 runs of 19 passed (27 tests each); 5
more runs died on the Quick Sync heap fault (0xc0000374) and are not counted.
The whole `mixer::` suite with no outside load, four test threads: before,
the frame rate test failed with a slide red at every tenth, the macOS
symptom; after, 108 passed of 108 in both runs. The whole suite with eight
encodes beside it fails the same handful of other tests before and after
(`flush_window`, `full_pool_draw`, `stall_storm`, `restart`, `stale_work`,
the rendered keyframe test) and usually dies on the heap fault before the
end; every transition test that ran in those runs passed. Those are not
looked into here.

**Not done.** `fx` transitions (`Kind::Fx`) time their overlay pass from the
crossing's own start, which `bind_in_time` does not move, so on a starved
machine a stinger's clip can lead its cut by the frames the start moved. The
allocation answer is kept for the software and GPU compositors alike, but
only Windows ran it. A wipe still renegotiates the compositor's output every
frame; that costs a caps query and a pool, now without waiting on anything.

## Transitions and effects from packs, 2026-10-06

**What there was.** Eleven built in transitions and a `stinger` that added a
clip as a source over both scenes and cut under it half way. A clip whose
decoder gave alpha was drawn by the overlay board by that alpha, so a WebM or
ProRes stinger with alpha worked; its `luma` param was read and did nothing,
so a light leak or a burn on black covered the picture with black. A stinger's
sound was not mixed in (the clip is in neither scene, so its fader stays
down), its cut point was a guess, and nothing measured either.
There was no Screen, no Add, no luma matte, no shader, no effect that is not
a transition, and no way to bring in a pack.

**What changed.** An fx library (`crates/godwinmix-core/src/fx/`), kept as
gallery items with kind `transition` or `effect`, filled by `fx.import` from a
file, folder or zip, which measures each clip and finds its cut. Every look is
a pass on the overlay board after the compositor: clips by alpha, Screen, Add
or a luma key, mattes and shaders over two pictures with the old scene live
when it was one source. Shaders on GPU through GStreamer GL, with software
versions of the two shipped ones. A pass slower than a frame for ten frames is
taken off. Seven starters made with ffmpeg. The Looks panel beside Take, effect
buttons, `fx.assign` for a default and per scene transition, and seven MCP
tools behind `search_tools`.

**Measured.** At 1080p on one loaded core: alpha 9.5 ms a frame, Screen at
half size 13.3, Add 6.8, luma key 10.3, matte 5.7, software glitch slice 0.6,
software ripple 35. End to end on an optimised core at 1080p30, the median of
three rounds added 15 to 96 percent of one core for an effect and 0 to 44 for
a transition, against a core at rest on 40 to 70 percent. On a debug core at
640x360 and an optimised one at 1080p, every starter was taken or fired over a
moving test pattern with bursts of programme snapshots: the stinger covered
and cut under itself, the leak and the burn whited out with the cut under the
white, the iris opened from the middle, both shaders ran on the GPU, and the
effects went when their clips ended. `docs/reference/fx.md` has the tables.

**Not done.** A stinger's sound is decoded and dropped. A matte that is a
clip, an image sequence, a shader with its own textures and HEVC alpha are
refused with a sentence each. The debug core is too slow for these passes at
1080p (the slow pass guard takes them off), so verify fx on a debug core at
360p or on `--profile ci`. Only Windows was run: macOS and Linux build the
same code with no `cfg`, and GL there is untried. On this laptop the show
process still dies about one start in four on the Quick Sync heap fault
(0xc0000374), three times before the 1080p measurement; the station restarted
it each time. `transition_tests::every_new_transition` failed one run in two
on the box's centre point while four builds loaded the machine, and passed on
the next; the box is not touched by this work.
## Graphics that move, 2026-10-06

An audit of what could carry motion and transparency, then the fixes.

**What there was.** Text, tickers, SVG templates, PNG, WebP and SVG stills
with alpha and clips with alpha (WebM VP8 or VP9 alpha, ProRes 4444) were
already drawn over the programme by the overlay board. A numbered picture
sequence plays but flat. Web pages and OGraf graphics were not transparent at
all: the sidecar could render a page with alpha, but only `layered/source`
used it, and every `browser/source` went through the compositor opaque.
`docs/reference/graphics.md` said so. And a page as a stream cost a camera
whatever it showed: on this laptop (Core Ultra 9 285H, 1080p30) a blank
transparent page took 125 percent of a core, an animated lower third 180,
a WebGL cube 213. WebGL itself works with no GPU: Chromium draws it with WARP
(the Microsoft Basic Render Driver) under `--disable-gpu`.

**What changed.** The renderer has a graphic mode: a frame leaves only when
Chromium painted, only the box around what is not transparent, in AYUV, with
patches for changes inside that box; a design that covers the picture is
sent whole as I420 and goes to the compositor like a camera. `html/graphic`
draws HTML templates (`html:<name>`) that way, with their fields and their
way in and out sent on stdin, `Capability::Cue` tells them when the programme
takes them, and the new `hold` exit keeps the item drawn while the page plays
its way out. `browser/source` takes `transparent: true`, and OGraf placements
use it. `template.check` reads a template and says what to fix. Fifteen HTML
starter designs and two SVG set foregrounds ship in the binary.
`docs/reference/graphics-for-agents.md` has the rules, the pack and the costs.

**What it costs now.** A held lower third: about 5 percent of a core in the
renderer. A crawl, a clock or a countdown: 10 to 30. The WebGL logo: about 50.
Full screen moving designs: 33 to 87 (the backgrounds at half size 33 to 52).
The mixer adds a few points for each. Allowing the GPU did not help on the
Intel Arc here (readback cost more than it saved).

**Not done.** Run on Windows only; macOS and Linux have the same code and
have not run it. A source's renderer runs while the source exists, on air or
not. `cue` follows the programme only, not the preview. There is no three.js
offline; the 3D designs are plain WebGL. Each renderer is a Chromium of its
own (about 6 processes), so many HTML graphics at once cost memory.
## What CI still failed after fix/ci-green, 2026-10-06

Branch `fix/ci-remaining`, draft pull request #1. Five things were red on
GitHub Actions after the last round; each is below with what it was, what
changed and how it was checked.

**A show started again lost its outputs for good.** When a station starts a
show again, the show attaches the outputs it kept, and on a busy runner the
governor refused the rendition ("0.0 cores is free"). `Mixer::start` logged
"failed to attach output" and nothing else: the output was gone from the
status, was never asked for again, and the next write of the runtime store
dropped it from the file. macOS later had 1.4 cores free and the output still
did not return. Now `mixer::unattached` keeps it, `output.list` shows it as
`failed` with the reason in `shed`, it stays in the saved list, and the tick
asks again after a backoff: half a second rising to ten for a governor
refusal, the source curve for anything else. `output.remove` and
`output.set` work on it. Tested by
`mixer::rendered::tests::unattached`, which starts a mixer with every core
"taken", sees the output listed and saved, frees the room and sees it attach
with nobody asking.

The 0 to 9 millicores free on a four core runner was mostly the runner: the
other station tests run beside this one and the governor rightly counts their
encoders as other programs. The isolation test now asks again on a
`retryable` refusal, as a client should, and waits up to 30 s times
`GODWINMIX_TIMING_SLACK` for the restarted show to hold its rendition. One
real fault was in the governor too. The station subtracted what its shows
measure *now* from the peak of the last ten readings, so a show killed a
second ago left its whole load in the window as another program's for ten
seconds, and the same show started again was refused for exactly that. The
sampler now adds the shows' load to each reading as it is taken
(`Reading::with_elsewhere`); `load::window` has the test.

**An SRT listener input could not take a second caller on Windows.**
`srtsrc` in listener mode posts "Socket is broken or closed" and then end of
stream when its caller goes (seen here on 1.28.6), so the input built a new
`srtsrc` on the same port, and on the Windows runner that one could not bind
it for about 45 seconds. `keep-listening` rebinds inside the element instead,
and on this machine that accepted a caller and dropped it over and over. The
listener is now libsrt's own socket, the one the channel port already uses
(`direct/input/srt_listen.rs`), opened once and held for the input's life;
callers come and go underneath it and the newest one is read. A caller mode
input still uses `srtsrc`. Checked here against the LAN address, since the
VPN on this machine breaks loopback UDP: the restart test passed, where on
the runner it had seen five frames and "Could not open resource for reading".

**The SRT player test decoded nothing in the full suite.** Reproduced here by
running the five SRT channel tests together (one run in four to one in twenty
failed; with a debug log on, every run). The log showed the player's
`mpegtsmux` write "PMT for program 1 has 1 streams" with the picture's pad
"caps were not set yet": `aacparse` hands its first frame on at once,
`h264parse` only once it has read a picture, and the two run on their own
queues' threads, so ordering the tags going in did not help. The player's
`tsdemux` then offered no picture at all. Each muxer sink pad now holds its
buffers until every expected stream has caps (`srt/play/gate.rs`), with a
three second way out. Twenty five runs together passed, and fifteen with the
debug log.

**HEVC to RTMP kept 1 to 18 of 90 frames on macOS.** Not x265's DTS: the
test's encoder runs `tune=zerolatency` and makes no B frames. The FLV muxer
could not learn its upstream latency, so it wrote whichever stream had a
buffer at its deadline; a slow x265 then delivered pictures older than sound
already written and `skip-backwards-streams` dropped them ("Got backwards
dts!" in its log). The RTMP muxer now has a second of latency. With twelve
x264 encodes taking this laptop's cores the test failed four runs in four
without it and passed four in four with it.

**Timing under load.** `output.set` on the only output let the programme
encoder stop and start again in the middle of the swap, and on Windows the
new output was linked while the old encoder came down ("Pads do not have
common format"); the swap now holds the encoder. The direct input tests'
`eventually`, the RIST output test, the programme thumbnail test, the remux
size test, the Icecast wrong password test and the dead output test wait
`GODWINMIX_TIMING_SLACK` times longer or accept a little less on a runner
that says it is slow; something that never arrives still fails. The
isolation test accepts the restarted show's rendition within a quarter of
its first price (the encoder is priced again: 769 and 771 millicores against
808), and the direct restart test accepts a governor refusal after the
sender comes back as it already did before.

**The smoke test, reached at last.** With the Linux tests passing, the
platforms job got as far as `dev/smoke.sh` and three steps failed there, all
in `gmx ctl`: a read is a GET and the core reads a GET's params from the
query, but `gmx ctl` sent them as a body, so `scene export show.zip` got the
plain document back and printed "wrote show.zip" for a file that was never
written, and the import after it found nothing; and `scene get` asked for
`/api/v1/scenes/{id}` with a literal `{id}` and the scene in the query, which
the core refused as a duplicate field, so the undo step compared two copies
of that refusal. Both fixed in `ctl.rs` and replayed against a local core.

**Where CI stands.** Last full round on `8e52a58c`: build run 37385300527
and platforms runs 37385294532 (push) and 37385300410 (pull request). Build:
clippy and clients pass; the three mixer jobs and the software only job fail
only on the `agent_headend` test from main (below), plus on macOS the tests
named below. Platforms: Linux and Windows pass their tests and the smoke test
and stop at the GStreamer runtime budget; macOS hit the job's 90 minute limit
inside the test step, with the Icecast, RTSP, SRT carriage and direct plan
tests failing before it did. None of those failed on Linux or Windows in the
same round, so this reads as an overloaded macOS runner (two macOS jobs of
this branch ran at once, beside the other branches') rather than any one
test.

**Still open.**

* `mixer::transition_tests::every_new_transition_keeps_the_frame_rate_and_lands_on_the_taken_scene`
  under load: the scene coming in was not drawn for the whole window. Found
  and fixed on `fix/transition-under-load`; see "Transitions under load"
  above.
* On the Windows runner, single runs of `a_lower_third_slides_out_and_back_in_to_where_it_was_placed`
  ("part way out the third is off the left edge, at 0"),
  `stall_storm::a_source_that_keeps_stalling_waits_longer_each_time`
  ("round 2: never stalled") and `direct_live` failed once each and were not
  looked into.
* The SRT player test passed 25 runs in 25 here after the caps gate and
  failed once on the Windows platforms runner; it now prints what the
  player's pipeline said. It passed in every job of the last round.
* macOS, build run 37385300527: the RIST output test decoded 0 frames in 45
  s (with the slack, so not slowness alone), the DASH half of the HLS and
  DASH pull test stayed connecting, and the dead output test measured a
  70 ms push into the hub against its 20 ms line.
* Not from this branch: `agent_headend::an_agent_adds_twenty_feeds_in_two_calls_and_reads_them_in_one`
  fails on main itself (the MCP server's instructions no longer name
  `add_shows` since the agents merge) and so in this pull request's merged
  build on every platform.
* The trimmed GStreamer runtime is over its 130 MB budget: 133.0 MB on
  Linux and 154.6 MB on Windows in platforms run 37385294532. The tests and
  the smoke test passed on both before the trim step stopped the job. Not
  touched here; it needs either a smaller tree or a new budget in
  09-builders.

## Two phones that aborted the show, 2026-10-05

In an end to end test of the installed 0.2.1 app, two headless Chrome phones
published their fake cameras on `/join/`, both went live, both became sources,
and within seconds the show process aborted, three times in a few minutes
(0xc0000409 twice, and a 0xc0000374 that was the Quick Sync plugin's own heap
fault at start). Its stderr ended in hundreds of `gst_segment_to_running_time:
assertion 'segment->format == format' failed` and then `gstvideoaggregator.c:1898:
gst_video_aggregator_fill_queues: assertion failed: (start_running_time != -1
&& end_running_time != -1)`. The lines just before named the element:
`slot-q-0:sink Got data flow before segment event`, then the same for
`slot-crop-0`, `slot-flip-0` and `vmix:sink_1`.

**What it was.** Not the trimmed GStreamer and not the release build. It came
back on a debug build with the full GStreamer install the first time two
phones joined a show of eight test patterns with one on air, and as a unit test
with nothing but test patterns. The show had more sources than the compositor
has slots (eight). A source being added takes a slot as it is added, and with
the pool full it took the first slot not holding itself, which was the one on
air. The next apply put the source on air back on that slot. Each move flushes
the slot's chain, and the flush was sent into the slot's queue, under the
valve at its head. A flush takes the segment off every pad it passes, so the
queue lost it, but the valve's own pad was never told. The source coming back
brought the very same segment, the valve did not send a segment it believed it
had already sent, and its next frame reached the compositor with none. Before
the SRTP fix no phone ever sent a frame, so no source was ever added, and
nothing crashed.

**What changed.** The slot is flushed from the valve's own pad
(`gstutil::wake_below`), so the valve sends the segment again whatever comes
next. A source being added never takes a slot that is on the canvas. The valve
shuts before the flush: a frame meeting a flushing slot came back `FLUSHING`
through the source's one pad tee and paused the source's queue for good, which
left a test pattern black on air after a round of takes (this was there before
too, with the flush sent into the queue). And two guards, so a source can never
take the show down this way again: each slot's queue sends a segment down if a
frame arrives without one (`mixer::slot_guard`), and each source's proxy sink
holds back a segment that is not in time and any buffer with no segment or no
timestamp, posts an error from that source's pipeline, and the mixer restarts
that source alone (`input::boundary`).

**Measured.** `mixer::tests::full_pool` binds a source back to the slot it has
just left: it aborted three runs in three with the old flush and passes with
the new one. `mixer::tests::flush_window` counts a source's frames in the second
after a flush: 30 with the valve shut first, 0 with it open, by either route.
`mixer::tests::odd_segment` pushes a byte segment into a source's proxy sink
and the source is restarted while the programme keeps 30 frames a second. End
to end on a debug core bound to the LAN address, eight test patterns with one
on air and then two Chrome phones on `/join/`: the build before this aborted
the show as each phone joined (0xc0000409, the same lines as the app's log).
The build after kept both phones live for three minutes, twice: once on the
full GStreamer install (6527 programme frames in 216.6 s) and once on the
installed app's own trimmed bundle, read in place with a registry of its own
(6344 frames in 210.5 s). Each phone was taken to air at the start and at the
end and its picture was there. No `CRITICAL`, no show restart after the first
start, and none of the new guards' warnings in either log.

**Not done.** On a debug core with twenty sources, after rounds of takes had
moved phones between slots, a phone taken to air was sometimes black for some
seconds, and once a test pattern stayed black until it was restarted. The
second is what the valve now shuts for (`flush_window` shows the mechanism),
though the round of takes that showed it was not run again on the final build;
the first is not pinned down, since test patterns in the same rounds
were drawn and the same phones were drawn a minute later. The trimmed bundle
was not rebuilt; the installed app's bundle already has the FLV and Matroska
demuxers, `h264parse`, `aacparse`, the libav, OpenH264 and Opus decoders and
typefinding, so nothing was added to `dev/gst_trim.py`. Quick Sync still
corrupts the heap at about one show start in four on this laptop (0xc0000374),
which the station restarts; that is the driver, not this.

## The desktop mixer that grew to 12 GB, 2026-10-05

The installed app's mixer ran for 16 and a half hours without a fault. At
08:00 UTC the machine filled up with other work, and from then on its sources
were judged stalled 290 times: the webcam 176, the YouTube page 76, the
screen 31 and a still 7, 246 of them in the last hour. At 09:44 it died with
`memory allocation of 3110409 bytes failed`, at about 12 GB, and took the
browser sidecar with it.

**Where the memory went.** The camera and the screen are sidecars on the
`container` transport, and on Windows a thread of ours reads their stdout and
pushes it into an `appsrc`. The sidecar host built that `appsrc` with
GStreamer's defaults, and a default `appsrc` never makes the pusher wait: past
its `max-bytes` it says "enough data" and keeps everything it is given. With
the machine loaded, the demuxing and converting behind it fell short of the
camera's frame rate, so every frame the camera wrote stayed queued in the mixer. The camera's
pictures reached the programme later and later, 60 seconds behind at 08:38
and 47 minutes behind at 09:44, which is a queue of frames growing without
end. And 3,110,409 bytes is one Matroska block carrying one raw 1080p I420
frame (3,110,400 bytes and a 9 byte header), so the allocation that failed was
one more camera frame. The mixer the app started again at 09:52 showed the same
thing on a smaller scale an hour later: its screen 64 seconds behind and
staying there, a backlog the load had built and nothing drained, and the
process steady at about 1.5 GB with four sources. The `exec:` source path
already built this element to block at 16 MB; the sidecar host now uses the
same one (`input::pipe_source`).

Reproduced with a debug build and the shipped screen plugin forced onto
`videotestsrc`, a sidecar producing faster than the mixer consumes, which is
the same mismatch from the other side: the mixer reached 7.8 GB in ten
seconds and 11.5 GB in fifteen before the harness stopped it. With the fix the
same run sat between 325 and 343 MB for a minute. A test pushes raw 1080p
frames into the element with its downstream blocked: before, all 200 frames
went in (622 MB queued); now the writer waits after a handful.

**Why it kept restarting.** Two things in the restart policy let a loaded
machine feed itself. The backoff was cleared by the first frame after a
restart, so the page, which came back for a second or two after each rebuild,
was always on the fast path: rebuilt 43 times, roughly every 70 seconds. And
the stall limit was the same ten seconds on the fortieth restart as on the
first. Now every stall restart is a strike; each strike doubles
how long the source may stay stalled before the next (10, 20, 40, 80, then 160
seconds), and the strikes and the backoff are cleared only after a minute
live. An end of stream or a pipeline error is not a strike, so a clip that
loops still starts again half a second after it ends. A tick on which the
programme itself made under half its frames counts a quarter, since a starved
machine is not a dead source. In a test that
pauses a source three times, the restart came after 2.5, 2.4 and 2.5 seconds
before and after 2.5, 3.8 and 6.8 seconds now. A source that is really dead is
still restarted, a few times an hour, and reads `stalled` throughout.

**So the next one is in the log.** Every five minutes the mixer writes
`mixer memory` with its resident size and how many sources and outputs it
has, and warns when the size has risen at every sample for half an hour by
512 MB or more. It reads one number on the existing tick, on a blocking task,
and costs nothing between.

No per restart leak was found in the mixer's own code. Private bytes of a
1080p debug core, before and after: fifty in place restarts of a test pattern,
175.9 to 178.5 MB; of a still, 176.1 to 171.6 MB; of a clip decoded in
software, 814 to 818 MB; thirty restarts of a raw sidecar on the `container`
transport, 208.4 to 207.6 MB. Two tests now count the elements and pads in the
programme and in the source's pipeline, and what holds the source, across
twenty restarts in place and ten rebuilds, and assert they do not move.

One thing grows that is not ours: a clip decoded by Quick Sync
(`qsvh264dec`) adds about 4.4 MB a restart while it is being restarted, 815 to
1037 MB over fifty, and gave most of it back five seconds after the restarts
stopped (753 MB). The same clip in software is flat. A clip restarts at every
end of stream, so a short one looping on this hardware is worth watching with
the new memory line; none of the incident's sources decoded anything. The
incident's growth was the queue, not the restarts.

**The webcam that never came up.** After the restart the installed app's USB
webcam was missing from every show. Each boot logged `failed to add source`
with `the plugin did not answer start within 5 s`, then stopped the plugin
with `the source was removed`, and nothing asked again: the camera sat in the
saved config and in `source.missing` for good. Two things were wrong. The
camera plugin opened the device inside `start`, and on this laptop that is
slow: the device monitor's first look took about 4 s in a fresh process
(2.4 s of it Media Foundation's first probe), and a `gst-launch-1.0` run of
`mfvideosrc` to ten frames took 3.5 s, and 7.5 s once. And the core
kept a source that failed at boot as unstarted without ever trying it again.

The open now runs on a thread of its own, written once in capture-common and
used by the camera and the screen, so `start` answers at once and the picture
follows. `health` says the camera is opening, then counts frames. A failed
open is tried again by the plugin after 1 s, then 2, 4, up to 30, with the
reason in `health`. A second open waits for the first to let go of the
device, and a stop during an open hands the device back when the open
finishes. On Windows the camera is now asked for through Kernel Streaming
first. Measured on this webcam, a whole `gst-launch-1.0` run each time: to ten
frames, 1.1 to 1.3 s with `ksvideosrc` against 3.5 s with `mfvideosrc`; to 30
frames of 1080p, 1.8 to 2.1 s against 4.6 s. Listing the cameras through
Kernel Streaming alone took 40 ms. With another app holding the camera it
said `device already in use` after 0.4 s, where `mfvideosrc` took 6.9 s to say
`Internal data stream error`. A time limit on `mfvideosrc` would still have
spent the 2.4 s probe and the 3 s open on every good start, so the order was
changed instead. Media Foundation stays behind it, for a camera Kernel
Streaming cannot see and for a first frame that has not come within 3 s. A
saved `device` id is a Media Foundation path; it is matched to the Kernel
Streaming device by the instance path both share. Kernel Streaming lists this
camera's 1080p raw mode at 5 frames a second ahead of its Motion JPEG at 30,
so the caps now ask for at least the canvas rate when the device can do it.

In the core, a source that could not be started when the show was built is
tried again, half a second, then 0.9, 1.6, and after three failures the
rebuild backoff, 30 seconds doubling to 300. It reads `failed` between tries
and leaves the unstarted list when it starts. `crates/godwinmix-core/tests/late_start.rs`
starts a mixer with a Python plugin whose first `start` sleeps seven seconds:
the source fails at boot and is live 6.1 s after the mixer started, with
nobody asking.

Run on this laptop with a debug core from the branch and the camera plugin
staged beside it, with the webcam's saved Media Foundation id: the core
answered the camera's `start` 2.2 s after it began adding the source (process
start and handshake included) and the first picture was linked 1.1 s later,
through `ksvideosrc`. With a `gst-launch-1.0 ksvideosrc` holding the camera,
the source read `connecting` while it was held and went live 3.1 s after the
holder let go, with nobody touching it. One thing seen on the way: the log
lines a mixer-held plugin sends as `log` notifications do not reach the
core's log, so the camera's `would not start: another app is using it` is
read through `health` and not in `mixer.log`.

## Backgrounds, agents and releases, 2026-10-04

**A new background with or without a screen.** `matte/filter` cuts a person
out of the camera with no green or blue screen, by a matting model through
ONNX Runtime loaded at run time: DirectML on Windows, CoreML on macOS, CUDA or
OpenVINO where a runtime carries them, and the CPU on any machine, a Raspberry
Pi included. Two Apache 2.0 models ship. MediaPipe selfie segmentation took
5.6 ms a frame on this laptop's CPU and MODNet 29 ms on its GPU; `auto` picks
by what the machine has. The model runs on a thread of its own and the
frame's thread spends about 2 ms on a 1080p frame laying the newest mask over
it, so the programme never waits for the model. A cutout is drawn by the board
exactly as the chroma key is. Tested through a real pipeline on the CPU and on
DirectML. The presenter layout now takes `screen`: green, blue or none, and
New scene offers it. The installers and the server image carry the models
and the runtime; `dev/fetch-models.sh` fetches them pinned and checked.
Robust Video Matting, from StudioBackground, is finer still but GPL 3.0, so it
is not shipped; its recurrent form is not read yet.

Virtual set is no longer an option of its own. It was a layout behind a
button beside New scene; it is now a way to start a new scene, and
`scene.virtual_set` folded into `scene.create_from`.

**Agents.** Help > Connect an AI agent shows the lines for Claude Code,
opencode, pi, Codex, Gemini CLI and any MCP client, written with the mixer's
own path. `godwinmix mcp` and every `gmx` command find the desktop app's
mixer and its token by themselves. `gmx tool NAME JSON` runs any MCP tool
from a shell, for pi, which has no MCP, and `gmx ctl upload` puts an agent's
own pictures and templates in the library. `gmx skill install` writes for
opencode and pi too.

**Found and fixed on the way.** The installed `godwinmix.exe` could not start
outside the app at all, its GStreamer DLLs being nowhere Windows looks; they
are delay loaded now and the binary points itself at the bundled copy, and the
macOS release does the same with install names. Every media upload in the
desktop app failed with access denied, the relative media folder having been
resolved against the install folder. The release's macOS job deleted its own
`.app` before checking it, its Windows job ran the NDI SDK installer for two
hours until it timed out, and its Linux jobs lacked the RTSP server's
development package. The docs index had 29 pages missing.

The background plate stayed black behind the cutout in the installed app, for
three reasons stacked on each other. The trimmed GStreamer had lost
`imagefreeze`, `rsvgdec`, `multifilesrc` and several more that the code makes
by name, so the trimmer now reads the element names out of the source. A
library picture's Windows path, `\\?\C:\...`, was read as an address with a
query and became a clip that played once. And a still added while a show was
running was shifted onto the programme's timeline a second time: `imagefreeze`
already stamps with the programme's running time, so the picture sat as far
in the future as the show was old, its queues filled and it was restarted as
stalled. A picture present at startup worked only because both numbers were
near zero. A still now declares `programme-timeline`, as the test pattern does.

Still open: the station link test and the transition frame rate test fail on
a loaded run here and pass alone. The app's mixer exited once with code 1
right after an upgrade and has not done it again; there was nothing in its
log to say why.

## Windows, 2026-10-03

Built, run and installed on a Windows 11 laptop (Intel Arc 140T, driver
32.0.101.8860) with GStreamer 1.28.6. The mixer picks Quick Sync for encode
and decode by itself. `dev/smoke.ps1` passes every step it runs; the five
plugin steps skip because Windows refuses shell plugins.

The installers build from `release.yml`'s steps and stay well inside the
budget: the `.msi` was 59 MB and the NSIS `.exe` 39 MB before the renderer
and the plugins went in. The trimmed runtime was 117 MB. Each installs, passes `--headless-check` with the system
GStreamer taken off `PATH`, loads its four device plugins, installs over an
older copy as an upgrade, and uninstalls leaving nothing in Program Files.

What this found and fixed. The Quick Sync runtime on this GPU corrupts the heap
of the process that loads it in about one load in four, and calibration loaded
it inside the station, which then died with every show; calibration now runs
in a child the station can lose and retry, and a show loads its codec plugins
before anything is on air, so the same crash costs one restart at start up.
First party plugins could not build from a checkout on Windows. The process
sampler never read CPU there, so the governor counted a mixing show as free.
`bundle-plugins.sh` refused ingest on every platform. A busy UDP port was not
explained on Windows. `cargo test --workspace` did not compile on Windows, and
many tests wrote Windows paths into launch descriptions.

Later the same day. The installers now carry the web page renderer and every
first party plugin that runs on Windows. The four device plugins install on
first launch; the rest install themselves, in a moment and with nothing
downloaded, the first time somebody picks their feature. A YouTube page went
live in the installed app in about two seconds, with sound. The webcam's tile,
the scene preview and the programme all move; before the timeline fix the
programme showed one camera frame in fifteen. A camera is listed once, not
once per Windows capture API, and a second source of the same camera is
refused with the name of the source that has it.

Output plugins run on Windows. The core serves the programme to them on a
named pipe where Unix uses a FIFO. file-record wrote a seven minute H.264 and
AAC recording through it. WHIP, NDI and RTSP read the same pipe. Hardware
encoders sent nothing on an output started on demand, because the encode chain
was joined to the tee before it was running: 3 in 5 starts failed, and after
the fix 8 in 8 worked. Icecast no longer needs `shout2send`, which GStreamer
for Windows does not have; the plugin speaks the source protocol itself.

The NDI runtime ships in the Windows installer, beside the ndi plugin, on the
NDI SDK's terms. The installer's licence carries the NDI end user terms and
every NDI form links ndi.video with the trademark line. The GStreamer and
Chromium licence files travel with them now; before, neither did.

Each output was then driven from the installed app, against the LAN address
because of the loopback problem below. NDI out and back in as a source carried
picture and sound, with no gap over 70 ms in 30 seconds; before three fixes it
carried one or the other, and the receiver panicked on its bandwidth setting.
Icecast fed a stand in server 87 seconds of stereo 128 kbit/s MP3 that
decodes. RTSP served 1080p30 H.264 that `rtspsrc` played back, 261 frames.
UDP sent MPEG-TS that decoded to 186 frames in ten seconds.
Three things were wrong in the core and are fixed. Installing a plugin dropped
the output types of every plugin installed before it, so after adding NDI the
UDP, Icecast and RTSP outputs were refused as not in this build. A plugin the
installer shipped was labelled custom, unreviewed. And a source whose restart
failed was never restarted again: the screen capture, whose start took up to
ten seconds because Direct3D 11 takes five to load on this GPU, sat on
connecting until it was restarted by hand. It now answers `start` at once and
opens behind it.

An upgrade now carries the plugins with it. The app had replaced its own copies
of the four device plugins, but a plugin the mixer installed on first use, NDI
or Icecast say, stayed at the version it was installed from. The app now
compares each copy that came from its own folder with what it carries and
replaces the ones that differ; a plugin installed from anywhere else is left
alone. Checked by installing over the previous build: all five came up to the
new one at launch, every output type was registered, and the webcam, the
screen and the YouTube page came back live.

Still open on that machine. A VPN client there drops loopback UDP and resets
loopback TCP once a client starts streaming, so the SRT, RIST, RTP, ONVIF and
two HTTP hook tests cannot pass on it, and the Icecast output test passes only
when pointed at the LAN address. Test binaries that load Quick Sync sometimes
end with `0xc0000374` after their tests pass. The UI's browser test harness
did not finish under Edge on Windows. NDI was not received from a real sender,
only from the mixer's own. The screen source drifts behind the programme over
long idle stretches, minutes in half an hour, until it is judged stalled and
restarted; the restart now comes back, but the cause is not found. The
transition frame rate test fails on a loaded run and passes alone.

## Current implementation, 2026-09-20

The broadcast workspace now has draggable split panes, grouped tabs, keyboard
layout controls, saved workspaces and JSON import and export. Narrow screens
stack the panes without replacing the saved desktop arrangement. Trusted panels
can preserve local controls while suspending preview work through the documented
`setWorkspaceActive` hook. Moving or resizing a pane keeps its instance alive.
Stream resolution changes wait 150 ms after resizing settles; geometry moves
immediately.

Sources are selected from each scene through a large + tile. Its chooser can
reuse existing sources, preview one on demand, or create a new source. Cameras,
screens, microphones and media are direct categories. Browse files opens the
browser file selector, uploads video, audio or images with progress, and inserts
each source into the chosen scene. The first upload creates the media directory;
concurrent uploads cannot overwrite existing files. There is no All sources tab. Removing a source from a scene keeps the mixer source for
reuse. Scenes and Sources share a client model independent of dock visibility.

The studio surface has Preview and Programme, Cut and timed Fade controls, a
dockable audio desk, destination status and local MP4 or Matroska recording.
Recording uses the existing encoder through the public output contract. A new
file is reserved on each start, and normal shutdown waits for file finalization.
Real media tests cover decoding completed files and adding or removing a
recording while the mixer continues running.

The source restart path now restores programme frames after recovery. Retired
compositor slots no longer impose the reproducible roughly 50 ms stall. Preview
queues are bounded by frame count; ten minute stress runs have stable resident
memory, thread counts and descriptor counts. A second timestamp offset that
stalled later test sources is fixed, as is a preview backdrop teardown error
seen when resizing. The integrated three minute run completed 36 rounds with
0.05 percent RSS growth, flat thread and descriptor counts, and a slowest
preview subscription of 317 ms. The strict timing gate still fails at
34.028375 ms against 34 ms. One negotiation warning remains. Full one hour and
cross platform endurance acceptance are outstanding; the exact evidence is in
[the reliability record](bench/results/reliability-2026-09-19.md).

This is a stronger foundation for an OBS alternative, but it is not yet a claim
of production parity with OBS, Wirecast or vMix. Native installer and endurance
validation must finish before a release is recommended for unattended shows.
Trimmed runtime checks pass at 84.5 MiB on macOS, 127.1 MiB on Linux and
111.7 MiB on Windows. These are runtime measurements, not installer sizes;
[the footprint record](docs/explanation/footprint.md) names the tested versions.
The desktop bundles are not published. The capture, graphics and other product
limitations documented below and in the README still need to be considered for
a particular show.

See [Customize the workspace](docs/how-to/customize-the-workspace.md),
[Workspace layout](docs/reference/workspace-layout.md), and
[Recording](docs/reference/recording.md) for the shipped contracts.

## Earlier handoff and investigation record

Written 2026-09-15 at the v0.2.0 tag. Read this first if you are picking the
work up fresh. The product requirements live outside this repository, in the
private `~/workspace/modulargodwinmix` (remote `psmux/modulargodwinmix`), and
must never be copied into this one.

## Built and merged

Everything in the plan's phases 0 to 6 except the items listed below. The
protocol and generated clients, the plugin host with fourteen first party
plugins, the SDK and templates, scenes with the composer, safety and the agent
surface, presets and themes, hooks, session replay and evals, transitions,
nodes, the WASM tier, OGraf graphics, the desktop app with a bundled
GStreamer, the Docker image and the docs beside each of them.

Verified on an Apple M4 Pro: `cargo test --workspace`, `cargo clippy
--workspace --all-targets -- -D warnings`, `dev/smoke.sh`, `dev/ui-tests.sh`,
the three client suites and `python3 clients/gen/generate.py --check`.

## Known open items, in the order they matter

1. **The mixer command loop can wedge.** A core left running for hours answers
   `/api/v1/core/info` (which does not touch the mixer) and hangs forever on
   `/api/status` and `/metrics` (which do). The web UI then loads and draws
   nothing. Seen after a long idle run with an output reconnecting to an RTMP
   server that was not there. The suspect is the watchdog rebuild holding the
   loop until the 256 command queue fills: `crates/godwinmix-core/src/mixer.rs`
   around the supervisor tick, written up as Codex finding 12 with the
   measurement that a shorter `BLOCK_TIMEOUT` made removals seventeen times
   worse (`crates/godwinmix-core/src/mixer/slots.rs:95`). Reproduce by running
   a core overnight with an output pointing at a closed port. This is the one
   defect that stops somebody using the product.

   One wedge is found and fixed, on 2026-09-16, by a Linux runner: the
   preview teardown took a tile's queue to NULL while its streaming thread
   was parked inside the compositor's sink pad and released that pad
   afterwards, so the join never returned. The pad is released first now,
   in the preview and in the two mosaic paths with the same order. Whether
   the overnight wedge with a reconnecting output is the same thing is not
   known; the soak still needs running. What is new either way: every call
   that waits on the mixer thread has a five second deadline and answers
   with the command holding the loop and for how long, `/api/status` and
   `/metrics` answer 503 with that instead of hanging, and a watchdog on the
   supervisor's timer logs it once. A wedge is now a diagnosable error
   rather than a silent hang.

   The second wedge, found by the soak on 2026-09-17 and reproducible in
   under a minute with `dev/soak.sh`, was the one that matters: removing a
   source took its branch's proxy source to NULL while a serialized
   allocation query was still travelling down that branch, and the query's
   tail was a slot thread parked in a compositor pad nobody had woken.
   Deactivating the pad needs the stream lock the query holds, so the mixer
   thread waited for a thread that was waiting for it, for as long as two
   minutes. A tee handing out or taking back a pad makes the source
   renegotiate, so every add and remove sent a fresh query down a live
   branch. A flush at the slot's queue on unbind and at the branch's video
   queue on detach frees the parked thread before any state change. After
   it, thirty six soak rounds in three minutes: no unanswered call, every
   removal inside 200 ms, threads and descriptors flat. Two bars still
   fail, both older: the programme stall gauge keeps one early 50 ms
   hiccup for the whole run, and resident memory grows about 3 MB a round
   with threads and descriptors flat, which reads as retained buffer pool
   heap rather than a leaked pipeline. Both records are in `bench/results`.
2. **CI ran for the first time on 2026-09-15** and found what had only ever
   been built on Apple silicon: a test helper not gated to Unix (Windows did
   not compile), `c_char` hardcoded as `i8` (aarch64 Linux did not compile),
   a race in the WASM worker that marked an instance spent after answering,
   and wall clock timing tests that a shared runner cannot hold. All four are
   fixed on 2026-09-16; the hosted jobs set `GODWINMIX_TIMING_SLACK=3` and
   nightly keeps the strict 34 ms. The second Windows run found thirteen
   more, all fixed the same day: a stderr reader joined before its child
   was killed (a hang), Windows paths written into pipeline descriptions,
   `unixfdsink` asked for on a platform without it, and a CRLF checkout
   inflating the UI byte budget. The Linux runners then exposed a real
   defect: a thumbnail branch was linked to a live tee before it was brought
   up, so a buffer could meet a flushing pad and pause the source's loop for
   good with nothing on the bus. The same order is now used for the output
   feeds and the audio tap. macOS is green end to end; Linux and Windows are
   one push from it as this is written. The release installers are unproven.
3. **A core exited silently once during mosaic teardown**, unattributed. One
   cause is now known: a source pipeline dropped without `stop` was disposed
   while PLAYING, which GStreamer answers with a critical and, with many
   pipelines in one process, a segmentation fault. Seen locally when a test
   failed an assertion and let its mixer go; `InputPipeline` now takes its
   pipeline to NULL on drop, and eight runs of the core suite in a row were
   clean after it. The second cause, seen on macOS runners as an audio
   monitoring branch disposed while PLAYING with no test failing first, is
   the bin's own state walk putting a freshly NULLed element back up before
   it was removed; sixty of sixty runs under load reproduced it and zero
   with the fix. Every branch teardown now locks the element's state before
   NULL, the way `Encoder::detach` always did. The third cause, found by the
   ten minute soak on 2026-09-17 at round 61 with a crash report to prove it:
   the compositor's aggregate thread walks a pad's control bindings without
   the object lock (GStreamer's own source says so), and a settling
   transition removed a binding from the mixer thread under that walk. No
   binding is removed while the pipeline runs any more: one binding per pad
   and property is made the first time a transition drives it and kept for
   the pad's life, a transition rewrites the curve behind it, and settling
   collapses the curve and disables it. Two ten minute soaks after that ran
   to the end with the core up, descriptors and threads flat.

   The stall gauge's 50 ms was real, and is fixed: hiding a slot that still
   had a source bound to it shut its valve, and the programme compositor
   then waited out its whole upstream latency, one second, for a pad that
   had gone quiet, on every take that took a slot off air. A bound slot
   keeps feeding while hidden now and the gauge reads 34.3 ms, against a
   bar of 34; the last 0.4 ms is the source add and remove phase. Resident
   memory still grows, about 1 MB a second while the mosaic is up, and is
   measured to be GStreamer buffer pools on the programme path ratcheting
   their high water mark each time the mosaic taps and untaps the tee, not
   a leak: nothing is unreachable and no element, pad or pool outlives its
   round. Bounding the raw path's queues by buffers as well as by time
   would cap it and changes backpressure on the programme tee, so it waits
   for its own tests. Every record is in `bench/results`, and `dev/soak.sh
   --skip` bisects by phase.

   The scene preview on a Linux runner never produced a frame inside the
   API's two seconds, and once on a macOS runner. The mosaic's tile
   branches start at a proxysrc that answered no latency of its own, so
   the query crossed into the programme and came back with the programme
   compositor's one second budget: the mosaic held its first frame 1.26 s,
   the preview 450 ms, and a tile tee linked straight to a full mosaic pad
   starved the preview branch beside it. The runners' GStreamer 1.24 has
   no clock based start for a force live aggregator, so there the preview
   could not produce at all. The proxy now answers the latency itself, as
   every other boundary in the core does; the mosaic and preview declare
   375 ms and 250 ms and a test holds both under 500 ms.

   The first nightly soak on a hosted Linux runner, sixty minutes on
   2026-09-17: 720 rounds, the core up at the end, no panic, no call
   unanswered, descriptors and threads flat. Two bars missed: one 51 ms
   stall at round 495, forty minutes in, and resident memory up 52 percent
   over the hour, which is the buffer pool ratchet above. The overnight
   wedge this item opened with has not been seen since the fixes above.
4. **Alpha graphics key to black**, because the graph is I420 throughout. The
   four edits needed are listed in `docs/reference/graphics.md`.
5. **Smaller gaps**, each with its file and line in the git history: only
   sources take a `node:` placement; `source.set {place}` is remove then add
   rather than a pad swap; `gmx plugin new --kind graphic` has no template;
   the composer's picker does not offer graphics; `SidecarFilter` refuses the
   container transport; `ext.preview = "full"` composites at thumbnail detail.

## Running it

    cargo build --release -p godwinmix
    ./target/release/godwinmix --example-config > godwinmix.toml
    GODWINMIX_TOKEN=secret ./target/release/godwinmix --config godwinmix.toml

Then http://127.0.0.1:8080/ and the token. `dev/smoke.sh` is the end to end
check, `dev/soak.sh` the long one, `docs/README.md` the index.
