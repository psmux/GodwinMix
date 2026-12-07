# GodwinMix control protocol

Generated from the method table in `crates/godwinmix-protocol/`. Do not edit by hand: `cargo test protocol_json_is_current` fails when this file and the code disagree, and `godwinmix --api-info` prints the JSON behind it.

* `api_level`: 1
* `api_compatible`: 1

The GodwinMix control protocol. One set of methods, events and types, whether the peer is a UI on /rpc, curl on /api/v1, the CLI, the MCP server or a plugin on stdio.

## Transports

| Peer | Where | Framing |
|---|---|---|
| UI, service, node | `WebSocket /rpc` | one JSON-RPC message per text frame; mosaic frames are binary |
| curl, <img> | `/api/v1` | the REST transform of the method names, one error shape |
| legacy UI | `/api and /ws` | deprecated aliases, kept for one release, answered with a Deprecation header |
| MCP client | `stdio` | godwinmix mcp, a thin adapter over these same methods |

## On every call

Keys accepted on every method, handled before a method runs.

| Key | Type | What it does |
|---|---|---|
| `client_id` | string | A name for this device or connection. The core makes it <token id>.<client_id> and that is who the call is from: the source_client on its scene patches, the owner of its undo stack and drafts, its name in presence. A /rpc connection has one already; over HTTP without it the caller is the token id alone. |
| `confirm` | string | The confirm_token from a -32020 refusal, valid 30 seconds. Only a token whose policy is confirm = required needs it. |
| `dry_run` | boolean | On any destructive method. Answers the diff it would make and would_change, against the live state, and changes nothing. |
| `idempotency_key` | string | On any mutating method. The answer is kept for 24 hours; a replay returns it with replayed: true. The same key with different params is -32602 with data.idempotency = mismatch. |
| `trace_id` | string | Carried into the answer, the X-Trace-Id header and the log line. Taken from the W3C traceparent header over HTTP, or generated. |

## Methods

`scope` is the least a token needs. A destructive method accepts `dry_run` and, on a token whose policy is `confirm = required`, needs a confirm token first.

