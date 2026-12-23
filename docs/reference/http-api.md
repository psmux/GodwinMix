# The HTTP API

Every route the mixer serves. The UI, `gmx ctl` and the MCP server all use
these and nothing else. A generated `openapi.json` and a `protocol.md` from
`godwinmix --api-info` are planned; this page is written by hand until then.


| | |
|---|---|
| `GET /api/status` | full snapshot |
| `GET /api/media` | ad clips found in the configured library. `GET /api/v1/media` is `media.list`: `{dir, items, folders, error}`, narrowed by `?folder=`, `subfolders`, `tag` and `query` (see [media library folders and tags](media-library.md)), plus `"created": true` on the listing that had to make a missing folder. `error` is set only when the folder could not be read or made |
| `GET /api/v1/path/list` | `path.list`, operate scope, since it shows the names of folders anywhere on the mixer's disks. `?path=` names a folder on the mixer; absent, empty or `~` is its home folder, a relative path starts there, and a bare drive letter such as `D:` is the top of that drive. Any folder on any drive can be listed. Answers `{path, parent, writable, dirs: [{name, path, writable}], truncated, roots: [{label, path}]}`: folders only, sorted, none hidden (a dot name, or on Windows the hidden or system attribute), at most 500. Paths come back as a person types them, `D:\Recordings` and `\\nas\shows`, never with the `\\?\` prefix unless the path needs it (260 characters or more, or a name such as `CON`). `parent` is null at the top of a drive or of `/`. The roots are `Home`, `Media folder` and `Config folder` when they exist, then on Windows every drive letter as `C:`, `D:` (not probed, so an empty card reader is listed and answers -32001 with `data.reason` when opened), and on Linux and macOS `Computer` for `/` and each folder under `/Volumes`, `/media`, `/media/$USER`, `/run/media/$USER` and `/mnt`. A folder that is not there is -32004 with `data.nearest`, the closest one that is |
| `POST /api/v1/path/create` | `path.create`, operate scope. `{"parent": "/home/show/Videos", "name": "Easter"}` makes one folder inside a folder `path.list` shows and answers with its listing. A folder already there is listed, not refused. A name with a separator, a leading dot or one of `: * ? " < > \|` is refused with -32602 and `data.name` |
| `POST /api/take` | `{"source": "cam1"}`, or `{"source": null}` for black |
| `POST /api/sources` | add a source at runtime: `{"id","uri","name","kind","superimpose"}` |
| `DELETE /api/sources/{id}` | remove one |
| `POST /api/sources/{id}/audio` | `{"gain","muted"}` on any source; `{"page","media"}` only on a superimposed one, 409 otherwise. Every field optional, and only what is named moves. Answers with every value read back off the elements |
| `POST /api/adbreak` | `{"uri": "/path/to/ad.mp4"}`, optional `at_running_time_ms` and `return_to` |
| `POST /api/adbreak/end` | cut the ad short and return early |
| `GET /api/outputs` | destinations and their state |
| `POST /api/outputs` | add a destination: `{"id","uri","policy"}` |
| `DELETE /api/outputs/{id}` | stop sending to one |
| `POST /api/outputs/{id}/reconnect` | force a reconnect |
| `POST /api/shutdown` | stop the mixer; what the desktop app's "Quit and stop the mixer" sends |
| `POST /api/v1/core/restart` | `core.restart`, admin scope. On a mixer started with `--supervised` it answers `{"restarting": true, "how": "supervised", "message"}` and exits with status 75 for its supervisor to start it again. On one started by hand it answers `{"restarting": false, "how": "none", "message"}`, the message saying how to restart it, and keeps running. `core.info` carries `supervised` and `restart: {possible, how}` so a page can decide before it asks. See [restart the mixer](../how-to/restart-the-mixer.md) |
| `GET /api/agent/state` | the state a language model needs, compact: programme, sources with their state and motion, outputs, a snapshot URL pattern. `?response_format=detailed` adds the audio peak per source, the last five takes and the safety limits in force. See [agent-state.md](agent-state.md) |
| `POST /api/v1/program/revert` | take back to the shot before this one |
| `GET /api/v1/program/history` | the last hundred takes, newest first, each with the token that asked |
| `GET /api/v1/program/thumbnail` | `program.thumbnail`, read scope. `?width=` 16 to 320, made even, 320 when left out. What is on air as `{jpeg, width, height, at_ms}`, the JPEG in base64 and in the canvas's shape, or `{pending: true, retry_after_ms}` while the first picture is on its way. An ask keeps one picture a second coming for ten seconds and builds no mosaic; `gmx_stream_clients{kind="thumbnail"}` is 1 while that runs. A station's wall reads it for each show that composites |
| `GET /api/v1/tasks` | every background job, newest first |
| `GET /api/v1/tasks/{id}` | one job: `state`, `progress`, `result`, `error`. See [tasks.md](tasks.md) |
| `POST /api/v1/tasks/{id}/cancel` | ask one to stop, cooperatively |
| `GET /api/snapshot/sheet.jpg` | every source and the programme in one mosaic JPEG; `?width=N` scales it |
| `GET /api/snapshot/program.jpg` | the programme alone, taken from the programme itself rather than the mosaic: `?width=N` is honoured up to the canvas's width. No mosaic is built for it |
| `GET /api/snapshot/{source_id}.jpg` | one source alone, cut from its cell on the mosaic. A `?width=N` wider than the cell holds the mosaic wider for as long as stills are being asked for, up to a 3840 wide mosaic, so a source's still is at most its cell at that size: 1920 with two cells, 1280 with three columns |
| `POST /api/golive` | `{"url", "rtmp", "superimpose", "id"}`: add a page as a source, add the destination, take it once live; answers 202 |
| `GET /ws` | JSON events and state, plus mosaic JPEGs as binary frames |

