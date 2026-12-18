# Watch the programme over WebRTC

A WebRTC viewer sees the programme less than half a second behind, in a
browser tab or any player that speaks WHEP (GStreamer's `whepsrc` and
`whepclientsrc`, an app built on a WebRTC library). It is served from the
mixer's own address, so there is no port to open for signalling. Use it for a
confidence monitor in another room, a director on a laptop, or a remote guest
who has to react to what is on air. For a large audience use
[HLS](serve-hls.md), which scales and WebRTC does not.

## Add the output

1. Press the palette button (the `⌘K` at the top right) and choose
   **Add an output**.
2. Press **WebRTC viewers (WHEP)**.
3. Give it a short name, such as `monitor`. Viewers open `/whep/monitor`.
4. Leave **Most viewers** at 10 unless you know you need more. Every viewer is
   another encrypted copy of the same encode, which costs upload and a little
   CPU, never another encoder.
5. Open **Advanced** only if viewers are outside this network: put a STUN
   server there, such as `stun://stun.l.google.com:19302`. Empty keeps every
   connection on this network.
6. Press **Start sending**.

The output appears in the Outputs list and goes live once the programme
encoder is running. It does nothing further until somebody watches.

## Give a viewer the address

The output's status carries the path with its viewer key:

```bash
curl -s http://localhost:8080/api/v1/outputs/monitor | grep whep_path
```

answers `"whep_path":"/whep/monitor?key=v6ky6eqehr98v2wwrdxdbfe9"`. Put the
mixer's address in front of it and hand that out as the WHEP endpoint. The key
lets the holder watch this one output and nothing else. It stays the same
after a restart; to change it, give the output a new name or set `viewer_key`
on it.

A client holding a control token with the read scope needs no key, and
`/whep/program` plays the first WHEP output there is.

## Watch in a browser

Any page can play it with a few lines, because WHEP is one POST:

```js
const pc = new RTCPeerConnection();
pc.addTransceiver("video", { direction: "recvonly" });
pc.addTransceiver("audio", { direction: "recvonly" });
pc.ontrack = (e) => { video.srcObject = e.streams[0]; };
await pc.setLocalDescription(await pc.createOffer());
// Wait for ICE gathering to finish: the mixer takes no trickled candidates.
await new Promise((r) => (pc.onicegatheringstatechange = () => pc.iceGatheringState === "complete" && r()));
const res = await fetch(endpoint, { method: "POST", headers: { "Content-Type": "application/sdp" }, body: pc.localDescription.sdp });
await pc.setRemoteDescription({ type: "answer", sdp: await res.text() });
```

`res.headers.get("Location")` is the session. A `DELETE` on it ends the
viewer's session at once; a viewer that simply closes the tab is let go within
a few seconds.

### For the lowest delay

Ask the browser to hold nothing back once the tracks arrive:

```js
for (const r of pc.getReceivers()) {
  if ("jitterBufferTarget" in r) r.jitterBufferTarget = 0;
  if ("playoutDelayHint" in r) r.playoutDelayHint = 0;
}
```

The answer names no stream for the tracks, so build one from
`e.track` rather than reading `e.streams[0]`, and give the `<video>` a new
`MediaStream` when the second track arrives: Chrome may never show a video
track added to a stream it was already playing.

Lost video packets are sent again when the browser asks (NACK, with a
retransmission stream in the answer), and a keyframe request from the browser
(PLI or FIR) goes back to the encoder as a forced keyframe. A new viewer gets
a keyframe at once from a `whep/output`; a channel's watch link waits for the
encoder's next one, which is why channels should send one every second.

On a LAN the programme reaches a Chrome tab about 70 ms after it was made
(`docs/explanation/delivery-latency.md`).

## A channel's watch link

A channel's watch link answers WHEP too, with the same key as its HLS:
`POST /whep/channel/<channel>/<link>?key=...`. The watch page uses it when
WebRTC is picked or Auto gets to it. The operator chooses whether a link
offers WebRTC at all: [Choose how viewers watch a channel](choose-a-delivery-way.md).

## Faster than WebRTC: the fast mode

`/fast/<output>?key=...` on a `whep/output`, and
`/fast/channel/<channel>/<link>?key=...` on a watch link, are WebSockets that
carry the same encoded frames with no jitter buffer: the watch page decodes
them with WebCodecs and draws each frame as it comes. It is about 15 ms faster
than WebRTC on a LAN and falls back to WebRTC in a browser without WebCodecs.
The wire format is in `crates/godwinmix-core/src/whep/fast/mod.rs`.

## Send a rendition instead of the programme encode

A WHEP output takes a `rendition` like any other output, so a monitor on a slow
link can have 720p at 2 Mbit/s while the stream to the platform stays 1080p.
The rendition's video may be H.264, H.265, AV1, VP8 or VP9; the viewer's
browser has to offer the same codec, and is refused with a 406 naming it when
it does not.

## When it does not play

* **501, the message names libnice.** WebRTC needs `webrtcbin` and libnice's
  GStreamer elements. On macOS with Homebrew that is
  `brew install libnice-gstreamer`; on Debian and Ubuntu
  `gstreamer1.0-nice`. Restart the mixer after installing.
* **503, already has its viewers.** Raise **Most viewers** on the output, or
  send the audience to HLS.
* **The page connects and shows nothing across the internet.** Set a STUN
  server on the output, and a TURN server if both ends are behind strict NAT.

Every route, code and param is in the
[streams reference](../reference/streams.md#post-wheptarget).