| Method | REST | Scope | Destructive | Since | What it does |
|---|---|---|---|---|---|
| `account.change_password` | `POST /api/v1/account/change_password` | read |  | 1 | Change the signed in person's own password, given the current one. Every other session of theirs ends; this one stays signed in. A token has no password and is refused. |
| `account.get` | `GET /api/v1/account` | read |  | 1 | Who this call is signed in as: the account and its role for a sign in, or that it is a token. Also whether this mixer has accounts at all. |
| `adbreak.end` | `POST /api/v1/adbreak/end` | operate |  | 1 | Cut a running ad short, or disarm one that is scheduled. |
| `adbreak.start` | `POST /api/v1/adbreak/start` | operate |  | 1 | Interrupt the programme with a clip, then rejoin live when it ends. |
| `agent.setup` | `POST /api/v1/agent/setup` | admin | yes | 1 | Set an AI agent tool up to use this mixer: its MCP config gets one entry, godwinmix, that runs this mixer's own executable, and its skills folder gets the GodwinMix skills. Other entries are kept and a changed file is copied aside first. dry_run answers every file it would write. The answer says how to start the tool and a first thing to ask it. |
| `agent.state` | `GET /api/v1/agent/state` | read |  | 1 | The compact document written for agents: the programme, each source's state and a motion score saying how much its picture is changing. |
| `agent.tools` | `POST /api/v1/agent/tools` | admin |  | 1 | The AI agent tools this mixer can set up, the ones installed on its machine first, each with what was found: a command on PATH or a config folder. |
| `audio.bus.add` | `POST /api/v1/audio/bus/add` | operate |  | 1 | Add a bus beside the programme mix, live. Nothing is built for buses until the first one. |
| `audio.bus.list` | `GET /api/v1/audio/bus/list` | read |  | 1 | The programme master, every bus with its sends, and the sources marked cue. |
| `audio.bus.remove` | `POST /api/v1/audio/bus/remove` | operate | yes | 1 | Take a bus out, live. Refused while an output takes its sound from it. |
| `audio.bus.set` | `POST /api/v1/audio/bus/set` | operate |  | 1 | Change a bus in place: its name, master, mute, the source a mix minus leaves out, or its sound card. |
| `audio.cue.set` | `POST /api/v1/audio/cue/set` | operate |  | 1 | Mark or clear a source for the cue bus. `solo` clears every other mark first. |
| `audio.device.list` | `GET /api/v1/audio/device/list` | read |  | 1 | The sound outputs on the mixer's machine that a bus can play on. |
| `audio.master.set` | `POST /api/v1/audio/master/set` | operate |  | 1 | Move the programme's master fader or mute. Only what is named moves. |
| `audio.send.set` | `POST /api/v1/audio/send/set` | operate |  | 1 | Set how much of one source goes to one bus. 0 takes it off the bus. |
| `channel.add` | `POST /api/v1/channels` | admin |  | 1 | Make a channel and its first key, which is in this answer. channel.key.reveal reads it again later. `feed` says what gives it its picture: {"kind": "programme"} for this mixer's programme, {"kind": "pull", "url": ...} for a stream it pulls, or an encoder publishing to it when left out. |
| `channel.certificate.generate` | `POST /api/v1/channels/certificate/generate` | admin |  | 1 | Make a self signed certificate for RTMPS, for this machine's addresses unless names are given. Encoders must be told to accept it; one from a certificate authority needs no such step. |
| `channel.certificate.set` | `POST /api/v1/channels/certificate/set` | admin |  | 1 | Give RTMPS a certificate: the PEM of the certificate (and its chain) and of its private key, as a certificate authority issued them. Checked before it is kept; the key is sealed and never read back. |
| `channel.destination.add` | `POST /api/v1/channels/{id}/destination/add` | admin |  | 1 | Send a channel's stream on to YouTube, Facebook, Twitch, an RTMP server or an SRT receiver as it arrives. Nothing is decoded or encoded. The key is write only. |
| `channel.destination.remove` | `POST /api/v1/channels/{id}/destination/remove` | admin | yes | 1 | Stop sending a channel's stream to one destination and forget it. The publisher and the other destinations are not touched. |
| `channel.destination.set` | `POST /api/v1/channels/{id}/destination` | admin |  | 1 | Change one of a channel's destinations, naming only what moves: a new key, another server, which stream it sends, on or off. A key left out is kept. |
| `channel.destination.to_output` | `POST /api/v1/channels/{id}/destination/to_output` | admin |  | 1 | Send the programme where one of a channel's destinations points, with its key and              format, as a new output. The key is read inside the core and never sent back.              `remove` (on unless false) takes the destination off the channel. |
| `channel.get` | `GET /api/v1/channels/{id}` | read |  | 1 | One channel. |
| `channel.key.add` | `POST /api/v1/channels/{id}/key/add` | admin |  | 1 | Make another key for a channel, to give to one more person or encoder. The key is in this answer, and channel.key.reveal reads it again later. |
| `channel.key.remove` | `POST /api/v1/channels/{id}/key/remove` | admin | yes | 1 | Take one key back. A publisher on air with it is cut off and the next one is turned away; the other keys are untouched. |
| `channel.key.reveal` | `POST /api/v1/channels/{id}/key/reveal` | admin |  | 1 | Read one key of a channel back, to give it to an encoder again. Admin only; a list shows only the last four characters. Each read is logged with who asked, never with the key. |
| `channel.link.add` | `POST /api/v1/channels/{id}/link/add` | admin |  | 1 | Add a link viewers can click on the channel's watch page: a label and an http or https address, shown at once unless `shown` is false, `below` the player or `over` it. Twelve at most on a channel. |
| `channel.link.list` | `POST /api/v1/channels/{id}/link/list` | read |  | 1 | A channel's viewer links, shown or hidden, in the order a viewer sees them. |
| `channel.link.remove` | `POST /api/v1/channels/{id}/link/remove` | admin | yes | 1 | Take a viewer link off a channel for good. To take it off the page for now, set `shown` false with channel.link.set instead. |
| `channel.link.set` | `POST /api/v1/channels/{id}/link` | admin |  | 1 | Change a viewer link's label, address or place, or show or hide it with `shown`. Viewers watching now see the change within a few seconds. Only what is named moves. |
| `channel.list` | `GET /api/v1/channels` | read |  | 1 | Every channel with its keys (as hints), what feeds it (this mixer's programme, an encoder, or an address it pulls) and how that is going, the address to publish to over each protocol it has on, and what is live on it; and which ingest ports are open and for which channels. |
| `channel.remove` | `DELETE /api/v1/channels/{id}` | admin | yes | 1 | Remove a channel and forget its keys. Sources it made that no scene holds go with it. |
| `channel.set` | `POST /api/v1/channels/{id}/set` | admin |  | 1 | Rename a channel, switch it on or off, or change its application name, whether its streams become sources, how its key is given, which protocols it takes (rtmp, srt, whip) or RTMPS and its port, or what feeds it (`feed`: programme, encoder, or pull with a url that is never read back). A port opens when the first channel needs it and closes when the last one stops. Only what is named moves. |
| `channel.thumbnail` | `POST /api/v1/channels/{id}/thumbnail` | read |  | 1 | A live channel stream's picture as a small JPEG in base64, {channel, stream, jpeg, width, height, at_ms}, or {pending: true, retry_after_ms} while the first keyframe is on its way. Keyframes only, about one a second, for ten seconds after an ask; nothing is decoded between asks. GET /api/v1/channels/{id}/streams/{stream}/thumbnail.jpg serves the JPEG itself. |
| `codec.list` | `GET /api/v1/codecs` | read |  | 1 | Every codec and element in the catalogue, which of them this machine actually has, and what it would pick. |
| `config.get` | `GET /api/v1/config` | admin |  | 1 | The mixer's settings: each key's value in the config file, its default, when a change to it takes effect, and which keys are waiting for a restart. Secrets say only whether one is set. |
| `config.reset` | `POST /api/v1/config/reset` | admin | yes | 1 | Put settings back to their defaults by taking them out of the config file. Answers like config.set. |
| `config.schema` | `GET /api/v1/config/schema` | read |  | 1 | Every setting config.set takes, as one JSON Schema: type, title, description, default, range or choices, and x-gmx-applies (live, next_source or restart). |
| `config.set` | `POST /api/v1/config/set` | admin | yes | 1 | Change settings in the config file, keeping its comments. Every value is checked first and nothing is written unless all of them fit. Live keys take effect at once; the answer says which wait for the next source or a restart. |
| `core.api` | `GET /api/v1/core/api` | read |  | 1 | Every method, event and type as JSON Schema. The same document as protocol.json and `godwinmix --api-info`. |
| `core.doctor` | `GET /api/v1/core/doctor` | read |  | 1 | The environment checks: GStreamer, the elements, the config, the disk and the ports. The same list `gmx doctor` prints. |
| `core.info` | `GET /api/v1/core/info` | read |  | 1 | What this core is, what it can do, and where its edges are. |
| `core.restart` | `POST /api/v1/core/restart` | admin | yes | 1 | Stop the mixer and have it started again, when something will start it again. On a supervised core (core.info restart.possible) it answers restarting: true and exits; the programme is off air until it is back. On a core started by hand it answers restarting: false, says how to restart it, and keeps running. |
| `core.session_log` | `GET /api/v1/core/session_log` | admin |  | 1 | The append only record of everything that happened, back as far as you ask. |
| `core.shutdown` | `POST /api/v1/core/shutdown` | admin | yes | 1 | Stop the mixer, and with it the programme. Nothing else takes the show off air, so this is deliberately its own call. |
| `core.startup_report` | `GET /api/v1/core/startup_report` | read |  | 1 | How long each stage of the start took, and what was over the 250 ms mark. |
| `core.status` | `GET /api/v1/core/status` | read |  | 1 | The full state: programme, every source, every output, the multiview grid, the encoder backend and any ad break. |
| `core.subscribe` | (none) | read |  | 1 | Subscribe to the event stream. WebSocket only: the core answers event/snapshot then deltas, ending every batch with event/flush. |
| `device.discover` | `POST /api/v1/device/discover` | operate |  | 1 | Ask every device plugin what it can see: cameras, NDI senders, publishers. Each candidate's params are ready for source.add. |
| `feed.add` | `POST /api/v1/feed/add` | operate |  | 1 | Add a live data feed: an http(s) address polled every `interval_s` (5 s at least, 30 by default, honouring ETag and Last-Modified), a ws(s) address whose messages are read as they come, or an http(s) event stream with format sse. Header values are sealed. |
| `feed.binding.add` | `POST /api/v1/feed/binding/add` | operate |  | 1 | Bind a value in a feed to a target: a source's param by path (`params.text`, `params.items`, `params.fields.headline`), a graphic's field through its update action, or a scene parameter. It writes at once if the feed has been read, and after that only when the value changes. |
| `feed.binding.pause` | `POST /api/v1/feed/binding/pause` | operate |  | 1 | Stop a binding writing, or start it again with paused false. Started again, it writes what the feed holds now. |
| `feed.binding.remove` | `POST /api/v1/feed/binding/remove` | operate |  | 1 | Forget a binding. What it wrote stays on air. |
| `feed.binding.set` | `POST /api/v1/feed/binding/set` | operate |  | 1 | Change a binding's selection or target. Only what is named changes, and the value is written again at once. |
| `feed.list` | `GET /api/v1/feed/list` | read |  | 1 | Every live data feed with its state (ok, failing with the reason, paused), when it was last read and last changed, and every binding with the value it last wrote. |
| `feed.pause` | `POST /api/v1/feed/pause` | operate |  | 1 | Stop reading a feed, or start it again with paused false. While paused nothing is fetched and nothing is written; what was written stays on air. |
| `feed.refresh` | `POST /api/v1/feed/refresh` | operate |  | 1 | Fetch a polled feed now rather than at the end of its interval. A pushed feed that is waiting to reconnect tries at once. |
| `feed.remove` | `POST /api/v1/feed/remove` | operate |  | 1 | Stop and forget a feed, its sealed headers and every binding that reads it. What they wrote stays on air until something else changes it. |
| `feed.set` | `POST /api/v1/feed/set` | operate |  | 1 | Change a feed's address, format, interval, timeout or headers. Only what is named changes; a header value of "__secret__" keeps the stored one. |
| `feed.test` | `POST /api/v1/feed/test` | operate |  | 1 | Fetch a feed once and show what came back: its top keys, a cut down copy, and every path with an example. With `select` (and `template`, `limit`, `join`) it also shows what that picks and what a binding would write. A path that picks nothing is refused with where it stopped and the keys there. Nothing is stored and nothing is written. |
| `filter.add` | `POST /api/v1/filters` | operate |  | 1 | Hang a filter on one source or on the programme, live. |
| `filter.cutout` | `POST /api/v1/filters/{id}/cutout` | read |  | 1 | Whether the cutouts are ready: how many are still opening their model,              and so draw nothing of the camera, and how many cut the person out. |
| `filter.list` | `GET /api/v1/filters` | read |  | 1 | Every filter in place, with what it is and where it sits. |
| `filter.remove` | `DELETE /api/v1/filters/{id}` | operate | yes | 1 | Take a filter out of the pipeline. |
| `filter.set` | `POST /api/v1/filters/{id}/set` | operate |  | 1 | Change a filter's settings in place. A filter that cannot take the change while running says so rather than being restarted behind your back. |
| `fx.assign` | `POST /api/v1/fx/assign` | operate |  | 1 | Choose the transition a take uses when it names none, for one scene or for every take. |
| `fx.fire` | `POST /api/v1/fx/fire` | operate |  | 1 | Play an effect over the programme once: drawn on top of whatever is on air until its clip ends. |
| `fx.import` | `POST /api/v1/fx/import` | operate |  | 1 | Import a transition or effect from a file, a folder or a zip on the mixer's machine, measuring what it is and where it covers the picture. |
| `fx.list` | `GET /api/v1/fx/list` | read |  | 1 | The imported transitions and effects, with what each is and whether it runs on the GPU here. |
| `fx.preview` | `POST /api/v1/fx/preview` | read |  | 1 | A moving preview of an item: twelve frames side by side in one JPEG, made once and kept. |
| `fx.remove` | `POST /api/v1/fx/remove` | operate | yes | 1 | Delete an imported item from the library. The starter set cannot be deleted. |
| `fx.set` | `POST /api/v1/fx/set` | operate |  | 1 | Change an imported item: its blend, its cut point, its length, whether it is a transition or an effect. |
| `gallery.duplicate` | `POST /api/v1/gallery/duplicate` | operate |  | 1 | Copy an item, shipped ones included, under a new name. |
| `gallery.edit` | `POST /api/v1/gallery/edit` | operate |  | 1 | Change an item's name, tags, description, zone or the values it fills its fields with. |
| `gallery.export` | `POST /api/v1/gallery/export` | operate |  | 1 | Write gallery items to one zip on the mixer, to carry a look to another mixer. |
| `gallery.import` | `POST /api/v1/gallery/import` | operate |  | 1 | Take files into the gallery: a gallery zip, an SVG, an HTML page or folder, an OGraf package, a picture or a clip. Each is checked; refused ones say why and how to fix them. |
| `gallery.list` | `GET /api/v1/gallery/list` | read |  | 1 | The Graphics gallery: every lower third, background, ticker, bug, title card, page, clip and virtual set, made here or shipped, with what each is and where it goes. |
| `gallery.place` | `POST /api/v1/gallery/place` | operate |  | 1 | Add a gallery item to a scene in its zone (a lower third low on the left, a background under everything, a bug in the corner), hidden until gallery.show. A set becomes a new scene. |
| `gallery.preview` | `POST /api/v1/gallery/preview` | read |  | 1 | A picture of a gallery item as it would land on the canvas, transparent parts over a checkerboard, drawn on demand. |
| `gallery.remove` | `POST /api/v1/gallery/remove` | operate | yes | 1 | Delete a saved item and its files. Refused while a source shows it. |
| `gallery.save` | `POST /api/v1/gallery/save` | operate |  | 1 | Save a graphic of any kind into the gallery with a name, tags and a description: an SVG template, an HTML page, a picture or clip, a ticker or text, or a virtual set. |
| `gallery.show` | `POST /api/v1/gallery/show` | operate |  | 1 | Show a placed gallery item on air, or hide it, taking its scene when that scene is not on air. For a set, take its scene. |
| `governor.calibrate` | `POST /api/v1/governor/calibrate` | admin |  | 1 | Measure this machine's encoders again, in the background, a few seconds of every core. Refused while anything is on air unless `confirm` is true. |
| `governor.status` | `GET /api/v1/governor/status` | read |  | 1 | The resource governor: when this machine was measured, what is in use and free on the CPU and each GPU encoder, and what was shed to keep the programme whole. |
| `gpu.rebalance` | `POST /api/v1/gpu/rebalance` | admin |  | 1 | Even the NVIDIA cards out: move the fewest channels placed by gpu auto from the busiest card to the idlest, by the work the governor holds on each. A channel placed by auto stays on its card while it runs, so this is the only thing that moves one, and each move restarts its encode. only limits it to some shows or channels; dry_run answers the moves and makes none. A station answers it. |
| `gpu.status` | `GET /api/v1/gpu/status` | read |  | 1 | Every NVIDIA GPU on this machine: encoder, decoder and 3D use, video memory, encoder sessions, temperature, power and clocks, now and over the last two minutes, and from a station the shows and channels converting on each. Read once a second from NVML or nvidia-smi while a client keeps asking, and not at all otherwise. No GPUs, and a note, on a machine without one. |
| `guest.invite.create` | `POST /api/v1/guest/invite/create` | admin |  | 1 | Invite a guest: a link with a key of its own that publishes only this guest's camera and microphone, as the source guest-<id>, and plays only this guest's return, the programme picture with everyone's sound but theirs. Answers the link and a QR code. It lasts a day unless expires_in_secs says otherwise. |
| `guest.invite.link` | `POST /api/v1/guest/invite/link` | admin |  | 1 | An invite's link and QR code again, to copy or show. |
| `guest.invite.list` | `GET /api/v1/guest/invite/list` | read |  | 1 | Every invite, without its key: the guest's name, when it runs out, whether they are invited, joining, live or gone, their source and return bus, and talkback. |
| `guest.invite.revoke` | `POST /api/v1/guest/invite/revoke` | admin | yes | 1 | Take an invite back. The guest's stream and return end at once, their source leaves every scene, and the link lets nobody in again. |
| `guest.talkback.set` | `POST /api/v1/guest/talkback/set` | operate |  | 1 | Talk to one guest, or every guest that has joined, off air: on adds the talkback source to their return, off takes it out. The talkback source is kept muted on the programme. source picks another input to talk with. |
| `headend.channel.add` | `POST /api/v1/headend/channel/add` | admin |  | 1 | Add channels: each a direct show with its input (UDP or RTP multicast or unicast MPEG-TS with a program, SRT, RTMP, RTSP, HLS or a file, and a backup), a profile (copy, a built in or saved one, or custom), its HLS output and any pushes. Checked and priced by show.add_many's dry run first; with dry_run nothing is made. Kept by the station across restarts. |
| `headend.channel.bulk` | `POST /api/v1/headend/channel/bulk` | admin |  | 1 | The same change to many channels at once: a profile (or custom settings), enabled, or the network card every multicast input joins on. |
| `headend.channel.follow` | `POST /api/v1/headend/channel/follow` | admin |  | 1 | Give channels taken over from the followed Flussonic config back to it: the station stops keeping them and runs them as the file says. |
| `headend.channel.list` | `GET /api/v1/headend/channel/list` | read |  | 1 | Every headend channel: the ones the station keeps (set up here, or imported), then the streams of the Flussonic config it follows, each with its input, profile, HLS settings, outputs and the show it runs as. Also every transcode profile, built in and saved, and the video encoders this machine has. |
| `headend.channel.remove` | `POST /api/v1/headend/channel/remove` | admin | yes | 1 | Remove channels and their shows. A stream of the followed Flussonic config is hidden from it, not deleted from the file; headend.channel.follow brings it back. |
| `headend.channel.update` | `POST /api/v1/headend/channel/update` | admin |  | 1 | Replace one channel whole. Only a change of input, profile or outputs makes its show again; a title or enabled moves in place. A stream of the followed Flussonic config is taken over: the station keeps it from then on and the file's later edits to it are not applied until headend.channel.follow. |
| `headend.export` | `POST /api/v1/headend/export` | read |  | 1 | The channels the station keeps, written in Flussonic's config language, with a note for each setting Flussonic has no word for. |
| `headend.import` | `POST /api/v1/headend/import` | admin |  | 1 | Make a Flussonic config into headend channels the station keeps, one per stream, each a show without compositing with its input, one HLS output and the transcoder line as its rendition, editable afterwards like any channel set up here. Takes the config's text or a path on the station's machine. A dry run, the default, answers the report (every stream, every line not carried, what the shows would cost) and makes nothing. |
| `headend.profile.remove` | `POST /api/v1/headend/profile/remove` | admin | yes | 1 | Remove a saved profile. One some channel takes is refused unless move_to names the profile those channels take instead. |
| `headend.profile.save` | `POST /api/v1/headend/profile/save` | admin |  | 1 | Save a transcode profile (codec, size and fit, bitrate, keyframes, deinterlace, the encoder on the GPU or the CPU, sound codec, bitrate and tracks), new or changed. Every channel that takes it follows the change. |
| `headend.scan` | `POST /api/v1/headend/scan` | admin |  | 1 | Listen to a multiplex (a multicast group and port, and the card) for a few seconds and list its programs: number, name and provider from the SDT, the PMT's streams, and the picture size, frame rate, sound codecs, channels and languages each one sent. Then add the ones wanted with headend.channel.add. |
| `headend.status` | `GET /api/v1/headend/status` | read |  | 1 | Whether this station follows a Flussonic config, which file, where Flussonic's URLs and API answer, and how many of its streams run as shows. |
| `hls.sign` | `POST /api/v1/hls/sign` | operate |  | 1 | A viewer link to one HLS output that stops working after a time, and can be held to one address. |
| `log.gst` | `POST /api/v1/log/gst` | admin |  | 1 | Raise GStreamer's own debug categories for a while, then let them fall back on their own. |
| `log.levels` | `GET /api/v1/log/levels` | read |  | 1 | Every log level override in force, and the GStreamer categories still raised. |
| `log.set` | `POST /api/v1/log/set` | admin |  | 1 | Change one instance's or one module's log level while the mixer runs. |
| `lut.import` | `POST /api/v1/lut/import` | operate |  | 1 | Import a .cube, .3dl or PNG LUT from the mixer's machine or the media library into the LUT library. |
| `lut.list` | `GET /api/v1/lut/list` | read |  | 1 | Every LUT the mixer has (camera conversions, built in looks, imported ones) and the saved presets. |
| `lut.preset.remove` | `POST /api/v1/lut/preset/remove` | operate | yes | 1 | Delete a saved preset. |
| `lut.preset.save` | `POST /api/v1/lut/preset/save` | operate |  | 1 | Save a look under a name: a LUT, how much of it, and a colour correction before it. |
| `lut.preview` | `POST /api/v1/lut/preview` | read |  | 1 | Small JPEG pictures of looks on a source, or on a test card, for a picker. |
| `lut.remove` | `POST /api/v1/lut/remove` | operate | yes | 1 | Delete an imported LUT. The built in ones cannot be deleted. |
| `machine.status` | `GET /api/v1/machine/status` | read |  | 1 | The machine itself: its name, cores, CPU use of every process, memory, how long it and this process have been up, and its load average. |
| `media.convert` | `POST /api/v1/media/{id}/convert` | operate |  | 1 | Transcode a library file to a web safe copy, in the background. |
| `media.folder.add` | `POST /api/v1/media/folder/add` | operate |  | 1 | Make a folder in the media library, inside another when the name has a / in it. |
| `media.folder.list` | `GET /api/v1/media/folder/list` | read |  | 1 | Every folder in the media library with how many files are in it, and every tag in use. |
| `media.folder.move` | `POST /api/v1/media/folder/move` | operate |  | 1 | Rename a media folder, move it into another folder or to the top, or both. Sources using its files follow. |
| `media.folder.remove` | `POST /api/v1/media/folder/remove` | operate |  | 1 | Remove a media folder, moving what is in it up a level or to the top first. No file is deleted. |
| `media.list` | `GET /api/v1/media` | read |  | 1 | The clips in the library, with durations, whether each has audio, its folder and its tags.              Narrow it by folder, tag or words. |
| `media.move` | `POST /api/v1/media/{id}/move` | operate |  | 1 | Move library files into another folder, or rename one, on disk. Sources using them follow. |
| `media.remove` | `DELETE /api/v1/media/{id}` | operate | yes | 1 | Delete a library file and its converted copy. Refused while it is a live source. |
| `media.tag` | `POST /api/v1/media/{id}/tag` | operate |  | 1 | Change the tags of one library file or several: replace them, add some, or take some off. |
| `media.upload` | `POST /api/v1/media/upload` | operate |  | 1 | Stream a file into the library. HTTP only: the body is the file. |
| `network.share` | `POST /api/v1/network/share` | admin | yes | 1 | Let phones and other computers on the same network reach this mixer (enabled: true), or keep it to this computer (false). The address is fixed while the mixer runs, so this restarts it on the same port and the programme is off air for a few seconds: under the desktop app, or under a supervisor when the address comes from the config file. Otherwise it answers restarting: false and says why. Refused on a mixer with no control token. |
| `node.discover` | `POST /api/v1/nodes/{id}/discover` | read |  | 1 | Look for nodes on the local network over mDNS. A network without multicast finds nothing and the [nodes] table in the config is the way there. |
| `node.enrol` | `POST /api/v1/nodes/{id}/enrol` | admin |  | 1 | Mint a one time enrolment token for a node. The answer carries the command to run on the other machine. The token is good for one enrolment and expires. |
| `node.get` | `GET /api/v1/nodes/{id}` | read |  | 1 | One node: its clock offset, how long since its last heartbeat, the plugins it has, and the instances it is hosting. |
| `node.list` | `GET /api/v1/nodes` | read |  | 1 | Every node this core knows about: the ones connected now, the ones that have gone quiet, and the ones the config expects that have never dialled in. |
| `node.remove` | `DELETE /api/v1/nodes/{id}` | admin | yes | 1 | Forget a node. Its bridge is closed, every token minted for a plugin on it is revoked, and its certificate stops working. Sources placed on it go to the slate until they are moved or the node enrols again. |
| `output.add` | `POST /api/v1/outputs` | operate |  | 1 | Send the programme to another destination. The encoder is shared, so adding one costs nothing on air. |
| `output.get` | `GET /api/v1/outputs/{id}` | read |  | 1 | One destination. |
| `output.list` | `GET /api/v1/outputs` | read |  | 1 | Every destination, with its state, reconnect count and how much is buffered. |
| `output.reconnect` | `POST /api/v1/outputs/{id}/reconnect` | operate |  | 1 | Drop and re-establish one destination's connection now, without waiting for its reconnect policy. |
| `output.remove` | `DELETE /api/v1/outputs/{id}` | operate | yes | 1 | Stop sending to a destination and forget it. Other outputs are unaffected. |
| `output.set` | `POST /api/v1/outputs/{id}/set` | operate |  | 1 | Change a destination in place: a new address with a new stream key, a new reconnect policy, a deeper outage buffer. The address is write only, so a client that only wants the buffer never has to hold the key. |
| `output.start` | `POST /api/v1/outputs/{id}/start` | operate |  | 1 | Send to a stopped destination again, with the address and key it kept. |
| `output.stop` | `POST /api/v1/outputs/{id}/stop` | operate |  | 1 | Stop sending the programme to one destination and keep it, address, key and all, for output.start. Viewers on that platform see the stream end. |
| `path.create` | `POST /api/v1/path/create` | operate |  | 1 | Make one new folder inside a folder path.list shows, and list it. A folder that is already there is listed rather than refused. |
| `path.list` | `GET /api/v1/path/list` | operate |  | 1 | The folders in one folder on the mixer, on any drive, and whether each is writable, for a folder picker. The roots offer home, the mixer's own folders and each drive or mounted volume. Files and hidden folders are never shown. |
| `pipeline.clock` | `GET /api/v1/pipeline/clock` | read |  | 1 | The clock every pipeline is running against, and how far each one has got. |
| `pipeline.dot` | `GET /api/v1/pipeline/dot` | read |  | 1 | One pipeline as a graphviz graph: every element, every pad and the caps negotiated between them. |
| `pipeline.latency` | `GET /api/v1/pipeline/latency` | read |  | 1 | How much delay one pipeline is carrying, and which stage put it there. |
| `pipeline.list` | `GET /api/v1/pipeline/list` | read |  | 1 | Every pipeline running right now, by the name the other pipeline methods accept. |
| `pipeline.queues` | `GET /api/v1/pipeline/queues` | read |  | 1 | Every queue in one pipeline with how full it is, fullest first. A queue that stays full is where the trouble is. |
| `plugin.add` | `POST /api/v1/plugins` | admin | yes | 1 | Install a plugin, while live, from any source form: a GitHub release (owner/repo), a git URL, cargo:, npm:, pypi:, a local directory, or a bare name looked up in the marketplaces this mixer knows. The signature and the api level are checked before anything is copied. |
| `plugin.describe` | `POST /api/v1/plugins/{id}/describe` | read |  | 1 | One plugin in full: its manifest, the settings schema of every provide, and the description from each SKILL.md. |
| `plugin.disable` | `POST /api/v1/plugins/{id}/disable` | admin |  | 1 | Turn a plugin off without uninstalling it. It registers nothing and runs no process until it is enabled again. |
| `plugin.enable` | `POST /api/v1/plugins/{id}/enable` | admin |  | 1 | Turn a plugin back on. It registers what it declares and its instances start. |
| `plugin.gallery` | `POST /api/v1/plugins/gallery` | read |  | 1 | Every plugin the marketplaces list, once each, with its pictures, stars, downloads and tier, whether it is installed here, and whether it runs on this machine. Install one by passing its `install` to plugin.add. The community index is read by default; a copy younger than ten minutes is used as it is, and the last copy is used when the network is not there. |
| `plugin.list` | `GET /api/v1/plugins` | read |  | 1 | Every plugin installed, with what it provides and what each running instance is costing in cpu, memory, latency, dropped buffers and restarts. |
| `plugin.reload` | `POST /api/v1/plugins/{id}/reload` | admin |  | 1 | Read a plugin's directory again and swap its running instances one at a time, with the freeze frame covering each. |
| `plugin.remove` | `DELETE /api/v1/plugins/{id}` | admin | yes | 1 | Uninstall a plugin and unwind everything it registered: its provides, its tools, its panels, its hooks and its discovery matchers. |
| `plugin.search` | `POST /api/v1/plugins/search` | read |  | 1 | Search every marketplace this mixer knows for a plugin, by name, description or kind. Answers what `gmx plugin add <name>` would install. |
| `plugin.settings.get` | `GET /api/v1/plugins/{id}/settings` | read |  | 1 | A plugin's settings as they stand, with its schema beside them. |
| `plugin.settings.set` | `POST /api/v1/plugins/{id}/settings` | admin |  | 1 | Change a plugin's settings. A plugin that cannot take a change while running says so rather than being restarted behind your back. |
| `plugin.stats` | `POST /api/v1/plugins/{id}/stats` | read |  | 1 | Per instance cpu, memory, media latency, dropped buffers and restarts, refreshed once a second. |
| `plugin.update` | `POST /api/v1/plugins/{id}/update` | admin | yes | 1 | Fetch a newer build of a plugin, install it beside the one that is running, and prove it starts. A build that does not answer `initialize` within ten seconds is rolled back and the plugin that was working stays working. |
| `presence.list` | `GET /api/v1/presence/list` | read |  | 1 | Every client connected to /rpc: its client id, token, label, device, the scene it says it is editing and when it connected. `you` marks the caller. |
| `presence.set` | `POST /api/v1/presence/set` | read |  | 1 | Tell everybody else which scene this connection is editing, or none, and optionally a name for the device. Changes nothing on air. |
| `preset.apply` | `POST /api/v1/preset/apply` | admin | yes | 1 | Put a preset on this core: its config, its scenes, its layout, its theme and its gallery mode. Pass dry_run to get the plan and write nothing. |
| `preset.list` | `GET /api/v1/preset/list` | read |  | 1 | Every preset this core can apply: the six built in, plus anything installed beside the binary or under ~/.godwinmix/presets. |
| `preset.save` | `POST /api/v1/preset/save` | admin |  | 1 | Turn this core's working setup into a preset directory somebody else can apply. Stream keys and the control token are replaced with placeholders. |
| `preview.close` | `POST /api/v1/preview/close` | read |  | 1 | Give up a raw frame socket. The socket goes when the last holder closes it. |
| `preview.open` | `POST /api/v1/preview/open` | read |  | 1 | Open a raw frame socket on this machine for a source or the programme, and answer with its path. No encode anywhere: a client on the same host reads the frames the mixer already has. Close it with preview.close. |
| `program.get` | `GET /api/v1/program` | read |  | 1 | What is on air, the programme running time, and what revert would go back to. |
| `program.golive` | `POST /api/v1/program/golive` | operate |  | 1 | One call to put a web page on air: add the page, add the destination, and take the page as soon as it renders. |
| `program.history` | `GET /api/v1/program/history` | read |  | 1 | The last hundred takes, newest first, with the token that asked for each. |
| `program.key.list` | `GET /api/v1/program/key/list` | read |  | 1 | The downstream keys on air, bottom first. |
| `program.key.set` | `POST /api/v1/program/key/set` | operate |  | 1 | Put a scene on air as a downstream key, above whatever is taken, or take it off. |
| `program.revert` | `POST /api/v1/program/revert` | operate |  | 1 | Take back to the shot before this one. |
| `program.take` | `POST /api/v1/program/take` | operate |  | 1 | Put a scene or a source on programme. The cut is instant and the outgoing stream is not disturbed. |
| `program.thumbnail` | `GET /api/v1/program/thumbnail` | read |  | 1 | What is on air as a small JPEG in base64, {jpeg, width, height, at_ms}, or {pending: true} while the first picture is on its way. An ask keeps one picture a second coming for ten seconds; nothing runs between asks. |
| `program.transitions` | `POST /api/v1/program/transitions` | read |  | 1 | Every transition a take may name on this core, with the params each reads, and what an item's enter and exit may be. |
| `project.export` | `POST /api/v1/project/export` | admin |  | 1 | This mixer as one project file: settings, sources, outputs and renditions, channels, scenes, the page's layout, and its clips by name and size. Keys only with include_secrets. |
| `project.import` | `POST /api/v1/project/import` | admin | yes | 1 | Open a project file: answers with what it would change (dry_run is true unless false is sent), then replaces this mixer's setup or merges beside it. Says which settings wait for a restart. |
| `prompter.get` | `GET /api/v1/prompter` | read |  | 1 | The prompter now: the script on it, its rows and markers, the position at at_ms on the mixer's clock, the speed in rows a second, whether it plays, and the look. |
| `prompter.load` | `POST /api/v1/prompter/load` | operate |  | 1 | Put a script on the prompter, at the top and paused unless play is true. |
| `prompter.pause` | `POST /api/v1/prompter/pause` | operate |  | 1 | Stop the prompter where it is. |
| `prompter.play` | `POST /api/v1/prompter/play` | operate |  | 1 | Start the prompter scrolling, at speed when given. From the end it starts again at the top. |
| `prompter.rows` | `POST /api/v1/prompter/rows` | read |  | 1 | The script on the prompter broken into rows at line_chars, the unit every position is counted in. A screen asks again when updated_ms or line_chars changes. |
| `prompter.script.get` | `GET /api/v1/prompter/script/get` | read |  | 1 | One prompter script with its text. |
| `prompter.script.list` | `GET /api/v1/prompter/script/list` | read |  | 1 | Every prompter script kept on the station, with its title, size and markers, and which one is on the prompter. Without the text. |
| `prompter.script.remove` | `POST /api/v1/prompter/script/remove` | operate |  | 1 | Forget a prompter script. When it is on the prompter the screens go empty. |
| `prompter.script.save` | `POST /api/v1/prompter/script/save` | operate |  | 1 | Make a prompter script or replace the one with the same id. A line starting with # is a marker; *word* is italic and **word** bold. Saving the script on the prompter changes every screen at once and keeps the place. |
| `prompter.seek` | `POST /api/v1/prompter/seek` | operate |  | 1 | Move the prompter: to a row, to a fraction of the way through, to a marker by name or number, a number of markers on or back (step), or a number of rows (by). |
| `prompter.set` | `POST /api/v1/prompter/set` | operate |  | 1 | Change how the text looks on every screen: line_chars (the text size, as characters a row), margin, mirror and the cue line. Only what is named changes. |
| `prompter.speed` | `POST /api/v1/prompter/speed` | operate |  | 1 | Set the speed in rows a second (speed), or change it (by). Negative scrolls back. The screens carry on from where they are, so it can be sent as often as wanted. |
| `rendition.plan` | `POST /api/v1/rendition/plan` | read |  | 1 | What the planner built for every output that asked for a rendition: each node, what it serves, which encoder and why, and the totals. |
| `rendition.presets` | `POST /api/v1/rendition/presets` | read |  | 1 | Every rendition preset, priced on this machine by the governor. One this machine cannot make says so, with why. |
| `replay.event.delete` | `POST /api/v1/replay/event/delete` | operate |  | 1 | Forget a replay event. The recording it pointed at is not touched. |
| `replay.event.list` | `GET /api/v1/replay/event/list` | read |  | 1 | Every replay event, oldest first. |
| `replay.event.rename` | `POST /api/v1/replay/event/rename` | operate |  | 1 | Give a replay event a name. |
| `replay.get` | `GET /api/v1/replay` | read |  | 1 | Whether replay is on, each angle's buffer depth and size, and every event. |
| `replay.mark` | `POST /api/v1/replay/mark` | operate |  | 1 | Set an in point (now, or `seconds` ago) or an out point, or make an event of the last `seconds`. |
| `replay.play` | `POST /api/v1/replay/play` | operate |  | 1 | Play an event, or the last seconds of an angle, on a replay source, added if it is not there. |
| `replay.save` | `POST /api/v1/replay/save` | operate |  | 1 | Write an event, or the whole buffer of one angle, to an MP4 in the media folder, without encoding it again. |
| `replay.set` | `POST /api/v1/replay/set` | operate |  | 1 | Change a playing replay's angle or speed, from the frame it is on. |
| `replay.start` | `POST /api/v1/replay/start` | operate |  | 1 | Record these angles, each the last `seconds`. Called again, it changes them in place. |
| `replay.stop` | `POST /api/v1/replay/stop` | operate | yes | 1 | Stop recording, free every buffer and forget every event. |
| `scene.add` | `POST /api/v1/scenes` | operate |  | 1 | Make an empty scene, or one built from a set of sources. |
| `scene.apply_graphic` | `POST /api/v1/scenes/apply_graphic` | operate |  | 1 | Fill a graphic that is on a scene, by field name, and optionally play it on or take it off. Answers with the records and, if asked, a still. |
| `scene.apply_layout` | `POST /api/v1/scenes/apply_layout` | operate |  | 1 | Apply a layout, making a scene or reshaping one that exists. Applying onto an existing scene keeps the item ids, so the change is a ramp and not a cut. |
| `scene.create_from` | `POST /api/v1/scenes/create_from` | operate |  | 1 | A scene from a set of sources, laid out by the built in layout for that count (full, two-box, three-box, quad, then a grid) or by a named one. Pictures from the media library become sources, and a keyed layout such as virtual-set guesses its key colour from the camera. |
| `scene.duplicate` | `POST /api/v1/scenes/{id}/duplicate` | operate |  | 1 | A copy of a scene with new ids throughout, so editing the copy cannot touch the original. |
| `scene.edit.apply` | `POST /api/v1/scenes/edit/apply` | operate |  | 1 | Write a draft back into the live document. Refused, with what changed and who changed it, when somebody changed the scene after the draft was taken; force: true applies it anyway. |
| `scene.edit.begin` | `POST /api/v1/scenes/edit/begin` | operate |  | 1 | Take a working copy of a scene. Editing is off air by default: the draft is written back on the next take of that scene, or when you apply it. |
| `scene.edit.discard` | `POST /api/v1/scenes/edit/discard` | operate |  | 1 | Throw a draft away. The live document is untouched. |
| `scene.export` | `GET /api/v1/scenes/export` | read |  | 1 | The whole collection: as JSON, or as a zip bundle carrying its assets with a hash each, which is what you send somebody. |
| `scene.get` | `GET /api/v1/scenes/{id}` | read |  | 1 | One scene: its records and where every item actually lands on the canvas. |
| `scene.graphic.list` | `GET /api/v1/scenes/graphic/list` | read |  | 1 | Every graphic template this core can place, with what each one takes. |
| `scene.history.mark` | `POST /api/v1/scenes/history/mark` | operate |  | 1 | Group the changes that follow into one undo step, until the next mark. This is what makes a drag of forty moves one Ctrl+Z. |
| `scene.import` | `POST /api/v1/scenes/import` | operate |  | 1 | Read a collection bundle, a zip or the directory it unpacks to, and add its scenes to this one. Answers with a relink report for any asset that did not come across. |
| `scene.import.obs` | `POST /api/v1/scenes/import/obs` | operate |  | 1 | Read an OBS Studio scene collection and add its scenes to this one. Send the file's text as `content` (what a page's file picker reads) or a `path` on the mixer's machine. With `add_sources: true` the sources the scenes draw are added through source.add, and the answer says which were added and why any were not. |
| `scene.item.add` | `POST /api/v1/scenes/item/add` | operate |  | 1 | Put something on a scene's canvas. With no transform it lands in the next free cell, so a drop never needs a dialog. |
| `scene.item.align` | `POST /api/v1/scenes/item/align` | operate |  | 1 | Line items up on an edge: left, right, top, bottom, center-x or center-y. |
| `scene.item.arrange_grid` | `POST /api/v1/scenes/item/arrange_grid` | operate |  | 1 | Lay items out in a grid of `cols` columns. |
| `scene.item.bind` | `POST /api/v1/scenes/item/bind` | operate |  | 1 | Bind a geometry property to an expression over the collection's parameters, so changing a number moves everything that follows it. |
| `scene.item.copy` | `GET /api/v1/scenes/item/copy` | operate |  | 1 | Copy an item into another scene. The copy keeps the transform and the filters and gets a new id. |
| `scene.item.cover_canvas` | `POST /api/v1/scenes/item/cover_canvas` | operate |  | 1 | Put items over the whole canvas, filling it and letting the overflow go. |
| `scene.item.distribute` | `POST /api/v1/scenes/item/distribute` | operate |  | 1 | Space items evenly between the two on the ends, horizontally or vertically. |
| `scene.item.filter.add` | `POST /api/v1/scenes/item/filter/add` | operate |  | 1 | Hang a filter on one item, so a camera keyed in one scene is not keyed in all of them. |
| `scene.item.filter.remove` | `POST /api/v1/scenes/item/filter/remove` | operate | yes | 1 | Take a filter off an item. |
| `scene.item.filter.set` | `POST /api/v1/scenes/item/filter/set` | operate |  | 1 | Change one of an item's filters, or turn it off without taking it out. |
| `scene.item.fit_to_canvas` | `POST /api/v1/scenes/item/fit_to_canvas` | operate |  | 1 | Put items over the whole canvas, keeping their aspect ratio inside it. |
| `scene.item.group` | `POST /api/v1/scenes/item/group` | operate |  | 1 | Put items into a group. The picture does not change. |
| `scene.item.match_size` | `POST /api/v1/scenes/item/match_size` | operate |  | 1 | Make items the same size as another one. |
| `scene.item.move` | `POST /api/v1/scenes/item/move` | operate |  | 1 | Move an item to another scene, keeping its transform and filters. |
| `scene.item.remove` | `POST /api/v1/scenes/item/remove` | operate | yes | 1 | Take an item off a scene. |
| `scene.item.reorder` | `POST /api/v1/scenes/item/reorder` | operate |  | 1 | Move an item up or down the stack, between two named neighbours. |
| `scene.item.schema` | `GET /api/v1/scenes/item/schema` | read |  | 1 | What one item type takes: a graphic's OGraf schema, or a source or filter plugin's settings schema. The same JSON Schema every client renders an inspector from. |
| `scene.item.set` | `POST /api/v1/scenes/item/set` | operate |  | 1 | Assign an item's properties. Only the keys named move; the rest are left alone, so calling it twice with the same body changes nothing the second time. |
| `scene.item.ungroup` | `POST /api/v1/scenes/item/ungroup` | operate |  | 1 | Take a group apart, leaving every child exactly where it looked. |
| `scene.layout.copy` | `GET /api/v1/scenes/layout/copy` | read |  | 1 | Read one scene's geometry, to paste onto another. |
| `scene.layout.list` | `GET /api/v1/scenes/layout/list` | read |  | 1 | The layouts that ship with the core, with the parameters each one takes. |
| `scene.layout.paste` | `POST /api/v1/scenes/layout/paste` | operate |  | 1 | Put one scene's geometry onto another's items, matched by name first and slot order second. Items that match nothing are left alone. |
| `scene.list` | `GET /api/v1/scenes` | read |  | 1 | Every scene in the collection, with how many items it has, the sources it draws and whether it is armed. |
| `scene.params.get` | `GET /api/v1/scenes/params/get` | read |  | 1 | The collection's typed parameters, readable without their values, so a client discovers what is fillable before filling it. |
| `scene.params.set` | `POST /api/v1/scenes/params/set` | operate |  | 1 | Set the collection's parameter values, declaring any that are new. A `{{name}}` in any string property of any item follows them, so one call changes every lower third that uses it. |
| `scene.preview.frame` | `GET /api/v1/scenes/preview/frame` | read |  | 1 | A still of the armed scene as base64 JPEG, the floor every client has. |
| `scene.preview.set` | `POST /api/v1/scenes/preview/set` | operate |  | 1 | Arm a scene. The armed scene is the preview, and program.take with no argument takes it. after_take sets what is armed after a take, for every client. |
| `scene.redo` | `POST /api/v1/scenes/redo` | operate |  | 1 | Put back what your undo took away. |
| `scene.remove` | `DELETE /api/v1/scenes/{id}` | operate | yes | 1 | Delete a scene. What is on air is not touched. |
| `scene.rename` | `POST /api/v1/scenes/{id}/rename` | operate |  | 1 | Change a scene's name, its colour, or both. Names and colours live on the document, so every client, the tally and an agent see the same ones. |
| `scene.transaction.abort` | `POST /api/v1/scenes/transaction/abort` | operate |  | 1 | Throw your batch away. What you changed in it goes back to where it was, except where somebody else has changed it since. |
| `scene.transaction.begin` | `POST /api/v1/scenes/transaction/begin` | operate |  | 1 | Start a batch. Everything you do until the commit applies on one frame or not at all, and undoes in one step. Other clients' edits go on meanwhile. |
| `scene.transaction.commit` | `POST /api/v1/scenes/transaction/commit` | operate |  | 1 | Apply the batch. |
| `scene.undo` | `POST /api/v1/scenes/undo` | operate |  | 1 | Undo your last change. Each client has its own stack, so this never takes back somebody else's. A drag marked with scene.history.mark undoes as one step. |
| `scene.validate` | `GET /api/v1/scenes/validate` | read |  | 1 | Overlaps, items off the canvas, safe area breaches and missing sources: what to fix before saying a scene is done. |
| `setup.get` | `GET /api/v1/setup` | read |  | 1 | Where one piece stands, without starting anything. |
| `setup.list` | `GET /api/v1/setup/list` | read |  | 1 | Where each piece the mixer sets up on first use stands: the browser renderer (`web`) and every first party plugin this copy carries. |
| `setup.start` | `POST /api/v1/setup/start` | operate |  | 1 | Set a piece up now, or join the set up already running, and answer at once with where it stands. Progress follows as `event/setup.changed`. Sources waiting on the piece start by themselves when it is ready. |
| `sfx.import` | `POST /api/v1/sfx/import` | operate |  | 1 | Import a wav, mp3, ogg, flac or m4a file into a pad. A pad of that name gets the new file. |
| `sfx.list` | `GET /api/v1/sfx/list` | read |  | 1 | Every sound pad, with its label, gain, bus and key, and the plays sounding now. |
| `sfx.play` | `POST /api/v1/sfx/play` | operate |  | 1 | Fire a pad once into the programme mix, or its bus. Several can sound at once. |
| `sfx.remove` | `POST /api/v1/sfx/remove` | operate | yes | 1 | Delete a pad and its file, stopping any play of it first. |
| `sfx.set` | `POST /api/v1/sfx/set` | operate |  | 1 | Change a pad's label, gain, bus or hotkey. Only what is named moves; an empty bus or hotkey clears it. |
| `sfx.stop` | `POST /api/v1/sfx/stop` | operate |  | 1 | Stop one play by id, every play of a pad by name, or with neither every pad sounding. |
| `show.add` | `POST /api/v1/shows` | admin |  | 1 | Make another show and start it: empty, a copy of a show (without its outputs, so nothing goes out twice), or from a project file. |
| `show.add_many` | `POST /api/v1/shows/add_many` | admin |  | 1 | Make many shows in one call, such as every channel of a headend. The whole batch is checked first. With dry_run (the default) nothing is made: the answer says what would be, what its renditions would cost and whether the governor would admit them. Without it, every show that fits is made and the rest are refused with why; a show is made whole or not at all. |
| `show.close` | `POST /api/v1/shows/{id}/close` | admin |  | 1 | Close a show from the page's tab row, as quitting closes the app: nothing of it is deleted. It stops, and stays stopped across a restart of the station, unless keep_running, when it carries on in the background. Refused for the last open show. show.open brings it back. |
| `show.list` | `GET /api/v1/shows` | read |  | 1 | Every show on this machine: its name, whether it is running, what is on air, what its outputs send and what its process costs. `current` is the show a client reaches when it names none. |
| `show.open` | `POST /api/v1/shows/{id}/open` | admin |  | 1 | Put a closed show back in the tab row. One that closing stopped starts again. |
| `show.output.add` | `POST /api/v1/shows/{id}/output/add` | admin |  | 1 | Send a show without compositing to another place: an address (SRT, RTMP, UDP, RTP or RIST), a platform and its key, or hls://<name> to serve it as HLS from this port. Left without a rendition it copies the input's bytes; with one it is planned and admitted by the governor. The key is write only. |
| `show.output.remove` | `POST /api/v1/shows/{id}/output/remove` | admin | yes | 1 | Stop one output of a show without compositing and forget it, key and all. |
| `show.output.set` | `POST /api/v1/shows/{id}/output` | admin |  | 1 | Change one output of a show without compositing, naming only what moves: another address, a new key, on or off, copy or a rendition. |
| `show.remove` | `DELETE /api/v1/shows/{id}` | admin | yes | 1 | Stop a show and remove it with its folder. Refused for the last show and for main, the show the station was started with. |
| `show.remove_many` | `POST /api/v1/shows/remove_many` | admin | yes | 1 | Stop and remove many shows. Each id that cannot go (main, or one not there) is refused with why, and the rest go. |
| `show.rename` | `POST /api/v1/shows/{id}/rename` | admin |  | 1 | Give a show another name. Its id stays. |
| `show.set` | `POST /api/v1/shows/{id}/set` | admin |  | 1 | Change a show's name, its input, or whether it composites. Turning compositing on starts a show process whose one source is the input and moves the outputs to it; turning it off hands them back to the direct host, when the show has one source and no scenes in use. A switch can take half a minute, so it answers at once with a task_id and the show as it is; task.get with that id carries this answer, with how long the outputs were off, once it is done. |
| `show.start` | `POST /api/v1/shows/{id}/start` | admin |  | 1 | Start a stopped or failed show. |
| `show.stats` | `POST /api/v1/shows/stats` | read |  | 1 | Health, input numbers and each output's numbers for many shows in one read, from what the station already holds, so it is cheap to call every second for two hundred shows. `fields` narrows it to health, input or outputs. |
| `show.stop` | `POST /api/v1/shows/{id}/stop` | admin |  | 1 | Stop a show. It keeps its config, and stays stopped when the station starts again, until show.start. |
| `snapshot.get` | `GET /api/v1/snapshot/{id}` | read |  | 1 | One JPEG: the whole contact sheet, the programme, or one source cut out of the mosaic. |
| `source.add` | `POST /api/v1/sources` | operate |  | 1 | Add a source while the mixer runs. Answers with the id it got and the whole source record. |
| `source.audio.set` | `POST /api/v1/sources/{id}/audio` | operate |  | 1 | Move a source's audio: the fader, the mute, and for a superimposed page the balance between its own sound and the videos under it. |
| `source.backup.return` | `POST /api/v1/sources/{id}/backup/return` | operate |  | 1 | Go back from the backup to the source now, over the rule's transition. Refused while the source has no picture. |
| `source.backup.stay` | `POST /api/v1/sources/{id}/backup/stay` | operate |  | 1 | Keep the backup on even once the source is back, until source.backup.return. |
| `source.duplicate` | `POST /api/v1/sources/{id}/duplicate` | operate |  | 1 | Add another source like one the mixer has: the same address and settings under a new id. A client cannot do this with source.add, because the address it is shown has everything after the host cut off. |
| `source.get` | `GET /api/v1/sources/{id}` | read |  | 1 | One source. Refused with the ids that exist when there is no such source. |
| `source.group` | `POST /api/v1/sources/{id}/group` | operate |  | 1 | Put sources in a tray folder. A tag for finding things, not a group on the canvas. |
| `source.key_color` | `POST /api/v1/sources/{id}/key_color` | read |  | 1 | The colour to key a source on: the colour at a point of its picture, or with no point the green or blue screen it stands in front of. |
| `source.list` | `GET /api/v1/sources` | read |  | 1 | Every source, with its state, whether it has video and audio, and its fader. |
| `source.missing` | `POST /api/v1/sources/{id}/missing` | read |  | 1 | Sources that are not running, and why: failed, could not be started (with the error and the action that fixes it), removed, or unknown. Pass the ids a scene draws, or none for every one the mixer knows about. |
| `source.on_loss.clear` | `POST /api/v1/sources/{id}/on_loss/clear` | operate |  | 1 | Take a source's backup away. If the backup is on now, the source is drawn as itself again at once. |
| `source.on_loss.set` | `POST /api/v1/sources/{id}/on_loss` | operate |  | 1 | Give a source a backup: another source drawn in its place, wherever it appears, once it has had no picture for after_secs, and taken off again when it is back. Only the fields named change; a source with no backup yet needs `backup`. |
| `source.page.input` | `POST /api/v1/sources/{id}/page/input` | operate |  | 1 | Click, scroll and type into a web page source, as a person would in a browser. Points are shares of the page from 0.0 to 1.0. Nothing waits on the page: events the renderer cannot keep up with are dropped and counted. |
| `source.page.navigate` | `POST /api/v1/sources/{id}/page/navigate` | operate |  | 1 | Take a web page source to another address, or back, forward or reload. A new address is kept as the source's own, so a saved project opens it there. |
| `source.remove` | `DELETE /api/v1/sources/{id}` | operate | yes | 1 | Remove a source. If it is on programme the mixer cuts to the slate first. |
| `source.restart` | `POST /api/v1/sources/{id}/restart` | operate |  | 1 | Build a source's pipeline again now, rather than waiting for its next retry. For a source that could not be started or was removed, use source.restore. |
| `source.restore` | `POST /api/v1/sources/{id}/restore` | operate |  | 1 | Put back a source that source.remove took away, as it was: same id, address, settings, fader and mute. The mixer remembers the last sixteen it removed, until it restarts. |
| `source.seek` | `POST /api/v1/sources/{id}/seek` | operate |  | 1 | Move a seekable source to a position. Answers with where it actually landed. |
| `source.set` | `POST /api/v1/sources/{id}/set` | operate |  | 1 | Change a running source: its name and colour, its params, or where it runs. The name and colour live on the scene document. Moving a source between the core, a sidecar and a node is `place`; the programme keeps its frame rate across the move and the compositor covers the swap. |
| `task.cancel` | `POST /api/v1/tasks/{id}/cancel` | operate |  | 1 | Ask a piece of long running work to stop. Cooperative: the answer says the request landed, not that the work has stopped yet. |
| `task.get` | `GET /api/v1/tasks/{id}` | read |  | 1 | How a piece of long running work is getting on, and its answer once it has one. |
| `task.list` | `GET /api/v1/tasks` | read |  | 1 | Every background job this core knows about, newest first. |
| `template.check` | `POST /api/v1/template/check` | read |  | 1 | Read an SVG or HTML template the way saving or drawing it would, and say what to fix. Writes nothing. |
| `template.fields` | `POST /api/v1/template/fields` | read |  | 1 | A running graphic's fields: each one's label, type, default and what it shows now. |
| `template.get` | `GET /api/v1/template` | read |  | 1 | One template, with its SVG or HTML as written. |
| `template.list` | `GET /api/v1/template/list` | read |  | 1 | The graphic templates: the built in packs and the SVG and HTML templates in the media library, each with its fields. |
| `template.save` | `POST /api/v1/template/save` | operate |  | 1 | Check an SVG or HTML template and write it into the media library. |
| `token.create` | `POST /api/v1/token/create` | admin |  | 1 | Make a token for one phone or tablet, with the read, operate (the default) or admin scope. The secret is in this answer and nowhere else: the mixer keeps only a digest of it. Open the page at https://<host>:<port>/#token=<token> to sign the device in. |
| `token.list` | `GET /api/v1/token/list` | admin |  | 1 | Every device token: its id, label, scope and when it was made. Never a secret. |
| `token.revoke` | `POST /api/v1/token/revoke` | admin | yes | 1 | Take a device token back. The device's next call is refused, including on a connection it already has open. |
| `tool.call` | `POST /api/v1/tool/call` | operate |  | 1 | Call one of a plugin's tools, in MCP's shape. The name is `<plugin>/<tool>`, or the bare tool name when only one plugin has it. |
| `ui.style.get` | `GET /api/v1/ui/style/get` | read |  | 1 | The operator's own stylesheet for the web UI, applied after the theme on every page of this install. Empty when there is none. |
| `ui.style.set` | `POST /api/v1/ui/style/set` | admin |  | 1 | Keep a stylesheet for the web UI, applied after the chosen theme on every page of this install: override the theme's custom properties (--accent, --bg and the rest) or add rules. 64 KiB at most. An empty `css` removes it and the theme is as it was. |
| `user.add` | `POST /api/v1/user/add` | admin |  | 1 | Make an account with a username, a role (view, operate or admin) and a password of at least 8 characters. The first account must be an admin, and once one exists the page asks everybody for a username and password instead of a token. |
| `user.list` | `GET /api/v1/user/list` | admin |  | 1 | Every account: its name, role, whether it is disabled, and how many sessions it has signed in. Never a password. |
| `user.remove` | `POST /api/v1/user/remove` | admin | yes | 1 | Remove an account and end every session it has at once. The last admin cannot be removed while other accounts remain. |
| `user.reset_password` | `POST /api/v1/user/reset_password` | admin |  | 1 | Give an account a new password, for somebody who forgot theirs. Every session it has ends, so whoever knew the old password is signed out. |
| `user.sessions` | `POST /api/v1/user/sessions` | admin |  | 1 | The signed in browsers, everybody's or one account's: when each signed in, from which address and browser, when it expires and when it was last seen. |
| `user.sign_out` | `POST /api/v1/user/sign_out` | admin |  | 1 | End sessions: one by its id, every session of one account by its name, or with neither every session of everybody. Each browser it ends is asked to sign in again on its next call. |
| `user.update` | `POST /api/v1/user/update` | admin |  | 1 | Change an account's role, confirm policy, or whether it is disabled. Disabling ends every session it has at once. The last admin cannot be disabled or given a lower role. |
| `vitals.get` | `GET /api/v1/vitals` | read |  | 1 | This show's health (its state and alarms, null in the first second) and the thresholds they are judged by. |
| `vitals.set` | `POST /api/v1/vitals/set` | operate |  | 1 | Change the alarm thresholds, or whether a mosaic is kept up for the black and freeze checks while nobody is looking. Fields left out keep their defaults; a duration of 0 switches that check off. Applies within a second. |