The `/api/v1` routes are generated from the method table rather than written
out, so `GET /api/v1/core/api` is the list and `godwinmix --api-info` prints the
same thing without a mixer. The ones the how to pages reach for:

| | |
|---|---|
| `POST /api/v1/sources` | the whole of `source.add`: `{"id","uri","name","type","place","latency_ms","params"}`. `uri` is required, and the type id goes in it when a source has no address of its own |
| `POST /api/v1/sources/{id}/duplicate` | `source.duplicate`: `{"name","new_id"}`, both optional. Another source with the same address and settings, which `source.add` cannot do from the shortened address a client is shown |
| `POST /api/v1/sources/{id}/restore` | `source.restore`: puts back one of the last sixteen sources `source.remove` took away, with its id, fader and mute |
| `POST /api/v1/sources/{id}/on_loss` | `source.on_loss.set`: `{"backup","after_secs","transition","duration_ms","return","return_after_secs"}`, naming only what moves; `backup` is needed the first time. See [keep the show on air when a feed drops](../how-to/keep-the-show-on-air-when-a-feed-drops.md) |
| `POST /api/v1/sources/{id}/on_loss/clear` | `source.on_loss.clear`: no body. The source has no backup now; one on air comes off at once |
| `POST /api/v1/sources/{id}/backup/return` | `source.backup.return`: no body. The source goes back on air in place of its backup now. Refused while it has no picture |
| `POST /api/v1/sources/{id}/backup/stay` | `source.backup.stay`: no body. The backup stays on after the source is back, until `source.backup.return` |
| `POST /api/v1/outputs` | `output.add`: `{"id","uri","policy"}` |
| `POST /api/v1/outputs/{id}/set` | `output.set`: `{"uri","policy","queue_secs"}`, naming only what moves. `uri` is write only and an absent one keeps the address in force, which is how a stream key is replaced without anything ever reading it back. See [stream to a platform](../how-to/stream-to-a-platform.md) |
| `POST /api/v1/outputs/{id}/stop` | `output.stop`: no body. Stops sending to one destination and keeps it, address, key and all; its state reads `stopped` until `output.start`. See [stop streaming and quit](../how-to/stop-streaming-and-quit.md) |
| `POST /api/v1/outputs/{id}/start` | `output.start`: no body. Sends to a stopped destination again with the address and key it kept |
| `POST /api/v1/tool/call` | `tool.call`: `{"name","arguments"}`, the name being `<plugin>/<tool>`, and `source` to send it to the plugin process behind one source. The body may be up to 4 MiB, the length of one line to a plugin |
| `GET /api/v1/plugins/{id}/settings` | a plugin's settings, and `POST` with `{"settings":{...}}` changes the keys it names |
| `GET /api/v1/channels` | `channel.list`: every RTMP channel with its keys as hints, its streams and its destinations, and the port they share. See [channels.md](channels.md) |
| `POST /api/v1/channels` | `channel.add`: `{"name","app","auto_source","key_mode"}`, only `name` required. The answer carries the first key; `channel.key.reveal` reads it again |
| `POST /api/v1/channels/{id}/key/add` | `channel.key.add`: `{"label"}`. Another key, in the answer |
| `POST /api/v1/channels/{id}/key/remove` | `channel.key.remove`: `{"key"}`. A publisher on air with it is cut off |
| `POST /api/v1/channels/{id}/key/reveal` | `channel.key.reveal`: `{"key"}`. Answers `{"secret"}`. Admin only, and logged with who asked |
| `POST /api/v1/channels/{id}/destination/add` | `channel.destination.add`: `{"platform","label","server","key","stream","enabled"}`. See [restream a channel](../how-to/restream-a-channel.md) |
| `POST /api/v1/channels/{id}/destination` | `channel.destination.set`: `{"destination", ...}`, naming only what moves. A key left out is kept |
| `POST /api/v1/channels/{id}/destination/remove` | `channel.destination.remove`: `{"destination"}` |