### Params and results

#### `account.change_password`

Change the signed in person's own password, given the current one. Every other session of theirs ends; this one stays signed in. A token has no password and is refused.

```json
{
  "params": {
    "$ref": "#/$defs/AccountPasswordRequest"
  },
  "result": {
    "$ref": "#/$defs/SignedOut"
  }
}
```

#### `account.get`

Who this call is signed in as: the account and its role for a sign in, or that it is a token. Also whether this mixer has accounts at all.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "$ref": "#/$defs/AccountInfo"
  }
}
```

#### `adbreak.end`

Cut a running ad short, or disarm one that is scheduled.

MCP tool `end_ad_break` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "type": "object"
  }
}
```

#### `adbreak.start`

Interrupt the programme with a clip, then rejoin live when it ends.

MCP tool `ad_break` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/AdBreakRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `agent.setup`

Set an AI agent tool up to use this mixer: its MCP config gets one entry, godwinmix, that runs this mixer's own executable, and its skills folder gets the GodwinMix skills. Other entries are kept and a changed file is copied aside first. dry_run answers every file it would write. The answer says how to start the tool and a first thing to ask it.

```json
{
  "params": {
    "$ref": "#/$defs/SetupRequest"
  },
  "result": {
    "$ref": "#/$defs/Setup"
  }
}
```

#### `agent.state`

The compact document written for agents: the programme, each source's state and a motion score saying how much its picture is changing.

MCP tool `agent_state` in the `minimal` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/AgentStateRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `agent.tools`

The AI agent tools this mixer can set up, the ones installed on its machine first, each with what was found: a command on PATH or a config folder.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "items": {
      "$ref": "#/$defs/Detected"
    },
    "type": "array"
  }
}
```

#### `audio.bus.add`

Add a bus beside the programme mix, live. Nothing is built for buses until the first one.

MCP tool `add_audio_bus` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint false.

```json
{
  "params": {
    "$ref": "#/$defs/BusConfig"
  },
  "result": {
    "$ref": "#/$defs/BusStatus"
  }
}
```

#### `audio.bus.list`

The programme master, every bus with its sends, and the sources marked cue.

MCP tool `list_audio_buses` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "$ref": "#/$defs/AudioStatus"
  }
}
```

#### `audio.bus.remove`

Take a bus out, live. Refused while an output takes its sound from it.

```json
{
  "params": {
    "$ref": "#/$defs/BusIdRequest"
  },
  "result": {
    "$ref": "#/$defs/BusIdRequest"
  }
}
```

#### `audio.bus.set`

Change a bus in place: its name, master, mute, the source a mix minus leaves out, or its sound card.

MCP tool `set_audio_bus` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/BusSetRequest"
  },
  "result": {
    "$ref": "#/$defs/BusStatus"
  }
}
```

#### `audio.cue.set`

Mark or clear a source for the cue bus. `solo` clears every other mark first.

MCP tool `set_audio_cue` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/CueSetRequest"
  },
  "result": {
    "$ref": "#/$defs/AudioStatus"
  }
}
```

#### `audio.device.list`

The sound outputs on the mixer's machine that a bus can play on.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "$ref": "#/$defs/AudioDeviceList"
  }
}
```

#### `audio.master.set`

Move the programme's master fader or mute. Only what is named moves.

MCP tool `set_master_audio` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/MasterSetRequest"
  },
  "result": {
    "$ref": "#/$defs/MasterConfig"
  }
}
```

#### `audio.send.set`

Set how much of one source goes to one bus. 0 takes it off the bus.

MCP tool `set_audio_send` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/SendSetRequest"
  },
  "result": {
    "$ref": "#/$defs/BusStatus"
  }
}
```

#### `channel.add`

Make a channel and its first key, which is in this answer. channel.key.reveal reads it again later. `feed` says what gives it its picture: {"kind": "programme"} for this mixer's programme, {"kind": "pull", "url": ...} for a stream it pulls, or an encoder publishing to it when left out.

MCP tool `add_channel` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint false.

```json
{
  "params": {
    "$ref": "#/$defs/ChannelAddRequest"
  },
  "result": {
    "$ref": "#/$defs/ChannelAdded"
  }
}
```

#### `channel.certificate.generate`

Make a self signed certificate for RTMPS, for this machine's addresses unless names are given. Encoders must be told to accept it; one from a certificate authority needs no such step.

```json
{
  "params": {
    "$ref": "#/$defs/CertificateGenerateRequest"
  },
  "result": {
    "$ref": "#/$defs/CertificateInfo"
  }
}
```

#### `channel.certificate.set`

Give RTMPS a certificate: the PEM of the certificate (and its chain) and of its private key, as a certificate authority issued them. Checked before it is kept; the key is sealed and never read back.

```json
{
  "params": {
    "$ref": "#/$defs/CertificateSetRequest"
  },
  "result": {
    "$ref": "#/$defs/CertificateInfo"
  }
}
```

#### `channel.destination.add`

Send a channel's stream on to YouTube, Facebook, Twitch, an RTMP server or an SRT receiver as it arrives. Nothing is decoded or encoded. The key is write only.

MCP tool `add_channel_destination` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/AddDestinationRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `channel.destination.remove`

Stop sending a channel's stream to one destination and forget it. The publisher and the other destinations are not touched.

MCP tool `remove_channel_destination` in the `search` profile: readOnlyHint false, destructiveHint true, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/RemoveDestinationRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `channel.destination.set`

Change one of a channel's destinations, naming only what moves: a new key, another server, which stream it sends, on or off. A key left out is kept.

MCP tool `set_channel_destination` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/SetDestinationRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `channel.destination.to_output`

Send the programme where one of a channel's destinations points, with its key and              format, as a new output. The key is read inside the core and never sent back.              `remove` (on unless false) takes the destination off the channel.

```json
{
  "params": {
    "$ref": "#/$defs/DestinationToOutputRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `channel.get`

One channel.

MCP tool `get_channel` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/IdRequest"
  },
  "result": {
    "$ref": "#/$defs/Channel"
  }
}
```

#### `channel.key.add`

Make another key for a channel, to give to one more person or encoder. The key is in this answer, and channel.key.reveal reads it again later.

```json
{
  "params": {
    "$ref": "#/$defs/ChannelKeyAddRequest"
  },
  "result": {
    "$ref": "#/$defs/KeyAdded"
  }
}
```

#### `channel.key.remove`

Take one key back. A publisher on air with it is cut off and the next one is turned away; the other keys are untouched.

```json
{
  "params": {
    "$ref": "#/$defs/ChannelKeyRemoveRequest"
  },
  "result": {
    "$ref": "#/$defs/Channel"
  }
}
```

#### `channel.key.reveal`

Read one key of a channel back, to give it to an encoder again. Admin only; a list shows only the last four characters. Each read is logged with who asked, never with the key.

```json
{
  "params": {
    "$ref": "#/$defs/ChannelKeyRevealRequest"
  },
  "result": {
    "$ref": "#/$defs/KeyRevealed"
  }
}
```

#### `channel.link.add`

Add a link viewers can click on the channel's watch page: a label and an http or https address, shown at once unless `shown` is false, `below` the player or `over` it. Twelve at most on a channel.

MCP tool `add_channel_link` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint false.

```json
{
  "params": {
    "$ref": "#/$defs/ChannelLinkAddRequest"
  },
  "result": {
    "$ref": "#/$defs/ChannelLinks"
  }
}
```

#### `channel.link.list`

A channel's viewer links, shown or hidden, in the order a viewer sees them.

```json
{
  "params": {
    "$ref": "#/$defs/IdRequest"
  },
  "result": {
    "$ref": "#/$defs/ChannelLinks"
  }
}
```

#### `channel.link.remove`

Take a viewer link off a channel for good. To take it off the page for now, set `shown` false with channel.link.set instead.

```json
{
  "params": {
    "$ref": "#/$defs/ChannelLinkRemoveRequest"
  },
  "result": {
    "$ref": "#/$defs/ChannelLinks"
  }
}
```

#### `channel.link.set`

Change a viewer link's label, address or place, or show or hide it with `shown`. Viewers watching now see the change within a few seconds. Only what is named moves.

MCP tool `set_channel_link` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/ChannelLinkSetRequest"
  },
  "result": {
    "$ref": "#/$defs/ChannelLinks"
  }
}
```

#### `channel.list`

Every channel with its keys (as hints), what feeds it (this mixer's programme, an encoder, or an address it pulls) and how that is going, the address to publish to over each protocol it has on, and what is live on it; and which ingest ports are open and for which channels.

MCP tool `list_channels` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "$ref": "#/$defs/ChannelList"
  }
}
```

#### `channel.remove`

Remove a channel and forget its keys. Sources it made that no scene holds go with it.

MCP tool `remove_channel` in the `search` profile: readOnlyHint false, destructiveHint true, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/IdRequest"
  },
  "result": {
    "$ref": "#/$defs/ChannelRemoved"
  }
}
```

#### `channel.set`

Rename a channel, switch it on or off, or change its application name, whether its streams become sources, how its key is given, which protocols it takes (rtmp, srt, whip) or RTMPS and its port, or what feeds it (`feed`: programme, encoder, or pull with a url that is never read back). A port opens when the first channel needs it and closes when the last one stops. Only what is named moves.

MCP tool `set_channel` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/ChannelSetRequest"
  },
  "result": {
    "$ref": "#/$defs/Channel"
  }
}
```

#### `channel.thumbnail`

A live channel stream's picture as a small JPEG in base64, {channel, stream, jpeg, width, height, at_ms}, or {pending: true, retry_after_ms} while the first keyframe is on its way. Keyframes only, about one a second, for ten seconds after an ask; nothing is decoded between asks. GET /api/v1/channels/{id}/streams/{stream}/thumbnail.jpg serves the JPEG itself.

```json
{
  "params": {
    "$ref": "#/$defs/ChannelThumbnailRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `codec.list`

Every codec and element in the catalogue, which of them this machine actually has, and what it would pick.

MCP tool `list_codecs` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "type": "object"
  }
}
```

#### `config.get`

The mixer's settings: each key's value in the config file, its default, when a change to it takes effect, and which keys are waiting for a restart. Secrets say only whether one is set.

```json
{
  "params": {
    "$ref": "#/$defs/ConfigGetRequest"
  },
  "result": {
    "$ref": "#/$defs/ConfigGetResult"
  }
}
```

#### `config.reset`

Put settings back to their defaults by taking them out of the config file. Answers like config.set.

```json
{
  "params": {
    "$ref": "#/$defs/ConfigResetRequest"
  },
  "result": {
    "$ref": "#/$defs/ConfigSetResult"
  }
}
```

#### `config.schema`

Every setting config.set takes, as one JSON Schema: type, title, description, default, range or choices, and x-gmx-applies (live, next_source or restart).

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "type": "object"
  }
}
```

#### `config.set`

Change settings in the config file, keeping its comments. Every value is checked first and nothing is written unless all of them fit. Live keys take effect at once; the answer says which wait for the next source or a restart.

```json
{
  "params": {
    "$ref": "#/$defs/ConfigSetRequest"
  },
  "result": {
    "$ref": "#/$defs/ConfigSetResult"
  }
}
```

#### `core.api`

Every method, event and type as JSON Schema. The same document as protocol.json and `godwinmix --api-info`.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "type": "object"
  }
}
```

#### `core.doctor`

The environment checks: GStreamer, the elements, the config, the disk and the ports. The same list `gmx doctor` prints.

MCP tool `doctor` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "type": "object"
  }
}
```

#### `core.info`

What this core is, what it can do, and where its edges are.

MCP tool `core_info` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "$ref": "#/$defs/CoreInfo"
  }
}
```

#### `core.restart`

Stop the mixer and have it started again, when something will start it again. On a supervised core (core.info restart.possible) it answers restarting: true and exits; the programme is off air until it is back. On a core started by hand it answers restarting: false, says how to restart it, and keeps running.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "$ref": "#/$defs/RestartAnswer"
  }
}
```

#### `core.session_log`

The append only record of everything that happened, back as far as you ask.

```json
{
  "params": {
    "$ref": "#/$defs/SessionLogRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `core.shutdown`

Stop the mixer, and with it the programme. Nothing else takes the show off air, so this is deliberately its own call.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "type": "object"
  }
}
```

#### `core.startup_report`

How long each stage of the start took, and what was over the 250 ms mark.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "type": "object"
  }
}
```

#### `core.status`

The full state: programme, every source, every output, the multiview grid, the encoder backend and any ad break.

MCP tool `status` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "$ref": "#/$defs/MixerStatus"
  }
}
```

#### `core.subscribe`

Subscribe to the event stream. WebSocket only: the core answers event/snapshot then deltas, ending every batch with event/flush.

```json
{
  "params": {
    "$ref": "#/$defs/SubscribeRequest"
  },
  "result": {
    "$ref": "#/$defs/SubscribeResult"
  }
}
```

#### `device.discover`

Ask every device plugin what it can see: cameras, NDI senders, publishers. Each candidate's params are ready for source.add.

MCP tool `discover_sources` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/DiscoverRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `feed.add`

Add a live data feed: an http(s) address polled every `interval_s` (5 s at least, 30 by default, honouring ETag and Last-Modified), a ws(s) address whose messages are read as they come, or an http(s) event stream with format sse. Header values are sealed.

MCP tool `add_feed` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint false.

```json
{
  "params": {
    "$ref": "#/$defs/FeedAddRequest"
  },
  "result": {
    "$ref": "#/$defs/FeedStatus"
  }
}
```

#### `feed.binding.add`

Bind a value in a feed to a target: a source's param by path (`params.text`, `params.items`, `params.fields.headline`), a graphic's field through its update action, or a scene parameter. It writes at once if the feed has been read, and after that only when the value changes.

MCP tool `bind_feed` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint false.

```json
{
  "params": {
    "$ref": "#/$defs/BindingAddRequest"
  },
  "result": {
    "$ref": "#/$defs/BindingStatus"
  }
}
```

#### `feed.binding.pause`

Stop a binding writing, or start it again with paused false. Started again, it writes what the feed holds now.

MCP tool `pause_feed_binding` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/PauseRequest"
  },
  "result": {
    "$ref": "#/$defs/BindingStatus"
  }
}
```

#### `feed.binding.remove`

Forget a binding. What it wrote stays on air.

MCP tool `remove_feed_binding` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/FeedIdRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `feed.binding.set`

Change a binding's selection or target. Only what is named changes, and the value is written again at once.

MCP tool `set_feed_binding` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/BindingSetRequest"
  },
  "result": {
    "$ref": "#/$defs/BindingStatus"
  }
}
```

#### `feed.list`

Every live data feed with its state (ok, failing with the reason, paused), when it was last read and last changed, and every binding with the value it last wrote.

MCP tool `list_feeds` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "$ref": "#/$defs/FeedList"
  }
}
```

#### `feed.pause`

Stop reading a feed, or start it again with paused false. While paused nothing is fetched and nothing is written; what was written stays on air.

MCP tool `pause_feed` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/PauseRequest"
  },
  "result": {
    "$ref": "#/$defs/FeedStatus"
  }
}
```

#### `feed.refresh`

Fetch a polled feed now rather than at the end of its interval. A pushed feed that is waiting to reconnect tries at once.

MCP tool `refresh_feed` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint false.

```json
{
  "params": {
    "$ref": "#/$defs/FeedIdRequest"
  },
  "result": {
    "$ref": "#/$defs/FeedStatus"
  }
}
```

#### `feed.remove`

Stop and forget a feed, its sealed headers and every binding that reads it. What they wrote stays on air until something else changes it.

MCP tool `remove_feed` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/FeedIdRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `feed.set`

Change a feed's address, format, interval, timeout or headers. Only what is named changes; a header value of "__secret__" keeps the stored one.

MCP tool `set_feed` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/FeedSetRequest"
  },
  "result": {
    "$ref": "#/$defs/FeedStatus"
  }
}
```

#### `feed.test`

Fetch a feed once and show what came back: its top keys, a cut down copy, and every path with an example. With `select` (and `template`, `limit`, `join`) it also shows what that picks and what a binding would write. A path that picks nothing is refused with where it stopped and the keys there. Nothing is stored and nothing is written.

MCP tool `test_feed` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/FeedTestRequest"
  },
  "result": {
    "$ref": "#/$defs/FeedTestResult"
  }
}
```

#### `filter.add`

Hang a filter on one source or on the programme, live.

MCP tool `add_filter` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/AddFilterRequest"
  },
  "result": {
    "$ref": "#/$defs/FilterRecord"
  }
}
```

#### `filter.cutout`

Whether the cutouts are ready: how many are still opening their model,              and so draw nothing of the camera, and how many cut the person out.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "$ref": "#/$defs/CutoutReadiness"
  }
}
```

#### `filter.list`

Every filter in place, with what it is and where it sits.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "$ref": "#/$defs/FilterListing"
  }
}
```

#### `filter.remove`

Take a filter out of the pipeline.

```json
{
  "params": {
    "$ref": "#/$defs/FilterIdRequest"
  },
  "result": {
    "$ref": "#/$defs/FilterRemoved"
  }
}
```

#### `filter.set`

Change a filter's settings in place. A filter that cannot take the change while running says so rather than being restarted behind your back.

```json
{
  "params": {
    "$ref": "#/$defs/SetFilterRequest"
  },
  "result": {
    "$ref": "#/$defs/FilterRecord"
  }
}
```

#### `fx.assign`

Choose the transition a take uses when it names none, for one scene or for every take.

MCP tool `assign_transition` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/FxAssignRequest"
  },
  "result": {
    "$ref": "#/$defs/FxAssignments"
  }
}
```

#### `fx.fire`

Play an effect over the programme once: drawn on top of whatever is on air until its clip ends.

MCP tool `fire_fx` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint false.

```json
{
  "params": {
    "$ref": "#/$defs/FxFireRequest"
  },
  "result": {
    "$ref": "#/$defs/FxFired"
  }
}
```

#### `fx.import`

Import a transition or effect from a file, a folder or a zip on the mixer's machine, measuring what it is and where it covers the picture.

MCP tool `import_fx` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint false.

```json
{
  "params": {
    "$ref": "#/$defs/FxImportRequest"
  },
  "result": {
    "$ref": "#/$defs/FxImported"
  }
}
```

#### `fx.list`

The imported transitions and effects, with what each is and whether it runs on the GPU here.

MCP tool `list_fx` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/FxListRequest"
  },
  "result": {
    "$ref": "#/$defs/FxList"
  }
}
```

#### `fx.preview`

A moving preview of an item: twelve frames side by side in one JPEG, made once and kept.

MCP tool `preview_fx` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/FxNameRequest"
  },
  "result": {
    "$ref": "#/$defs/FxPreview"
  }
}
```