Widths over `[snapshot] max_width` (1280 unless the config says otherwise) are
refused unless the request carries `allow_large=true`; `/api/v1/snapshot/{id}`
takes the same `width`, `force` and `allow_large`.

A JSON body is read up to 1 MiB, or 4 MiB for `tool.call`, and a graphic saved
to or imported into the gallery takes what an upload takes. A longer body is
answered 413 with `-32602`, a sentence naming the limit and `data.limit_bytes`,
after the rest of it has been read, so the client hears the answer rather than
a reset connection. Through a station the answer is the same.

A scheduled take takes `at_running_time_ms`, armed on the pipeline clock so it
lands on the intended frame rather than whenever the request happened to arrive.

A take is also subject to the rules in [safety.md](safety.md): a minimum hold,
a rate limit and the ITU-R BT.1702-3 flash guard. A refusal is HTTP 429 with
`-32003`, `data.rule` and `data.retry_after_ms`.

Every route that asks the mixer something waits five seconds for it and no
longer. A mixer whose command loop is held answers rather than hanging:
`/api/status` and `/metrics` give 503 with the name of the command holding the
loop and how long it has been there, and `/api/v1` gives `-32001` with
`data.command`, `data.held_ms` and `data.retryable`. The same wedge writes one
error line into the log naming that command, so a CI run or an operator can
see which one it was. A page that loads while this is happening shows the
warning instead of drawing nothing.

Restarting a source, stopping a removed one and reconnecting an output do not
run on the command loop. Each runs on a thread of its own, named `restart-<id>`,
`stop-<id>` or `reconnect-<id>`, so a pipeline that takes seconds to come down
costs that source or output and nothing else: status and takes keep answering.
One that runs past three seconds writes a warning naming it, and another line
when it finishes. `source.restart` and `output.reconnect` answer as soon as the
work has started. A source added again under an id whose old pipeline is still
stopping waits for it, three seconds at most, before it is built.

With `[control] token` set (or `GODWINMIX_TOKEN` in the environment) every
request carries `Authorization: Bearer <token>`. `GET` requests and the
WebSocket also accept `?token=`, so an `<img>` tag can fetch a snapshot.