#### `fx.remove`

Delete an imported item from the library. The starter set cannot be deleted.

MCP tool `remove_fx` in the `search` profile: readOnlyHint false, destructiveHint true, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/FxNameRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `fx.set`

Change an imported item: its blend, its cut point, its length, whether it is a transition or an effect.

MCP tool `set_fx` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/FxSetRequest"
  },
  "result": {
    "$ref": "#/$defs/FxEntry"
  }
}
```

#### `gallery.duplicate`

Copy an item, shipped ones included, under a new name.

MCP tool `duplicate_graphic` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint false.

```json
{
  "params": {
    "$ref": "#/$defs/GalleryDuplicateRequest"
  },
  "result": {
    "$ref": "#/$defs/GallerySaved"
  }
}
```

#### `gallery.edit`

Change an item's name, tags, description, zone or the values it fills its fields with.

MCP tool `edit_graphic` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/GalleryEditRequest"
  },
  "result": {
    "$ref": "#/$defs/GallerySaved"
  }
}
```

#### `gallery.export`

Write gallery items to one zip on the mixer, to carry a look to another mixer.

MCP tool `export_graphics` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint false.

```json
{
  "params": {
    "$ref": "#/$defs/GalleryExportRequest"
  },
  "result": {
    "$ref": "#/$defs/GalleryExported"
  }
}
```

#### `gallery.import`

Take files into the gallery: a gallery zip, an SVG, an HTML page or folder, an OGraf package, a picture or a clip. Each is checked; refused ones say why and how to fix them.

MCP tool `import_graphics` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint false.

```json
{
  "params": {
    "$ref": "#/$defs/GalleryImportRequest"
  },
  "result": {
    "$ref": "#/$defs/GalleryImported"
  }
}
```

#### `gallery.list`

The Graphics gallery: every lower third, background, ticker, bug, title card, page, clip and virtual set, made here or shipped, with what each is and where it goes.

MCP tool `list_graphics` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/GalleryListRequest"
  },
  "result": {
    "$ref": "#/$defs/GalleryList"
  }
}
```

#### `gallery.place`

Add a gallery item to a scene in its zone (a lower third low on the left, a background under everything, a bug in the corner), hidden until gallery.show. A set becomes a new scene.

MCP tool `place_graphic` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint false.

```json
{
  "params": {
    "$ref": "#/$defs/GalleryPlaceRequest"
  },
  "result": {
    "$ref": "#/$defs/GalleryPlaced"
  }
}
```

#### `gallery.preview`

A picture of a gallery item as it would land on the canvas, transparent parts over a checkerboard, drawn on demand.

MCP tool `preview_graphic` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/GalleryPreviewRequest"
  },
  "result": {
    "$ref": "#/$defs/GalleryPreview"
  }
}
```

#### `gallery.remove`

Delete a saved item and its files. Refused while a source shows it.

MCP tool `remove_graphic` in the `search` profile: readOnlyHint false, destructiveHint true, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/GalleryIdRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `gallery.save`

Save a graphic of any kind into the gallery with a name, tags and a description: an SVG template, an HTML page, a picture or clip, a ticker or text, or a virtual set.

MCP tool `save_graphic` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint false.

```json
{
  "params": {
    "$ref": "#/$defs/GallerySaveRequest"
  },
  "result": {
    "$ref": "#/$defs/GallerySaved"
  }
}
```

#### `gallery.show`

Show a placed gallery item on air, or hide it, taking its scene when that scene is not on air. For a set, take its scene.

MCP tool `show_graphic` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint false.

```json
{
  "params": {
    "$ref": "#/$defs/GalleryShowRequest"
  },
  "result": {
    "$ref": "#/$defs/GalleryShown"
  }
}
```

#### `governor.calibrate`

Measure this machine's encoders again, in the background, a few seconds of every core. Refused while anything is on air unless `confirm` is true.

MCP tool `calibrate_governor` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/CalibrateRequest"
  },
  "result": {
    "$ref": "#/$defs/CalibrateResult"
  }
}
```

#### `governor.status`

The resource governor: when this machine was measured, what is in use and free on the CPU and each GPU encoder, and what was shed to keep the programme whole.

MCP tool `governor_status` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "$ref": "#/$defs/GovernorStatus"
  }
}
```

#### `gpu.rebalance`

Even the NVIDIA cards out: move the fewest channels placed by gpu auto from the busiest card to the idlest, by the work the governor holds on each. A channel placed by auto stays on its card while it runs, so this is the only thing that moves one, and each move restarts its encode. only limits it to some shows or channels; dry_run answers the moves and makes none. A station answers it.

MCP tool `rebalance_gpus` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint false.

```json
{
  "params": {
    "$ref": "#/$defs/GpuRebalanceRequest"
  },
  "result": {
    "$ref": "#/$defs/GpuRebalance"
  }
}
```

#### `gpu.status`

Every NVIDIA GPU on this machine: encoder, decoder and 3D use, video memory, encoder sessions, temperature, power and clocks, now and over the last two minutes, and from a station the shows and channels converting on each. Read once a second from NVML or nvidia-smi while a client keeps asking, and not at all otherwise. No GPUs, and a note, on a machine without one.

MCP tool `gpu_status` in the `headend` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/GpuStatusRequest"
  },
  "result": {
    "$ref": "#/$defs/GpuStatus"
  }
}
```

#### `guest.invite.create`

Invite a guest: a link with a key of its own that publishes only this guest's camera and microphone, as the source guest-<id>, and plays only this guest's return, the programme picture with everyone's sound but theirs. Answers the link and a QR code. It lasts a day unless expires_in_secs says otherwise.

MCP tool `create_guest_invite` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint false.

```json
{
  "params": {
    "$ref": "#/$defs/InviteCreateRequest"
  },
  "result": {
    "$ref": "#/$defs/InviteCreated"
  }
}
```

#### `guest.invite.link`

An invite's link and QR code again, to copy or show.

```json
{
  "params": {
    "$ref": "#/$defs/InviteIdRequest"
  },
  "result": {
    "$ref": "#/$defs/InviteLink"
  }
}
```

#### `guest.invite.list`

Every invite, without its key: the guest's name, when it runs out, whether they are invited, joining, live or gone, their source and return bus, and talkback.

MCP tool `list_guests` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "$ref": "#/$defs/GuestList"
  }
}
```

#### `guest.invite.revoke`

Take an invite back. The guest's stream and return end at once, their source leaves every scene, and the link lets nobody in again.

```json
{
  "params": {
    "$ref": "#/$defs/InviteIdRequest"
  },
  "result": {
    "$ref": "#/$defs/InviteRevoked"
  }
}
```

#### `guest.talkback.set`

Talk to one guest, or every guest that has joined, off air: on adds the talkback source to their return, off takes it out. The talkback source is kept muted on the programme. source picks another input to talk with.

```json
{
  "params": {
    "$ref": "#/$defs/TalkbackRequest"
  },
  "result": {
    "$ref": "#/$defs/GuestList"
  }
}
```

#### `headend.channel.add`

Add channels: each a direct show with its input (UDP or RTP multicast or unicast MPEG-TS with a program, SRT, RTMP, RTSP, HLS or a file, and a backup), a profile (copy, a built in or saved one, or custom), its HLS output and any pushes. Checked and priced by show.add_many's dry run first; with dry_run nothing is made. Kept by the station across restarts.

MCP tool `add_headend_channels` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint false.

```json
{
  "params": {
    "$ref": "#/$defs/ChannelAddRequest2"
  },
  "result": {
    "$ref": "#/$defs/ChannelChange"
  }
}
```

#### `headend.channel.bulk`

The same change to many channels at once: a profile (or custom settings), enabled, or the network card every multicast input joins on.

MCP tool `bulk_edit_headend_channels` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/ChannelBulkRequest"
  },
  "result": {
    "$ref": "#/$defs/ChannelChange"
  }
}
```

#### `headend.channel.follow`

Give channels taken over from the followed Flussonic config back to it: the station stops keeping them and runs them as the file says.

MCP tool `follow_flussonic_again` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/ChannelNames"
  },
  "result": {
    "$ref": "#/$defs/ChannelChange"
  }
}
```

#### `headend.channel.list`

Every headend channel: the ones the station keeps (set up here, or imported), then the streams of the Flussonic config it follows, each with its input, profile, HLS settings, outputs and the show it runs as. Also every transcode profile, built in and saved, and the video encoders this machine has.

MCP tool `headend_channels` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "$ref": "#/$defs/HeadendSetup"
  }
}
```

#### `headend.channel.remove`

Remove channels and their shows. A stream of the followed Flussonic config is hidden from it, not deleted from the file; headend.channel.follow brings it back.

MCP tool `remove_headend_channels` in the `search` profile: readOnlyHint false, destructiveHint true, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/ChannelNames"
  },
  "result": {
    "$ref": "#/$defs/ChannelChange"
  }
}
```

#### `headend.channel.update`

Replace one channel whole. Only a change of input, profile or outputs makes its show again; a title or enabled moves in place. A stream of the followed Flussonic config is taken over: the station keeps it from then on and the file's later edits to it are not applied until headend.channel.follow.

MCP tool `update_headend_channel` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/ChannelUpdateRequest"
  },
  "result": {
    "$ref": "#/$defs/ChannelChange"
  }
}
```

#### `headend.export`

The channels the station keeps, written in Flussonic's config language, with a note for each setting Flussonic has no word for.

MCP tool `export_flussonic` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "$ref": "#/$defs/HeadendExport"
  }
}
```

#### `headend.import`

Make a Flussonic config into headend channels the station keeps, one per stream, each a show without compositing with its input, one HLS output and the transcoder line as its rendition, editable afterwards like any channel set up here. Takes the config's text or a path on the station's machine. A dry run, the default, answers the report (every stream, every line not carried, what the shows would cost) and makes nothing.

MCP tool `import_flussonic` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint false.

```json
{
  "params": {
    "$ref": "#/$defs/HeadendImportRequest"
  },
  "result": {
    "$ref": "#/$defs/HeadendImportReport"
  }
}
```

#### `headend.profile.remove`

Remove a saved profile. One some channel takes is refused unless move_to names the profile those channels take instead.

MCP tool `remove_transcode_profile` in the `search` profile: readOnlyHint false, destructiveHint true, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/ProfileRemoveRequest"
  },
  "result": {
    "$ref": "#/$defs/ProfileChange"
  }
}
```

#### `headend.profile.save`

Save a transcode profile (codec, size and fit, bitrate, keyframes, deinterlace, the encoder on the GPU or the CPU, sound codec, bitrate and tracks), new or changed. Every channel that takes it follows the change.

MCP tool `save_transcode_profile` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/ProfileSaveRequest"
  },
  "result": {
    "$ref": "#/$defs/ProfileChange"
  }
}
```

#### `headend.scan`

Listen to a multiplex (a multicast group and port, and the card) for a few seconds and list its programs: number, name and provider from the SDT, the PMT's streams, and the picture size, frame rate, sound codecs, channels and languages each one sent. Then add the ones wanted with headend.channel.add.

MCP tool `scan_feed` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/ScanRequest"
  },
  "result": {
    "$ref": "#/$defs/ScanResult"
  }
}
```

#### `headend.status`

Whether this station follows a Flussonic config, which file, where Flussonic's URLs and API answer, and how many of its streams run as shows.

MCP tool `headend_status` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "$ref": "#/$defs/HeadendStatus"
  }
}
```

#### `hls.sign`

A viewer link to one HLS output that stops working after a time, and can be held to one address.

MCP tool `sign_viewer_link` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/SignRequest"
  },
  "result": {
    "$ref": "#/$defs/SignedLink"
  }
}
```

#### `log.gst`

Raise GStreamer's own debug categories for a while, then let them fall back on their own.

```json
{
  "params": {
    "$ref": "#/$defs/LogGstRequest"
  },
  "result": {
    "$ref": "#/$defs/LogGstResult"
  }
}
```

#### `log.levels`

Every log level override in force, and the GStreamer categories still raised.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "type": "object"
  }
}
```

#### `log.set`

Change one instance's or one module's log level while the mixer runs.

```json
{
  "params": {
    "$ref": "#/$defs/LogSetRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `lut.import`

Import a .cube, .3dl or PNG LUT from the mixer's machine or the media library into the LUT library.

MCP tool `import_lut` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint false.

```json
{
  "params": {
    "$ref": "#/$defs/LutImportRequest"
  },
  "result": {
    "$ref": "#/$defs/LutImported"
  }
}
```

#### `lut.list`

Every LUT the mixer has (camera conversions, built in looks, imported ones) and the saved presets.

MCP tool `list_luts` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/LutListRequest"
  },
  "result": {
    "$ref": "#/$defs/LutList"
  }
}
```

#### `lut.preset.remove`

Delete a saved preset.

MCP tool `remove_lut_preset` in the `search` profile: readOnlyHint false, destructiveHint true, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/LutNameRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `lut.preset.save`

Save a look under a name: a LUT, how much of it, and a colour correction before it.

MCP tool `save_lut_preset` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/LutPreset"
  },
  "result": {
    "$ref": "#/$defs/LutPreset"
  }
}
```

#### `lut.preview`

Small JPEG pictures of looks on a source, or on a test card, for a picker.

MCP tool `preview_luts` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/LutPreviewRequest"
  },
  "result": {
    "$ref": "#/$defs/LutPreviews"
  }
}
```

#### `lut.remove`

Delete an imported LUT. The built in ones cannot be deleted.

MCP tool `remove_lut` in the `search` profile: readOnlyHint false, destructiveHint true, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/LutNameRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `machine.status`

The machine itself: its name, cores, CPU use of every process, memory, how long it and this process have been up, and its load average.

MCP tool `machine_status` in the `headend` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "$ref": "#/$defs/MachineStatus"
  }
}
```

#### `media.convert`

Transcode a library file to a web safe copy, in the background.

MCP tool `convert_media` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/NameRequest"
  },
  "result": {
    "$ref": "#/$defs/ConversionState"
  }
}
```

#### `media.folder.add`

Make a folder in the media library, inside another when the name has a / in it.

MCP tool `add_media_folder` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/MediaFolderAddRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `media.folder.list`

Every folder in the media library with how many files are in it, and every tag in use.

MCP tool `list_media_folders` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "$ref": "#/$defs/MediaFolders"
  }
}
```

#### `media.folder.move`

Rename a media folder, move it into another folder or to the top, or both. Sources using its files follow.

MCP tool `move_media_folder` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint false.

```json
{
  "params": {
    "$ref": "#/$defs/MediaFolderMoveRequest"
  },
  "result": {
    "$ref": "#/$defs/MediaMoved"
  }
}
```

#### `media.folder.remove`

Remove a media folder, moving what is in it up a level or to the top first. No file is deleted.

MCP tool `remove_media_folder` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint false.

```json
{
  "params": {
    "$ref": "#/$defs/MediaFolderRemoveRequest"
  },
  "result": {
    "$ref": "#/$defs/MediaMoved"
  }
}
```

#### `media.list`

The clips in the library, with durations, whether each has audio, its folder and its tags.              Narrow it by folder, tag or words.

MCP tool `list_media` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/MediaListRequest"
  },
  "result": {
    "$ref": "#/$defs/MediaListing"
  }
}
```

#### `media.move`

Move library files into another folder, or rename one, on disk. Sources using them follow.

MCP tool `move_media` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint false.

```json
{
  "params": {
    "$ref": "#/$defs/MediaMoveRequest"
  },
  "result": {
    "$ref": "#/$defs/MediaMoved"
  }
}
```

#### `media.remove`

Delete a library file and its converted copy. Refused while it is a live source.

MCP tool `remove_media` in the `search` profile: readOnlyHint false, destructiveHint true, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/NameRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `media.tag`

Change the tags of one library file or several: replace them, add some, or take some off.

MCP tool `tag_media` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/MediaTagRequest"
  },
  "result": {
    "items": {
      "$ref": "#/$defs/MediaTagged"
    },
    "type": "array"
  }
}
```

#### `media.upload`

Stream a file into the library. HTTP only: the body is the file.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "type": "object"
  }
}
```

#### `network.share`

Let phones and other computers on the same network reach this mixer (enabled: true), or keep it to this computer (false). The address is fixed while the mixer runs, so this restarts it on the same port and the programme is off air for a few seconds: under the desktop app, or under a supervisor when the address comes from the config file. Otherwise it answers restarting: false and says why. Refused on a mixer with no control token.

```json
{
  "params": {
    "$ref": "#/$defs/NetworkShareRequest"
  },
  "result": {
    "$ref": "#/$defs/RestartAnswer"
  }
}
```

#### `node.discover`

Look for nodes on the local network over mDNS. A network without multicast finds nothing and the [nodes] table in the config is the way there.

```json
{
  "params": {
    "$ref": "#/$defs/DiscoverRequest2"
  },
  "result": {
    "$ref": "#/$defs/DiscoverAnswer"
  }
}
```

#### `node.enrol`

Mint a one time enrolment token for a node. The answer carries the command to run on the other machine. The token is good for one enrolment and expires.

```json
{
  "params": {
    "$ref": "#/$defs/EnrolRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `node.get`

One node: its clock offset, how long since its last heartbeat, the plugins it has, and the instances it is hosting.

```json
{
  "params": {
    "$ref": "#/$defs/NodeName"
  },
  "result": {
    "$ref": "#/$defs/NodeView"
  }
}
```

#### `node.list`

Every node this core knows about: the ones connected now, the ones that have gone quiet, and the ones the config expects that have never dialled in.

MCP tool `list_nodes` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "$ref": "#/$defs/NodeListing"
  }
}
```

#### `node.remove`

Forget a node. Its bridge is closed, every token minted for a plugin on it is revoked, and its certificate stops working. Sources placed on it go to the slate until they are moved or the node enrols again.

```json
{
  "params": {
    "$ref": "#/$defs/NodeName"
  },
  "result": {
    "type": "object"
  }
}
```

#### `output.add`

Send the programme to another destination. The encoder is shared, so adding one costs nothing on air.

MCP tool `add_output` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/AddOutputRequest"
  },
  "result": {
    "$ref": "#/$defs/OutputStatus"
  }
}
```

#### `output.get`

One destination.

```json
{
  "params": {
    "$ref": "#/$defs/IdRequest"
  },
  "result": {
    "$ref": "#/$defs/OutputStatus"
  }
}
```

#### `output.list`

Every destination, with its state, reconnect count and how much is buffered.

MCP tool `list_outputs` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "items": {
      "$ref": "#/$defs/OutputStatus"
    },
    "type": "array"
  }
}
```

#### `output.reconnect`

Drop and re-establish one destination's connection now, without waiting for its reconnect policy.

MCP tool `reconnect_output` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/IdRequest"
  },
  "result": {
    "$ref": "#/$defs/OutputStatus"
  }
}
```

#### `output.remove`

Stop sending to a destination and forget it. Other outputs are unaffected.

MCP tool `remove_output` in the `search` profile: readOnlyHint false, destructiveHint true, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/IdRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `output.set`

Change a destination in place: a new address with a new stream key, a new reconnect policy, a deeper outage buffer. The address is write only, so a client that only wants the buffer never has to hold the key.

MCP tool `set_output` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/SetOutputRequest"
  },
  "result": {
    "$ref": "#/$defs/OutputStatus"
  }
}
```

#### `output.start`

Send to a stopped destination again, with the address and key it kept.

MCP tool `start_output` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/IdRequest"
  },
  "result": {
    "$ref": "#/$defs/OutputStatus"
  }
}
```

#### `output.stop`

Stop sending the programme to one destination and keep it, address, key and all, for output.start. Viewers on that platform see the stream end.

MCP tool `stop_output` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/IdRequest"
  },
  "result": {
    "$ref": "#/$defs/OutputStatus"
  }
}
```

#### `path.create`

Make one new folder inside a folder path.list shows, and list it. A folder that is already there is listed rather than refused.

```json
{
  "params": {
    "$ref": "#/$defs/PathCreateRequest"
  },
  "result": {
    "$ref": "#/$defs/PathListing"
  }
}
```

#### `path.list`

The folders in one folder on the mixer, on any drive, and whether each is writable, for a folder picker. The roots offer home, the mixer's own folders and each drive or mounted volume. Files and hidden folders are never shown.

```json
{
  "params": {
    "$ref": "#/$defs/PathListRequest"
  },
  "result": {
    "$ref": "#/$defs/PathListing"
  }
}
```

#### `pipeline.clock`

The clock every pipeline is running against, and how far each one has got.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "type": "object"
  }
}
```

#### `pipeline.dot`

One pipeline as a graphviz graph: every element, every pad and the caps negotiated between them.

```json
{
  "params": {
    "$ref": "#/$defs/PipelineRequest"
  },
  "result": {
    "$ref": "#/$defs/PipelineDot"
  }
}
```

#### `pipeline.latency`

How much delay one pipeline is carrying, and which stage put it there.

MCP tool `pipeline_latency` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/PipelineRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `pipeline.list`

Every pipeline running right now, by the name the other pipeline methods accept.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "type": "object"
  }
}
```

#### `pipeline.queues`

Every queue in one pipeline with how full it is, fullest first. A queue that stays full is where the trouble is.

```json
{
  "params": {
    "$ref": "#/$defs/PipelineRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `plugin.add`

Install a plugin, while live, from any source form: a GitHub release (owner/repo), a git URL, cargo:, npm:, pypi:, a local directory, or a bare name looked up in the marketplaces this mixer knows. The signature and the api level are checked before anything is copied.

```json
{
  "params": {
    "$ref": "#/$defs/AddPluginRequest"
  },
  "result": {
    "$ref": "#/$defs/PluginRecord"
  }
}
```

#### `plugin.describe`

One plugin in full: its manifest, the settings schema of every provide, and the description from each SKILL.md.

MCP tool `describe_plugin` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/PluginName"
  },
  "result": {
    "$ref": "#/$defs/PluginDescription"
  }
}
```

#### `plugin.disable`

Turn a plugin off without uninstalling it. It registers nothing and runs no process until it is enabled again.

```json
{
  "params": {
    "$ref": "#/$defs/PluginName"
  },
  "result": {
    "$ref": "#/$defs/PluginRecord"
  }
}
```

#### `plugin.enable`

Turn a plugin back on. It registers what it declares and its instances start.

```json
{
  "params": {
    "$ref": "#/$defs/PluginName"
  },
  "result": {
    "$ref": "#/$defs/PluginRecord"
  }
}
```

#### `plugin.gallery`

Every plugin the marketplaces list, once each, with its pictures, stars, downloads and tier, whether it is installed here, and whether it runs on this machine. Install one by passing its `install` to plugin.add. The community index is read by default; a copy younger than ten minutes is used as it is, and the last copy is used when the network is not there.

```json
{
  "params": {
    "$ref": "#/$defs/GalleryRequest"
  },
  "result": {
    "$ref": "#/$defs/Gallery"
  }
}
```

#### `plugin.list`

Every plugin installed, with what it provides and what each running instance is costing in cpu, memory, latency, dropped buffers and restarts.

MCP tool `list_plugins` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "$ref": "#/$defs/PluginListing"
  }
}
```

#### `plugin.reload`

Read a plugin's directory again and swap its running instances one at a time, with the freeze frame covering each.

```json
{
  "params": {
    "$ref": "#/$defs/PluginName"
  },
  "result": {
    "$ref": "#/$defs/PluginRecord"
  }
}
```

#### `plugin.remove`

Uninstall a plugin and unwind everything it registered: its provides, its tools, its panels, its hooks and its discovery matchers.

```json
{
  "params": {
    "$ref": "#/$defs/PluginName"
  },
  "result": {
    "$ref": "#/$defs/PluginRemoved"
  }
}
```

#### `plugin.search`

Search every marketplace this mixer knows for a plugin, by name, description or kind. Answers what `gmx plugin add <name>` would install.

MCP tool `search_plugins` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/SearchRequest"
  },
  "result": {
    "$ref": "#/$defs/SearchResults"
  }
}
```

#### `plugin.settings.get`

A plugin's settings as they stand, with its schema beside them.

```json
{
  "params": {
    "$ref": "#/$defs/PluginName"
  },
  "result": {
    "$ref": "#/$defs/PluginSettings"
  }
}
```

#### `plugin.settings.set`

Change a plugin's settings. A plugin that cannot take a change while running says so rather than being restarted behind your back.

```json
{
  "params": {
    "$ref": "#/$defs/SetSettingsRequest"
  },
  "result": {
    "$ref": "#/$defs/PluginSettings"
  }
}
```

#### `plugin.stats`

Per instance cpu, memory, media latency, dropped buffers and restarts, refreshed once a second.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "$ref": "#/$defs/StatsListing"
  }
}
```

#### `plugin.update`

Fetch a newer build of a plugin, install it beside the one that is running, and prove it starts. A build that does not answer `initialize` within ten seconds is rolled back and the plugin that was working stays working.

```json
{
  "params": {
    "$ref": "#/$defs/UpdatePluginRequest"
  },
  "result": {
    "$ref": "#/$defs/PluginUpdated"
  }
}
```

#### `presence.list`

Every client connected to /rpc: its client id, token, label, device, the scene it says it is editing and when it connected. `you` marks the caller.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "$ref": "#/$defs/PresenceList"
  }
}
```

#### `presence.set`

Tell everybody else which scene this connection is editing, or none, and optionally a name for the device. Changes nothing on air.

```json
{
  "params": {
    "$ref": "#/$defs/PresenceSetRequest"
  },
  "result": {
    "$ref": "#/$defs/PresenceList"
  }
}
```

#### `preset.apply`

Put a preset on this core: its config, its scenes, its layout, its theme and its gallery mode. Pass dry_run to get the plan and write nothing.

MCP tool `apply_preset` in the `search` profile: readOnlyHint false, destructiveHint true, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/ApplyRequest"
  },
  "result": {
    "$ref": "#/$defs/ApplyResult"
  }
}
```

#### `preset.list`

Every preset this core can apply: the six built in, plus anything installed beside the binary or under ~/.godwinmix/presets.

MCP tool `list_presets` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "type": "object"
  }
}
```

#### `preset.save`

Turn this core's working setup into a preset directory somebody else can apply. Stream keys and the control token are replaced with placeholders.

```json
{
  "params": {
    "$ref": "#/$defs/SaveRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `preview.close`

Give up a raw frame socket. The socket goes when the last holder closes it.

```json
{
  "params": {
    "$ref": "#/$defs/PreviewOpenRequest"
  },
  "result": {
    "$ref": "#/$defs/PreviewClosed"
  }
}
```

#### `preview.open`

Open a raw frame socket on this machine for a source or the programme, and answer with its path. No encode anywhere: a client on the same host reads the frames the mixer already has. Close it with preview.close.

```json
{
  "params": {
    "$ref": "#/$defs/PreviewOpenRequest"
  },
  "result": {
    "$ref": "#/$defs/PreviewSocket"
  }
}
```

#### `program.get`

What is on air, the programme running time, and what revert would go back to.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "$ref": "#/$defs/ProgramState"
  }
}
```

#### `program.golive`

One call to put a web page on air: add the page, add the destination, and take the page as soon as it renders.

MCP tool `go_live` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/GoLiveRequest"
  },
  "result": {
    "$ref": "#/$defs/GoLiveResult"
  }
}
```

#### `program.history`

The last hundred takes, newest first, with the token that asked for each.

MCP tool `program_history` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/HistoryRequest"
  },
  "result": {
    "items": {
      "$ref": "#/$defs/TakeRecord"
    },
    "type": "array"
  }
}
```

#### `program.key.list`

The downstream keys on air, bottom first.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "$ref": "#/$defs/KeyListing"
  }
}
```

#### `program.key.set`

Put a scene on air as a downstream key, above whatever is taken, or take it off.

MCP tool `set_downstream_key` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/KeySetRequest"
  },
  "result": {
    "$ref": "#/$defs/KeyListing"
  }
}
```

#### `program.revert`

Take back to the shot before this one.

MCP tool `revert` in the `standard` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "$ref": "#/$defs/ProgramState"
  }
}
```

#### `program.take`

Put a scene or a source on programme. The cut is instant and the outgoing stream is not disturbed.

MCP tool `take` in the `minimal` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/TakeRequest"
  },
  "result": {
    "$ref": "#/$defs/ProgramState"
  }
}
```

#### `program.thumbnail`

What is on air as a small JPEG in base64, {jpeg, width, height, at_ms}, or {pending: true} while the first picture is on its way. An ask keeps one picture a second coming for ten seconds; nothing runs between asks.

```json
{
  "params": {
    "$ref": "#/$defs/ThumbnailRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `program.transitions`

Every transition a take may name on this core, with the params each reads, and what an item's enter and exit may be.

MCP tool `list_transitions` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "$ref": "#/$defs/TransitionCatalogue"
  }
}
```

#### `project.export`

This mixer as one project file: settings, sources, outputs and renditions, channels, scenes, the page's layout, and its clips by name and size. Keys only with include_secrets.

MCP tool `export_project` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/ExportRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `project.import`

Open a project file: answers with what it would change (dry_run is true unless false is sent), then replaces this mixer's setup or merges beside it. Says which settings wait for a restart.

MCP tool `import_project` in the `search` profile: readOnlyHint false, destructiveHint true, idempotentHint false.

```json
{
  "params": {
    "$ref": "#/$defs/ImportRequest"
  },
  "result": {
    "$ref": "#/$defs/Report"
  }
}
```

#### `prompter.get`

The prompter now: the script on it, its rows and markers, the position at at_ms on the mixer's clock, the speed in rows a second, whether it plays, and the look.

MCP tool `prompter_state` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "$ref": "#/$defs/PrompterState"
  }
}
```

#### `prompter.load`

Put a script on the prompter, at the top and paused unless play is true.

MCP tool `load_prompter_script` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/LoadRequest"
  },
  "result": {
    "$ref": "#/$defs/PrompterState"
  }
}
```

#### `prompter.pause`

Stop the prompter where it is.

MCP tool `prompter_pause` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "$ref": "#/$defs/PrompterState"
  }
}
```

#### `prompter.play`

Start the prompter scrolling, at speed when given. From the end it starts again at the top.

MCP tool `prompter_play` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/PlayRequest"
  },
  "result": {
    "$ref": "#/$defs/PrompterState"
  }
}
```

#### `prompter.rows`

The script on the prompter broken into rows at line_chars, the unit every position is counted in. A screen asks again when updated_ms or line_chars changes.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "$ref": "#/$defs/RowsAnswer"
  }
}
```

#### `prompter.script.get`

One prompter script with its text.

```json
{
  "params": {
    "$ref": "#/$defs/ScriptIdRequest"
  },
  "result": {
    "$ref": "#/$defs/Script"
  }
}
```

#### `prompter.script.list`

Every prompter script kept on the station, with its title, size and markers, and which one is on the prompter. Without the text.

MCP tool `list_prompter_scripts` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "$ref": "#/$defs/ScriptList"
  }
}
```

#### `prompter.script.remove`

Forget a prompter script. When it is on the prompter the screens go empty.

```json
{
  "params": {
    "$ref": "#/$defs/ScriptIdRequest"
  },
  "result": {
    "$ref": "#/$defs/ScriptChanged"
  }
}
```

#### `prompter.script.save`

Make a prompter script or replace the one with the same id. A line starting with # is a marker; *word* is italic and **word** bold. Saving the script on the prompter changes every screen at once and keeps the place.

MCP tool `save_prompter_script` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/ScriptSaveRequest"
  },
  "result": {
    "$ref": "#/$defs/Script"
  }
}
```

#### `prompter.seek`

Move the prompter: to a row, to a fraction of the way through, to a marker by name or number, a number of markers on or back (step), or a number of rows (by).

MCP tool `prompter_seek` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint false.

```json
{
  "params": {
    "$ref": "#/$defs/SeekRequest"
  },
  "result": {
    "$ref": "#/$defs/PrompterState"
  }
}
```

#### `prompter.set`

Change how the text looks on every screen: line_chars (the text size, as characters a row), margin, mirror and the cue line. Only what is named changes.

```json
{
  "params": {
    "$ref": "#/$defs/LookRequest"
  },
  "result": {
    "$ref": "#/$defs/PrompterState"
  }
}
```

#### `prompter.speed`

Set the speed in rows a second (speed), or change it (by). Negative scrolls back. The screens carry on from where they are, so it can be sent as often as wanted.

MCP tool `prompter_speed` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint false.

```json
{
  "params": {
    "$ref": "#/$defs/SpeedRequest"
  },
  "result": {
    "$ref": "#/$defs/PrompterState"
  }
}
```

#### `rendition.plan`

What the planner built for every output that asked for a rendition: each node, what it serves, which encoder and why, and the totals.

MCP tool `plan_rendition` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/PlanRequest"
  },
  "result": {
    "$ref": "#/$defs/PlanView"
  }
}
```

#### `rendition.presets`

Every rendition preset, priced on this machine by the governor. One this machine cannot make says so, with why.

MCP tool `rendition_presets` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "$ref": "#/$defs/PresetsResult"
  }
}
```

#### `replay.event.delete`

Forget a replay event. The recording it pointed at is not touched.

```json
{
  "params": {
    "$ref": "#/$defs/EventIdRequest"
  },
  "result": {
    "$ref": "#/$defs/EventIdRequest"
  }
}
```

#### `replay.event.list`

Every replay event, oldest first.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "$ref": "#/$defs/EventList"
  }
}
```

#### `replay.event.rename`

Give a replay event a name.

```json
{
  "params": {
    "$ref": "#/$defs/EventRenameRequest"
  },
  "result": {
    "$ref": "#/$defs/ReplayEvent"
  }
}
```

#### `replay.get`

Whether replay is on, each angle's buffer depth and size, and every event.

MCP tool `get_replay` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "$ref": "#/$defs/ReplayStatus"
  }
}
```

#### `replay.mark`

Set an in point (now, or `seconds` ago) or an out point, or make an event of the last `seconds`.

MCP tool `mark_replay` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint false.

```json
{
  "params": {
    "$ref": "#/$defs/MarkRequest"
  },
  "result": {
    "$ref": "#/$defs/ReplayEvent"
  }
}
```

#### `replay.play`

Play an event, or the last seconds of an angle, on a replay source, added if it is not there.

MCP tool `play_replay` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/PlayRequest2"
  },
  "result": {
    "$ref": "#/$defs/PlayStatus"
  }
}
```

#### `replay.save`

Write an event, or the whole buffer of one angle, to an MP4 in the media folder, without encoding it again.

MCP tool `save_replay` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint false.

```json
{
  "params": {
    "$ref": "#/$defs/SaveRequest2"
  },
  "result": {
    "$ref": "#/$defs/SaveStatus"
  }
}
```

#### `replay.set`

Change a playing replay's angle or speed, from the frame it is on.

MCP tool `set_replay` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/ReplaySetRequest"
  },
  "result": {
    "$ref": "#/$defs/PlayStatus"
  }
}
```

#### `replay.start`

Record these angles, each the last `seconds`. Called again, it changes them in place.

MCP tool `start_replay` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/ReplayConfig"
  },
  "result": {
    "$ref": "#/$defs/ReplayStatus"
  }
}
```

#### `replay.stop`

Stop recording, free every buffer and forget every event.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "$ref": "#/$defs/ReplayStatus"
  }
}
```

#### `scene.add`

Make an empty scene, or one built from a set of sources.

```json
{
  "params": {
    "$ref": "#/$defs/AddSceneRequest"
  },
  "result": {
    "$ref": "#/$defs/SceneView"
  }
}
```

#### `scene.apply_graphic`

Fill a graphic that is on a scene, by field name, and optionally play it on or take it off. Answers with the records and, if asked, a still.

MCP tool `apply_graphic` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/ApplyGraphicRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `scene.apply_layout`

Apply a layout, making a scene or reshaping one that exists. Applying onto an existing scene keeps the item ids, so the change is a ramp and not a cut.

MCP tool `apply_layout` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/ApplyLayoutRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `scene.create_from`

A scene from a set of sources, laid out by the built in layout for that count (full, two-box, three-box, quad, then a grid) or by a named one. Pictures from the media library become sources, and a keyed layout such as virtual-set guesses its key colour from the camera.

MCP tool `create_scene_from` in the `standard` profile: readOnlyHint false, destructiveHint false, idempotentHint false.

```json
{
  "params": {
    "$ref": "#/$defs/CreateFromRequest"
  },
  "result": {
    "$ref": "#/$defs/CreateFromAnswer"
  }
}
```

#### `scene.duplicate`

A copy of a scene with new ids throughout, so editing the copy cannot touch the original.

```json
{
  "params": {
    "$ref": "#/$defs/DuplicateSceneRequest"
  },
  "result": {
    "$ref": "#/$defs/SceneView"
  }
}
```

#### `scene.edit.apply`

Write a draft back into the live document. Refused, with what changed and who changed it, when somebody changed the scene after the draft was taken; force: true applies it anyway.

```json
{
  "params": {
    "$ref": "#/$defs/ApplyDraftRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `scene.edit.begin`

Take a working copy of a scene. Editing is off air by default: the draft is written back on the next take of that scene, or when you apply it.

```json
{
  "params": {
    "$ref": "#/$defs/EditBeginRequest"
  },
  "result": {
    "$ref": "#/$defs/DraftRecord"
  }
}
```

#### `scene.edit.discard`

Throw a draft away. The live document is untouched.

```json
{
  "params": {
    "$ref": "#/$defs/DraftRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `scene.export`

The whole collection: as JSON, or as a zip bundle carrying its assets with a hash each, which is what you send somebody.

MCP tool `export_collection` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/ExportRequest2"
  },
  "result": {
    "type": "object"
  }
}
```

#### `scene.get`

One scene: its records and where every item actually lands on the canvas.

MCP tool `get_scene` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/SceneRequest"
  },
  "result": {
    "$ref": "#/$defs/SceneView"
  }
}
```

#### `scene.graphic.list`

Every graphic template this core can place, with what each one takes.

MCP tool `list_graphics` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "$ref": "#/$defs/GraphicListing"
  }
}
```

#### `scene.history.mark`

Group the changes that follow into one undo step, until the next mark. This is what makes a drag of forty moves one Ctrl+Z.

```json
{
  "params": {
    "$ref": "#/$defs/MarkRequest2"
  },
  "result": {
    "type": "object"
  }
}
```

#### `scene.import`

Read a collection bundle, a zip or the directory it unpacks to, and add its scenes to this one. Answers with a relink report for any asset that did not come across.

MCP tool `import_collection` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/ImportRequest2"
  },
  "result": {
    "$ref": "#/$defs/ImportedReport"
  }
}
```

#### `scene.import.obs`

Read an OBS Studio scene collection and add its scenes to this one. Send the file's text as `content` (what a page's file picker reads) or a `path` on the mixer's machine. With `add_sources: true` the sources the scenes draw are added through source.add, and the answer says which were added and why any were not.

```json
{
  "params": {
    "$ref": "#/$defs/ImportObsRequest"
  },
  "result": {
    "$ref": "#/$defs/ImportReport"
  }
}
```

#### `scene.item.add`

Put something on a scene's canvas. With no transform it lands in the next free cell, so a drop never needs a dialog.

MCP tool `add_scene_item` in the `standard` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/AddItemRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `scene.item.align`

Line items up on an edge: left, right, top, bottom, center-x or center-y.

```json
{
  "params": {
    "$ref": "#/$defs/ItemsRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `scene.item.arrange_grid`

Lay items out in a grid of `cols` columns.

```json
{
  "params": {
    "$ref": "#/$defs/ItemsRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `scene.item.bind`

Bind a geometry property to an expression over the collection's parameters, so changing a number moves everything that follows it.

```json
{
  "params": {
    "$ref": "#/$defs/BindRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `scene.item.copy`

Copy an item into another scene. The copy keeps the transform and the filters and gets a new id.

```json
{
  "params": {
    "$ref": "#/$defs/MoveItemRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `scene.item.cover_canvas`

Put items over the whole canvas, filling it and letting the overflow go.

```json
{
  "params": {
    "$ref": "#/$defs/ItemsRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `scene.item.distribute`

Space items evenly between the two on the ends, horizontally or vertically.

```json
{
  "params": {
    "$ref": "#/$defs/ItemsRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `scene.item.filter.add`

Hang a filter on one item, so a camera keyed in one scene is not keyed in all of them.

```json
{
  "params": {
    "$ref": "#/$defs/AddItemFilterRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `scene.item.filter.remove`

Take a filter off an item.

```json
{
  "params": {
    "$ref": "#/$defs/ItemFilterRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `scene.item.filter.set`

Change one of an item's filters, or turn it off without taking it out.

MCP tool `set_scene_item_filter` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/ItemFilterRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `scene.item.fit_to_canvas`

Put items over the whole canvas, keeping their aspect ratio inside it.

```json
{
  "params": {
    "$ref": "#/$defs/ItemsRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `scene.item.group`

Put items into a group. The picture does not change.

```json
{
  "params": {
    "$ref": "#/$defs/ItemsRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `scene.item.match_size`

Make items the same size as another one.

```json
{
  "params": {
    "$ref": "#/$defs/ItemsRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `scene.item.move`

Move an item to another scene, keeping its transform and filters.

```json
{
  "params": {
    "$ref": "#/$defs/MoveItemRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `scene.item.remove`

Take an item off a scene.

```json
{
  "params": {
    "$ref": "#/$defs/ItemRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `scene.item.reorder`

Move an item up or down the stack, between two named neighbours.

```json
{
  "params": {
    "$ref": "#/$defs/ReorderRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `scene.item.schema`

What one item type takes: a graphic's OGraf schema, or a source or filter plugin's settings schema. The same JSON Schema every client renders an inspector from.

MCP tool `scene_item_schema` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/ItemSchemaRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `scene.item.set`

Assign an item's properties. Only the keys named move; the rest are left alone, so calling it twice with the same body changes nothing the second time.

MCP tool `set_scene_item` in the `standard` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/SetItemRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `scene.item.ungroup`

Take a group apart, leaving every child exactly where it looked.

```json
{
  "params": {
    "$ref": "#/$defs/ItemRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `scene.layout.copy`

Read one scene's geometry, to paste onto another.

```json
{
  "params": {
    "$ref": "#/$defs/SceneRequest"
  },
  "result": {
    "$ref": "#/$defs/Layout"
  }
}
```

#### `scene.layout.list`

The layouts that ship with the core, with the parameters each one takes.

MCP tool `list_layouts` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "$ref": "#/$defs/LayoutListing"
  }
}
```

#### `scene.layout.paste`

Put one scene's geometry onto another's items, matched by name first and slot order second. Items that match nothing are left alone.

```json
{
  "params": {
    "$ref": "#/$defs/LayoutClipboardRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `scene.list`

Every scene in the collection, with how many items it has, the sources it draws and whether it is armed.

MCP tool `list_scenes` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "$ref": "#/$defs/SceneListing"
  }
}
```

#### `scene.params.get`

The collection's typed parameters, readable without their values, so a client discovers what is fillable before filling it.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "type": "object"
  }
}
```

#### `scene.params.set`

Set the collection's parameter values, declaring any that are new. A `{{name}}` in any string property of any item follows them, so one call changes every lower third that uses it.

MCP tool `set_scene_params` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/ParamsRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `scene.preview.frame`

A still of the armed scene as base64 JPEG, the floor every client has.

MCP tool `preview_frame` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/PreviewFrameRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `scene.preview.set`

Arm a scene. The armed scene is the preview, and program.take with no argument takes it. after_take sets what is armed after a take, for every client.

MCP tool `arm_preview` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/PreviewRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `scene.redo`

Put back what your undo took away.

```json
{
  "params": {
    "$ref": "#/$defs/HistoryRequest2"
  },
  "result": {
    "$ref": "#/$defs/HistoryStep"
  }
}
```

#### `scene.remove`

Delete a scene. What is on air is not touched.

```json
{
  "params": {
    "$ref": "#/$defs/SceneRequest"
  },
  "result": {
    "$ref": "#/$defs/SceneRemoved"
  }
}
```

#### `scene.rename`

Change a scene's name, its colour, or both. Names and colours live on the document, so every client, the tally and an agent see the same ones.

```json
{
  "params": {
    "$ref": "#/$defs/RenameSceneRequest"
  },
  "result": {
    "$ref": "#/$defs/SceneView"
  }
}
```

#### `scene.transaction.abort`

Throw your batch away. What you changed in it goes back to where it was, except where somebody else has changed it since.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "type": "object"
  }
}
```

#### `scene.transaction.begin`

Start a batch. Everything you do until the commit applies on one frame or not at all, and undoes in one step. Other clients' edits go on meanwhile.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "type": "object"
  }
}
```

#### `scene.transaction.commit`

Apply the batch.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "type": "object"
  }
}
```

#### `scene.undo`

Undo your last change. Each client has its own stack, so this never takes back somebody else's. A drag marked with scene.history.mark undoes as one step.

MCP tool `undo_scene_edit` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/HistoryRequest2"
  },
  "result": {
    "$ref": "#/$defs/HistoryStep"
  }
}
```

#### `scene.validate`

Overlaps, items off the canvas, safe area breaches and missing sources: what to fix before saying a scene is done.

MCP tool `validate_scene` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/ValidateRequest"
  },
  "result": {
    "$ref": "#/$defs/Validation"
  }
}
```

#### `setup.get`

Where one piece stands, without starting anything.

```json
{
  "params": {
    "$ref": "#/$defs/SetupRequest2"
  },
  "result": {
    "$ref": "#/$defs/SetupStatus"
  }
}
```

#### `setup.list`

Where each piece the mixer sets up on first use stands: the browser renderer (`web`) and every first party plugin this copy carries.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "items": {
      "$ref": "#/$defs/SetupStatus"
    },
    "type": "array"
  }
}
```

#### `setup.start`

Set a piece up now, or join the set up already running, and answer at once with where it stands. Progress follows as `event/setup.changed`. Sources waiting on the piece start by themselves when it is ready.

```json
{
  "params": {
    "$ref": "#/$defs/SetupRequest2"
  },
  "result": {
    "$ref": "#/$defs/SetupStatus"
  }
}
```

#### `sfx.import`

Import a wav, mp3, ogg, flac or m4a file into a pad. A pad of that name gets the new file.

MCP tool `import_sound_pad` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint false.

```json
{
  "params": {
    "$ref": "#/$defs/SfxImportRequest"
  },
  "result": {
    "$ref": "#/$defs/SfxPadReply"
  }
}
```

#### `sfx.list`

Every sound pad, with its label, gain, bus and key, and the plays sounding now.

MCP tool `list_sound_pads` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "$ref": "#/$defs/SfxList"
  }
}
```

#### `sfx.play`

Fire a pad once into the programme mix, or its bus. Several can sound at once.

MCP tool `play_sound_pad` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint false.

```json
{
  "params": {
    "$ref": "#/$defs/SfxPlayRequest"
  },
  "result": {
    "$ref": "#/$defs/SfxPlaying"
  }
}
```

#### `sfx.remove`

Delete a pad and its file, stopping any play of it first.

MCP tool `remove_sound_pad` in the `search` profile: readOnlyHint false, destructiveHint true, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/SfxNameRequest"
  },
  "result": {
    "$ref": "#/$defs/SfxPadReply"
  }
}
```

#### `sfx.set`

Change a pad's label, gain, bus or hotkey. Only what is named moves; an empty bus or hotkey clears it.

MCP tool `set_sound_pad` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/SfxSetRequest"
  },
  "result": {
    "$ref": "#/$defs/SfxPadReply"
  }
}
```

#### `sfx.stop`

Stop one play by id, every play of a pad by name, or with neither every pad sounding.

MCP tool `stop_sound_pad` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/SfxStopRequest"
  },
  "result": {
    "$ref": "#/$defs/SfxStopped"
  }
}
```

#### `show.add`

Make another show and start it: empty, a copy of a show (without its outputs, so nothing goes out twice), or from a project file.

MCP tool `add_show` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint false.

```json
{
  "params": {
    "$ref": "#/$defs/ShowAddRequest"
  },
  "result": {
    "$ref": "#/$defs/Show"
  }
}
```

#### `show.add_many`

Make many shows in one call, such as every channel of a headend. The whole batch is checked first. With dry_run (the default) nothing is made: the answer says what would be, what its renditions would cost and whether the governor would admit them. Without it, every show that fits is made and the rest are refused with why; a show is made whole or not at all.

MCP tool `add_shows` in the `headend` profile: readOnlyHint false, destructiveHint false, idempotentHint false.

```json
{
  "params": {
    "$ref": "#/$defs/ShowAddManyRequest"
  },
  "result": {
    "$ref": "#/$defs/ShowAddManyResult"
  }
}
```

#### `show.close`

Close a show from the page's tab row, as quitting closes the app: nothing of it is deleted. It stops, and stays stopped across a restart of the station, unless keep_running, when it carries on in the background. Refused for the last open show. show.open brings it back.

```json
{
  "params": {
    "$ref": "#/$defs/ShowCloseRequest"
  },
  "result": {
    "$ref": "#/$defs/Show"
  }
}
```

#### `show.list`

Every show on this machine: its name, whether it is running, what is on air, what its outputs send and what its process costs. `current` is the show a client reaches when it names none.

MCP tool `list_shows` in the `headend` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "$ref": "#/$defs/ShowList"
  }
}
```

#### `show.open`

Put a closed show back in the tab row. One that closing stopped starts again.

```json
{
  "params": {
    "$ref": "#/$defs/IdRequest"
  },
  "result": {
    "$ref": "#/$defs/Show"
  }
}
```

#### `show.output.add`

Send a show without compositing to another place: an address (SRT, RTMP, UDP, RTP or RIST), a platform and its key, or hls://<name> to serve it as HLS from this port. Left without a rendition it copies the input's bytes; with one it is planned and admitted by the governor. The key is write only.

MCP tool `add_show_output` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint false.

```json
{
  "params": {
    "$ref": "#/$defs/ShowOutputAddRequest"
  },
  "result": {
    "$ref": "#/$defs/Show"
  }
}
```

#### `show.output.remove`

Stop one output of a show without compositing and forget it, key and all.

MCP tool `remove_show_output` in the `search` profile: readOnlyHint false, destructiveHint true, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/ShowOutputRemoveRequest"
  },
  "result": {
    "$ref": "#/$defs/Show"
  }
}
```

#### `show.output.set`

Change one output of a show without compositing, naming only what moves: another address, a new key, on or off, copy or a rendition.

MCP tool `set_show_output` in the `headend` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/ShowOutputSetRequest"
  },
  "result": {
    "$ref": "#/$defs/Show"
  }
}
```

#### `show.remove`

Stop a show and remove it with its folder. Refused for the last show and for main, the show the station was started with.

MCP tool `remove_show` in the `search` profile: readOnlyHint false, destructiveHint true, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/IdRequest"
  },
  "result": {
    "$ref": "#/$defs/ShowRemoved"
  }
}
```

#### `show.remove_many`

Stop and remove many shows. Each id that cannot go (main, or one not there) is refused with why, and the rest go.

MCP tool `remove_shows` in the `search` profile: readOnlyHint false, destructiveHint true, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/ShowRemoveManyRequest"
  },
  "result": {
    "$ref": "#/$defs/ShowRemoveManyResult"
  }
}
```

#### `show.rename`

Give a show another name. Its id stays.

MCP tool `rename_show` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/ShowRenameRequest"
  },
  "result": {
    "$ref": "#/$defs/Show"
  }
}
```

#### `show.set`

Change a show's name, its input, or whether it composites. Turning compositing on starts a show process whose one source is the input and moves the outputs to it; turning it off hands them back to the direct host, when the show has one source and no scenes in use. A switch can take half a minute, so it answers at once with a task_id and the show as it is; task.get with that id carries this answer, with how long the outputs were off, once it is done.

MCP tool `set_show` in the `headend` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/ShowSetRequest"
  },
  "result": {
    "$ref": "#/$defs/ShowSetResult"
  }
}
```

#### `show.start`

Start a stopped or failed show.

MCP tool `start_show` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/IdRequest"
  },
  "result": {
    "$ref": "#/$defs/Show"
  }
}
```

#### `show.stats`

Health, input numbers and each output's numbers for many shows in one read, from what the station already holds, so it is cheap to call every second for two hundred shows. `fields` narrows it to health, input or outputs.

MCP tool `show_stats` in the `headend` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/ShowStatsRequest"
  },
  "result": {
    "$ref": "#/$defs/ShowStatsList"
  }
}
```

#### `show.stop`

Stop a show. It keeps its config, and stays stopped when the station starts again, until show.start.

MCP tool `stop_show` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/IdRequest"
  },
  "result": {
    "$ref": "#/$defs/Show"
  }
}
```

#### `snapshot.get`

One JPEG: the whole contact sheet, the programme, or one source cut out of the mosaic.

MCP tool `snapshot` in the `standard` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/SnapshotRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `source.add`

Add a source while the mixer runs. Answers with the id it got and the whole source record.

MCP tool `add_source` in the `minimal` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/AddSourceRequest"
  },
  "result": {
    "$ref": "#/$defs/SourceStatus"
  }
}
```

#### `source.audio.set`

Move a source's audio: the fader, the mute, and for a superimposed page the balance between its own sound and the videos under it.

MCP tool `set_source_audio` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/AudioSetParams"
  },
  "result": {
    "$ref": "#/$defs/SourceAudioState"
  }
}
```

#### `source.backup.return`

Go back from the backup to the source now, over the rule's transition. Refused while the source has no picture.

MCP tool `return_from_backup` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/BackupRequest"
  },
  "result": {
    "$ref": "#/$defs/SourceStatus"
  }
}
```

#### `source.backup.stay`

Keep the backup on even once the source is back, until source.backup.return.

```json
{
  "params": {
    "$ref": "#/$defs/BackupRequest"
  },
  "result": {
    "$ref": "#/$defs/SourceStatus"
  }
}
```

#### `source.duplicate`

Add another source like one the mixer has: the same address and settings under a new id. A client cannot do this with source.add, because the address it is shown has everything after the host cut off.

```json
{
  "params": {
    "$ref": "#/$defs/DuplicateSourceRequest"
  },
  "result": {
    "$ref": "#/$defs/SourceStatus"
  }
}
```

#### `source.get`

One source. Refused with the ids that exist when there is no such source.

```json
{
  "params": {
    "$ref": "#/$defs/IdRequest"
  },
  "result": {
    "$ref": "#/$defs/SourceStatus"
  }
}
```

#### `source.group`

Put sources in a tray folder. A tag for finding things, not a group on the canvas.

```json
{
  "params": {
    "$ref": "#/$defs/GroupSourcesRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `source.key_color`

The colour to key a source on: the colour at a point of its picture, or with no point the green or blue screen it stands in front of.

MCP tool `key_color` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/KeyColorRequest"
  },
  "result": {
    "$ref": "#/$defs/KeyColor"
  }
}
```

#### `source.list`

Every source, with its state, whether it has video and audio, and its fader.

MCP tool `list_sources` in the `minimal` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "items": {
      "$ref": "#/$defs/SourceStatus"
    },
    "type": "array"
  }
}
```

#### `source.missing`

Sources that are not running, and why: failed, could not be started (with the error and the action that fixes it), removed, or unknown. Pass the ids a scene draws, or none for every one the mixer knows about.

```json
{
  "params": {
    "$ref": "#/$defs/MissingRequest"
  },
  "result": {
    "items": {
      "$ref": "#/$defs/MissingSource"
    },
    "type": "array"
  }
}
```

#### `source.on_loss.clear`

Take a source's backup away. If the backup is on now, the source is drawn as itself again at once.

```json
{
  "params": {
    "$ref": "#/$defs/IdRequest"
  },
  "result": {
    "$ref": "#/$defs/SourceStatus"
  }
}
```

#### `source.on_loss.set`

Give a source a backup: another source drawn in its place, wherever it appears, once it has had no picture for after_secs, and taken off again when it is back. Only the fields named change; a source with no backup yet needs `backup`.

MCP tool `set_source_backup` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/SetOnLossRequest"
  },
  "result": {
    "$ref": "#/$defs/SourceStatus"
  }
}
```

#### `source.page.input`

Click, scroll and type into a web page source, as a person would in a browser. Points are shares of the page from 0.0 to 1.0. Nothing waits on the page: events the renderer cannot keep up with are dropped and counted.

MCP tool `use_web_page` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint false.

```json
{
  "params": {
    "$ref": "#/$defs/PageInputRequest"
  },
  "result": {
    "$ref": "#/$defs/PageInputResult"
  }
}
```

#### `source.page.navigate`

Take a web page source to another address, or back, forward or reload. A new address is kept as the source's own, so a saved project opens it there.

MCP tool `navigate_web_page` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint false.

```json
{
  "params": {
    "$ref": "#/$defs/PageNavigateRequest"
  },
  "result": {
    "$ref": "#/$defs/PageNavigateResult"
  }
}
```

#### `source.remove`

Remove a source. If it is on programme the mixer cuts to the slate first.

MCP tool `remove_source` in the `search` profile: readOnlyHint false, destructiveHint true, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/IdRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `source.restart`

Build a source's pipeline again now, rather than waiting for its next retry. For a source that could not be started or was removed, use source.restore.

```json
{
  "params": {
    "$ref": "#/$defs/IdRequest"
  },
  "result": {
    "$ref": "#/$defs/SourceStatus"
  }
}
```

#### `source.restore`

Put back a source that source.remove took away, as it was: same id, address, settings, fader and mute. The mixer remembers the last sixteen it removed, until it restarts.

```json
{
  "params": {
    "$ref": "#/$defs/IdRequest"
  },
  "result": {
    "$ref": "#/$defs/SourceStatus"
  }
}
```

#### `source.seek`

Move a seekable source to a position. Answers with where it actually landed.

MCP tool `seek_source` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/SeekParams"
  },
  "result": {
    "$ref": "#/$defs/SourcePositionState"
  }
}
```

#### `source.set`

Change a running source: its name and colour, its params, or where it runs. The name and colour live on the scene document. Moving a source between the core, a sidecar and a node is `place`; the programme keeps its frame rate across the move and the compositor covers the swap.

MCP tool `set_source` in the `standard` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/SetSourceRequest"
  },
  "result": {
    "$ref": "#/$defs/SourceStatus"
  }
}
```

#### `task.cancel`

Ask a piece of long running work to stop. Cooperative: the answer says the request landed, not that the work has stopped yet.

MCP tool `task_cancel` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/TaskRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `task.get`

How a piece of long running work is getting on, and its answer once it has one.

MCP tool `task_get` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/TaskRequest"
  },
  "result": {
    "$ref": "#/$defs/TaskView"
  }
}
```

#### `task.list`

Every background job this core knows about, newest first.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "items": {
      "$ref": "#/$defs/TaskView"
    },
    "type": "array"
  }
}
```

#### `template.check`

Read an SVG or HTML template the way saving or drawing it would, and say what to fix. Writes nothing.

MCP tool `check_template` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/TemplateCheckRequest"
  },
  "result": {
    "$ref": "#/$defs/TemplateChecked"
  }
}
```

#### `template.fields`

A running graphic's fields: each one's label, type, default and what it shows now.

MCP tool `template_fields` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/TemplateFieldsRequest"
  },
  "result": {
    "$ref": "#/$defs/TemplateFields"
  }
}
```

#### `template.get`

One template, with its SVG or HTML as written.

MCP tool `get_template` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/TemplateGetRequest"
  },
  "result": {
    "$ref": "#/$defs/TemplateDoc"
  }
}
```

#### `template.list`

The graphic templates: the built in packs and the SVG and HTML templates in the media library, each with its fields.

MCP tool `list_templates` in the `standard` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "$ref": "#/$defs/TemplateList"
  }
}
```

#### `template.save`

Check an SVG or HTML template and write it into the media library.

MCP tool `save_template` in the `standard` profile: readOnlyHint false, destructiveHint false, idempotentHint false.

```json
{
  "params": {
    "$ref": "#/$defs/TemplateSaveRequest"
  },
  "result": {
    "$ref": "#/$defs/TemplateSaved"
  }
}
```

#### `token.create`

Make a token for one phone or tablet, with the read, operate (the default) or admin scope. The secret is in this answer and nowhere else: the mixer keeps only a digest of it. Open the page at https://<host>:<port>/#token=<token> to sign the device in.

```json
{
  "params": {
    "$ref": "#/$defs/TokenCreateRequest"
  },
  "result": {
    "$ref": "#/$defs/TokenCreated"
  }
}
```

#### `token.list`

Every device token: its id, label, scope and when it was made. Never a secret.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "$ref": "#/$defs/TokenList"
  }
}
```

#### `token.revoke`

Take a device token back. The device's next call is refused, including on a connection it already has open.

```json
{
  "params": {
    "$ref": "#/$defs/TokenRevokeRequest"
  },
  "result": {
    "$ref": "#/$defs/TokenRevoked"
  }
}
```

#### `tool.call`

Call one of a plugin's tools, in MCP's shape. The name is `<plugin>/<tool>`, or the bare tool name when only one plugin has it.

```json
{
  "params": {
    "$ref": "#/$defs/ToolCallRequest"
  },
  "result": {
    "type": "object"
  }
}
```

#### `ui.style.get`

The operator's own stylesheet for the web UI, applied after the theme on every page of this install. Empty when there is none.

MCP tool `get_ui_style` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "$ref": "#/$defs/UiStyle"
  }
}
```

#### `ui.style.set`

Keep a stylesheet for the web UI, applied after the chosen theme on every page of this install: override the theme's custom properties (--accent, --bg and the rest) or add rules. 64 KiB at most. An empty `css` removes it and the theme is as it was.

MCP tool `set_ui_style` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/UiStyleSetRequest"
  },
  "result": {
    "$ref": "#/$defs/UiStyle"
  }
}
```

#### `user.add`

Make an account with a username, a role (view, operate or admin) and a password of at least 8 characters. The first account must be an admin, and once one exists the page asks everybody for a username and password instead of a token.

MCP tool `user_add` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint false.

```json
{
  "params": {
    "$ref": "#/$defs/UserAddRequest"
  },
  "result": {
    "$ref": "#/$defs/UserChanged"
  }
}
```

#### `user.list`

Every account: its name, role, whether it is disabled, and how many sessions it has signed in. Never a password.

MCP tool `user_list` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "$ref": "#/$defs/UserList"
  }
}
```

#### `user.remove`

Remove an account and end every session it has at once. The last admin cannot be removed while other accounts remain.

MCP tool `user_remove` in the `search` profile: readOnlyHint false, destructiveHint true, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/UserNameRequest"
  },
  "result": {
    "$ref": "#/$defs/UserChanged"
  }
}
```

#### `user.reset_password`

Give an account a new password, for somebody who forgot theirs. Every session it has ends, so whoever knew the old password is signed out.

MCP tool `user_reset_password` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/UserPasswordRequest"
  },
  "result": {
    "$ref": "#/$defs/UserChanged"
  }
}
```

#### `user.sessions`

The signed in browsers, everybody's or one account's: when each signed in, from which address and browser, when it expires and when it was last seen.

MCP tool `user_sessions` in the `search` profile: readOnlyHint true, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/UserSessionsRequest"
  },
  "result": {
    "$ref": "#/$defs/SessionList"
  }
}
```

#### `user.sign_out`

End sessions: one by its id, every session of one account by its name, or with neither every session of everybody. Each browser it ends is asked to sign in again on its next call.

MCP tool `user_sign_out` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/UserSignOutRequest"
  },
  "result": {
    "$ref": "#/$defs/SignedOut"
  }
}
```

#### `user.update`

Change an account's role, confirm policy, or whether it is disabled. Disabling ends every session it has at once. The last admin cannot be disabled or given a lower role.

MCP tool `user_update` in the `search` profile: readOnlyHint false, destructiveHint false, idempotentHint true.

```json
{
  "params": {
    "$ref": "#/$defs/UserUpdateRequest"
  },
  "result": {
    "$ref": "#/$defs/UserChanged"
  }
}
```

#### `vitals.get`

This show's health (its state and alarms, null in the first second) and the thresholds they are judged by.

```json
{
  "params": {
    "additionalProperties": false,
    "properties": {},
    "type": "object"
  },
  "result": {
    "type": "object"
  }
}
```

#### `vitals.set`

Change the alarm thresholds, or whether a mosaic is kept up for the black and freeze checks while nobody is looking. Fields left out keep their defaults; a duration of 0 switches that check off. Applies within a second.

```json
{
  "params": {
    "$ref": "#/$defs/VitalsConfig"
  },
  "result": {
    "type": "object"
  }
}
```

## Events

Subscribe with `core.subscribe`. Patterns match the part after `event/`, so `program.*` matches `event/program.took`. Every event carries `seq`; every batch ends with `event/flush`; a client that falls behind gets `event/resync`.

| Event | ext | Replaces on /ws | What it carries |
|---|---|---|---|
| `event/snapshot` |  | `status` | The full state, and the sequence number it is current as of. Sent on subscribe and after any change the deltas cannot describe. |
| `event/program.took` |  | `took` | The programme changed. Carries the running time the cut landed on, so a client can see how close a scheduled take was to its mark. |
| `event/scene.patch` |  |  | One change to the scene document, as records rather than a snapshot: what was added, what changed with its before and after, and what was removed. One per transaction, batched and ended by event/flush. |
| `event/preview.changed` |  |  | A scene was armed, or the arming was cleared. The armed scene is the preview, and program.take with no argument takes it. |
| `event/source.state` |  | `source_state_changed` | A source moved between connecting, live, stalled and failed. |
| `event/source.ended` |  | `source_ended` | A clip's last frame has gone out to the programme. at_end says what it does now: repeat plays it again from the start, hold keeps the last frame up, and leave holds it while the programme moves to the armed scene or the one on air before the clip. |
| `event/source.backup.on` |  | `source_backup_on` | A source with on_loss went down for its after_secs and its backup is now                       drawn in its place, everywhere it appears. Sent again with the next                       backup when the first is down too and the chain moves on. |
| `event/source.backup.off` |  | `source_backup_off` | The backup is no longer drawn in the source's place. reason is returned                       (the source came back and stayed steady), operator (source.backup.return),                       cleared (the rule was taken off) or backup_down (the backup went down too                       and nothing else could stand in). |
| `event/source.position` | `positions` | `source_position` | How far through a seekable source has got, a few times a second. Never sent for a camera, which has no position to report. |
| `event/output.state` |  | `output_state_changed` | A destination connected, dropped or is retrying. |
| `event/adbreak.changed` |  | `ad_break_changed` | An ad break was armed, went on air, or ended. |
| `event/ui.changed` |  |  | The surface defaults changed: a preset was applied, or an operator set the layout, theme or gallery mode by hand. Nothing on air moves. |
| `event/hook.blocked` |  |  | A hook did not get its say: it did not answer inside its timeout, or the thing behind it could not be reached. Whatever the hook was attached to went ahead anyway, which is the rule that keeps a slow hook off the frame path. See 03 section 8. |
| `event/media.changed` |  | `media_changed` | A file in the library was uploaded, deleted, moved, renamed or tagged, or its conversion moved on. `name` is its path in the library, and empty when a folder was made, moved or removed. |
| `event/channel.changed` |  |  | A channel changed: made, renamed, switched on or off, a key made or taken back, a stream went live, learned its codecs or left. Carries the whole channel, keys as hints only. |
| `event/channel.removed` |  |  | A channel was removed. Its publishers were turned away and its keys forgotten. |
| `event/channel.refused` |  |  | A publisher was turned away: no key, a wrong key, a channel switched off, or a name somebody else is already publishing. why is the sentence the encoder was sent. A key is never in it. |
| `event/meters` | `meters` | `audio_level, source_audio_level, bus_audio_level` | Peak dBFS for the programme bus, every source and every audio bus, in one message at 10 per second. Replaces the separate meter events on /ws. |
| `event/tally` | `tally` |  | Which sources are on programme, on preview, or off. Derived by the core so a Stream Deck does not have to. |
| `event/alert` |  | `alert` | Something an operator should see. Also written to the log and to the alert webhook. |
| `event/telemetry` | `telemetry` |  | Numbers instead of a picture, up to ten times a second and under 200 bytes: the shot change score, the black ratio, a freeze flag, short term and integrated loudness, a silence flag and which sources are live. From cheap probes on the raw programme frames, which run only while a client is subscribed. |
| `event/agent.state` | `agent` |  | The agent.state document, pushed when a telemetry threshold crosses or a take lands, with `why` naming which and a snapshot URL beside it. Edge triggered and at most one a second, so a picture that stays black is one message rather than one a tick. |
| `event/multiview.layout` | `multiview` |  | How to read the binary frames that follow: the cells, and the layout id carried in every frame header. |
| `event/multiview.frame` | `multiview` | `raw JPEG binary frame` | A mosaic frame, as a binary WebSocket frame rather than JSON: a 16 byte little endian header (seq u32, layout id u32, programme running time in milliseconds u64) then the JPEG. The top bit of seq is the stream and is clear on a mosaic frame; the other 31 bits count. |
| `event/preview.frame` | `preview` |  | The armed scene as a picture, on the same socket and in the same 16 byte header as a mosaic frame, with the top bit of seq set to say so and the layout id zero because there is no grid to cut up. One picture per frame: draw it whole. |
| `event/programme.frame` | `programme` |  | The programme itself at full quality, for a full screen output on a                       projector or a second monitor: one JPEG per programme frame, at the                       canvas's size or the width asked for if smaller, in the same 16 byte                       header as a mosaic frame with the top bit of seq set and the layout                       id 1. One picture per frame: draw it whole. |
| `event/setup.changed` |  |  | A piece the mixer sets up on first use moved on: the browser renderer or a first party plugin started setting up, got further through its download, became ready or stopped. `message` is for a person; `detail` names paths and commands for a developer. |
| `event/resync` |  |  | This client fell behind and events were dropped. Re-subscribe for a fresh snapshot; nothing between from_seq and the new snapshot arrives. |
| `event/flush` |  |  | The end of a batch. Render here and not before, so a client never paints half an update. |
| `event/rendition.plan` |  |  | The programme's rendition plan changed: an output that asks for a rendition was added, changed or removed, or the governor stopped or brought back an encoder. plan is what rendition.plan answers. |
| `event/governor.shed` |  |  | The machine ran short while on air and the governor stopped something to keep what is on air whole: what it was and why. It is brought back by itself when there is room again. |
| `event/show.changed` |  |  | A show was added, renamed, started, stopped, died or came back. Sent by the station to every client, whichever show it is looking at. |
| `event/show.removed` |  |  | A show was removed. Its process was stopped first. |
| `event/show.health` |  |  | A show's health changed state, or an alarm began or ended. Never sent for a number alone: read those with show.stats. |
| `event/feed.failed` |  |  | A feed could not be read (a refused connection, a timeout, a body that would not parse, a response over 4 MB), or one of its bindings could not write what it read. `binding` names the binding when it was the write. Sent on the first failure in a row, not on every retry; what was last written stays on air. |
| `event/feed.recovered` |  |  | A feed or a binding that was failing works again. `failures` is how many attempts in a row failed before this one. |
| `event/presence.changed` |  |  | Somebody connected to /rpc, left, or said which scene they are editing. Carries the whole list, as presence.list answers it. Sent only to a client that subscribed to it, and nothing is worked out while nobody has. |
| `event/prompter.changed` |  |  | The prompter moved: a script was loaded, it was played, paused, sped up, sent to a marker, or its look changed. Carries the whole state. Nothing is sent while it scrolls; a screen works out where it is from position, at_ms and speed. |
| `event/prompter.script.changed` |  |  | A script was saved or removed. The text is not carried: ask prompter.script.get, or prompter.rows for the one on the prompter. |
| `event/guest.changed` |  |  | An invite was made, revoked or ran out, a guest joined, went live or left, or talkback was held or let go. Carries the whole list, as guest.invite.list answers it, without any key. |
| `event/fx.assigned` |  |  | fx.assign changed the transition a take uses when it names none, for one scene or for every take. Carries every assignment, as fx.list answers them in assigned, so an open page follows a choice made on another. |
| `event/health` |  |  | This show's health changed: its state (ok, warning, alarm, off) or the kinds of its alarms, never a number alone. From a show that composites; the station sends it on to every client as show.health with the show's id. docs/reference/show-health.md says what each alarm watches. |

## The routes this replaces

The paths below still answer, for one release, with a `Deprecation: true` header. Move to the method named beside each one.

| Was | Now |
|---|---|
| `GET /api/status` | `core.status` |
| `GET /api/agent/state` | `agent.state` |
| `GET /api/snapshot/{name}` | `snapshot.get` |
| `POST /api/take` | `program.take` |
| `POST /api/golive` | `program.golive` |
| `POST /api/shutdown` | `core.shutdown` |
| `GET /api/media` | `media.list` |
| `POST /api/media/upload` | `media.upload` |
| `POST /api/media/{name}/convert` | `media.convert` |
| `DELETE /api/media/{name}` | `media.remove` |
| `POST /api/adbreak` | `adbreak.start` |
| `POST /api/adbreak/end` | `adbreak.end` |
| `POST /api/sources` | `source.add` |
| `DELETE /api/sources/{id}` | `source.remove` |
| `POST /api/sources/{id}/audio` | `source.audio.set` |
| `POST /api/sources/{id}/seek` | `source.seek` |
| `GET /api/outputs` | `output.list` |
| `POST /api/outputs` | `output.add` |
| `DELETE /api/outputs/{id}` | `output.remove` |
| `POST /api/outputs/{id}/reconnect` | `output.reconnect` |
| `GET /ws` | `core.subscribe` |

| Path | What it is |
|---|---|
| `GET /` | the reference web UI, served from the binary |
| `GET /rpc` | the JSON-RPC WebSocket. Everything in `methods` is reachable here. |
| `GET /api/v1/status` | an alias for GET /api/v1/core/status, because it is what people type |
| `GET /api/v1/auth/status` | whether this mixer has accounts and who the request is signed in as, answered as account.get answers. Needs no credential |
| `POST /api/v1/auth/login` | {"username", "password"} from the mixer's own page: answers with an HttpOnly, SameSite=Strict session cookie that every route then accepts as it accepts a token. 401 on a wrong pair, 429 with Retry-After after too many |
| `POST /api/v1/auth/logout` | ends the session the request carries and clears its cookie |
| `ANY /api/v1/{*rest}` | every method's REST route, generated by the transform rule |
| `GET /api/v1/fx/{name}/preview.jpg` | an fx item's preview strip: twelve frames side by side in one JPEG, as fx.preview describes; the token may be ?token= |
| `POST /api/v1/fx/upload` | ?name=pack.zip with the file as the body: kept under the fx library and imported, answering what fx.import answers |
| `POST /api/v1/luts/upload` | ?name=look.cube with the file as the body: a .cube, .3dl or .png LUT imported into the LUT library, answering what lut.import answers |
| `GET /api/v1/gallery/{id}/preview.jpg` | a gallery item's picture as a JPEG, for an <img>: ?width= (64 to 1920) and ?background= (checker, black, white, #rrggbb), as gallery.preview draws it |
| `GET /api/v1/gallery/{id}/files/{*path}` | one of a gallery item's own files: an HTML graphic's page for the browser source, a clip for a moving preview. Open to a process on the mixer's machine; a token with read from anywhere else |
| `GET /api/v1/channels/{id}/streams/{stream}/thumbnail.jpg` | a live channel stream's picture as a JPEG, for an <img>: ?width= (16 to 640, 320 when left out), as channel.thumbnail makes it; the token may be ?token=. 409 with data.retry_after_ms while the first keyframe is on its way, 409 with data.state idle when nothing is publishing |
| `GET /api/v1/gallery/exports/{file}` | a zip gallery.export wrote, to download |
| `POST /api/v1/gallery/upload` | ?name=<file name>, the body a file: checked and taken into the gallery as gallery.import does, answered with what was added and what was refused and why |
| `POST /whip/{channel}/{stream}` | WHIP ingest for a channel that has WHIP on. The body is the SDP offer, the channel's key is the bearer token, and the answer is 201 with the SDP answer and the session's Location. |
| `DELETE /whip/{channel}/{stream}/{session}` | ends a WHIP session, as the WHIP client does when it stops publishing |
| `PATCH /whip/{channel}/{stream}/{session}` | 405: every candidate is in the answer, and none are taken later |
| `GET /hls/{output}/master.m3u8` | an hls/output's multivariant playlist. Readable with the output's viewer key as ?key= (output.list playback.master_url_path) or a token with read, or with nothing from loopback and private networks when params.access is open |
| `GET /hls/{output}/manifest.mpd` | the same segments as a DASH MPD, dynamic, with a SegmentTimeline per representation; the same keys as the playlists |
| `GET /hls/{output}/{rung}/index.m3u8` | one rung's media playlist; _HLS_msn and _HLS_part hold it until that part exists (LL-HLS blocking reload) |
| `GET /hls/{output}/{rung}/{file}` | init.mp4, a CMAF segment {n}.m4s or an LL-HLS part {n}.{p}.m4s, or an MPEG-TS segment {start_ms}.ts, from memory |
| `GET /hls/{output}/master-ts.m3u8` | an hls/output's MPEG-TS multivariant playlist, with params.segments ts or both: main carries the picture and the first sound, each further sound is its own rendition. The same keys as master.m3u8 |
| `GET /hls/{output}/{rung}/ts.m3u8` | an MPEG-TS media playlist, main or audio<n>; segments named by their UTC start in ms |

## The ext table

A client declares which expensive streams it wants. The core does no work for a stream nobody asked for. An `ext` key is the subscription for its own events: ask for `meters` and you get `event/meters`, whether or not `meters` is among your event patterns. Keys marked not implemented are accepted and reported back in `ignored_ext`, so a client written against the whole table still connects.

| Key | Value | Turns on | In this build |
|---|---|---|---|
| `multiview` | `{fps: 1..30, width: 320..1920} or false` | the mosaic pipeline, built on the first subscriber and stopped on the last, plus event/multiview.layout and the binary frames | yes |
| `meters` | `true` | event/meters | yes |
| `tally` | `true` | event/tally | yes |
| `positions` | `true` | event/source.position | yes |
| `thumb` | `{fps}` | per source thumbnails from a node | not yet |
| `preview` | `{fps, width} or "full"` | event/preview.frame: the armed scene, composited in the multiview pipeline from the per source thumbnails and published on this socket, to /mjpeg/preview, to scene.preview.frame and to its own cell on the mosaic. "full" composites it at the canvas's own size while a client is subscribed, so a designer's handles land on real coordinates | yes |
| `programme` | `{fps, width} or true` | event/programme.frame: the programme at full quality, off the raw programme              tee behind a leaky queue, encoded as JPEG at the canvas's size (or `width` if              smaller) and the programme's rate (or `fps` if lower) while a client is              subscribed. For a full screen output; it costs one JPEG encode per frame | yes |
| `telemetry` | `{hz: 1..10}` | event/telemetry | not yet |
| `agent` | `true or thresholds` | event/agent.state with a snapshot URL | not yet |

## Errors

One shape everywhere: `{"error": {"code", "message", "data"}}`, with `trace_id` beside it. The message names the current state and the next step, and an unknown id lists the ids that would have worked.

| Code | Meaning | HTTP | Retryable |
|---|---|---|---|
| -32700 | the body was not JSON | 400 | no |
| -32600 | the envelope was not a JSON-RPC request | 400 | no |
| -32601 | no such method | 404 | no |
| -32602 | the params were wrong for this method | 400 | no |
| -32603 | the core failed while handling the call | 500 | yes |
| -32001 | not in a state that allows this | 409 | yes |
| -32002 | refused by the token's scopes | 403 | no |
| -32003 | refused by a safety rule | 429 | yes |
| -32004 | no such id | 404 | no |
| -32005 | the plugin did not declare that placement | 400 | no |
| -32010 | the plugin died during the call | 500 | yes |
| -32011 | a protocol line was over 4 MiB | 400 | no |
| -32012 | the change needs the instance restarted | 400 | no |
| -32020 | a confirm token is needed first | 428 | yes |

When a client can do the next step for the person, `data.action` says so: an object with `kind`, a `label` for the button and the fields below. The same object can ride on an `alert` event. A client that does not know a kind shows the message alone.

| Kind | Fields | What the button does |
|---|---|---|
| `set-config` | key, value, applies | config.set with that one value; a restart follows when applies is restart |
| `install-plugin` | name | plugin.add with the name as the source |
| `enable-plugin` | name | plugin.enable |
| `open` | panel, dialog, key | show that part of the client |
| `retry` | after_ms | the same call again, after the wait |
| `restart` |  | core.restart, when core.info says restart.possible |
| `setup` | piece | setup.start with that piece, then the same call again once it is ready |
| `copy` | command | nothing to call: show the command with a copy button |

