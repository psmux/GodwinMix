# Configuration

Every key the mixer reads, with its default and what it is for. The file is
TOML. A mixer started with no config file writes a complete annotated one where
the config would be, and starts on it. Print the same text with:

```sh
godwinmix --example-config > godwinmix.toml
```

It is [`godwinmix.example.toml`](../../godwinmix.example.toml) from the
repository with every `[[sources]]` and `[[outputs]]` table commented out, so a
first run starts with nothing that tries to connect. This page is the flat list; that file is the same
material in the order you would fill it in.

Sections may be left out entirely. Every key has a default and the mixer starts
with an empty file.

The scalar keys on this page can also be read and changed on a running mixer
with `config.get` and `config.set`, which edit this file in place and say
which changes are live and which wait for a restart. See
[the config methods](config-methods.md).

## `[canvas]`

The contract every source is normalised to. It cannot change while a broadcast
is running, because the output encoder is started once and never restarted, so
pick it deliberately before you go live.

| Key | Default | Meaning |
|---|---|---|
| `width` | 1920 | canvas width in pixels |
| `height` | 1080 | canvas height |
| `fps` | 30 | canvas frame rate; every source is retimed to it. A whole number from 1 to 120, or a broadcast rate: `23.976`, `29.97`, `59.94` or `119.88`, kept as the exact fraction (30000/1001 for 29.97). A string such as `"30000/1001"` works too. `core.info` reports the whole rate in `fps` and the fraction in `fps_fraction` |
| `sample_rate` | 48000 | audio sample rate in Hz |
| `channels` | 2 | audio channels |

## `[program]`

The programme encoder, which runs from the moment the first output is added
until the mixer stops.

| Key | Default | Meaning |
|---|---|---|
| `video_bitrate_kbps` | 6000 | video bitrate. 2,500 at 720p30 is the recommended starting point on a small uplink |
| `audio_bitrate_kbps` | 160 | audio bitrate |
| `keyframe_interval_secs` | 2 | keyframe interval. Two seconds is what every CDN asks for |
| `audio_ramp_ms` | 180 | audio crossfade on a take. Zero gives an audible click |
| `av_offset_ms` | unset | milliseconds to hold video back relative to audio at the encoders. Unset means the measured priming delay of the AAC encoder in use, from its `priming_delay_ms` in the codec catalogue (`fdkaacenc` 43 ms, `atenc` 44, `voaacenc` 33, `avenc_aac` 21, `mfaacenc` 0) |

## `[multiview]`

The operator's mosaic: every source and the programme in one JPEG stream over
the WebSocket. It is a second encoder and it costs, so it stops when nobody is
watching.

| Key | Default | Meaning |
|---|---|---|
| `enabled` | true | build the mosaic at all. `false` removes it entirely |
| `width` | 960 | width of the whole mosaic, not of one cell |
| `height` | 540 | height of the whole mosaic |
| `fps` | 8 | mosaic frame rate |
| `jpeg_quality` | 60 | JPEG quality, 1 to 100 |
| `include_program` | true | show what is going out as one of the cells |

Bandwidth is roughly `width * height * fps * quality` to each connected
operator. The measured figure at the defaults is 8.0 fps, 22.7 KB a frame,
about 1.5 Mbit/s.

## `[control]`

| Key | Default | Meaning |
|---|---|---|
| `bind` | `"0.0.0.0:8080"` | address and port for the HTTP API, the WebSocket and the UI |
| `ui_dir` | unset | serve static UI files from this directory instead of the page built into the binary |
| `token` | unset | bearer token every `/api/*` request and the WebSocket must carry. Unset means the port is open to whoever can reach it |

`GODWINMIX_TOKEN` in the environment overrides `token`, so a deployment can keep
the secret out of the config file. Put it there rather than here.

## `[control.tls]`

HTTPS on the control port, on the same port as HTTP. See
[serve the control port over HTTPS](../how-to/serve-https.md).

| Key | Default | Meaning |
|---|---|---|
| `enabled` | `true` | answer HTTPS as well as HTTP. Off, the port answers plain HTTP only |
| `cert` | unset | a PEM certificate file, full chain, to use instead of the one the mixer makes. Relative paths are read from the config file's folder. Needs `key` |
| `key` | unset | the PEM private key that goes with `cert` |

With neither `cert` nor `key` the mixer makes a certificate authority for the
machine and a certificate signed by it on the first start, seals both keys in
the secret store and writes the authority's certificate beside the config as
`<config name>.control.crt`, which it also serves at `/ca.crt` and `/ca.pem`. All three keys take effect
on the next start. `core.info` reports what is in force under `tls`.

## `[hardware]`

| Key | Default | Meaning |
|---|---|---|
| `decode` | `"auto"` | `auto`, `nvidia`, `va`, `videotoolbox`, `mediafoundation`, `d3d11`, `software` |
| `encode` | `"auto"` | the same set |
| `gpus` | `"first"` | what a channel's conversion does on a machine with several NVIDIA cards when its rendition names none: `first` keeps it on card 0, `spread` puts it on the card with the least work when it starts, as `video.gpu = "auto"` does. See [split channels across GPUs](../how-to/split-channels-across-gpus.md) |

Decode and encode are chosen independently. `auto` picks the best backend
present; naming one makes startup fail when it is missing, which is what you
want on a server you control. See
[choose a hardware encoder](../how-to/choose-a-hardware-encoder.md).

## `[media]`

The media library, on the machine running the mixer. It lists video, audio and
still images. Browser file selection uploads a copy into this directory before
adding it as a source, including when the operator is on another machine.
See [media upload](media-upload.md) for accepted formats and collision handling.

| Key | Default | Meaning |
|---|---|---|
| `dir` | `"media"` | where the clips are |
| `max_depth` | 3 | how deep to recurse into subdirectories |
| `max_files` | 500 | upper bound on the listing, so a path pointing at something enormous cannot hang the control server |
| `probe_timeout_secs` | 3 | seconds to spend working out one file's duration |
| `allow_upload` | true | whether the control port may write files into the library |
| `max_upload_bytes` | 2147483648 | largest upload accepted. The body streams to disk, so this is about disk, not memory |
| `convert_threads` | 2 | x264 threads for a conversion, capped so a transcode cannot take every core from the live programme encoder |

## `[safety]`

The rules that stand in front of every take, for every caller through every
door. Enforced in `program.take`, not in a plugin and not in an agent's
prompt. [`docs/reference/safety.md`](safety.md) has the whole story.

| Key | Default | Meaning |
|---|---|---|
| `min_hold_ms` | 8000 | a take within this window of the last one is refused with -32003 and the milliseconds left |
| `max_takes_per_minute` | 12 | takes allowed in any rolling minute, counted per core |
| `flash_guard` | true | the ITU-R BT.1702-3 hold: a cut changing luminance by 20 cd/m2 over more than a quarter of the frame is held 360 ms from the next one (334 above 50 Hz), at most three in a second |
| `on_operator_silence` | `{ after_secs = 120, action = "alert" }` | what happens when the token that made the last take stops calling |

`action` is `"alert"`, `"hold"`, `"slate"` or `"fallback:<source id>"`. The
default is `alert` because a programme that keeps running is the safe state.
A misspelt action is a startup error rather than a silent `alert`.

`min_hold_ms` is a default, not a standard: no standards body publishes a
minimum shot length. The flash guard is the one hold that is regulated, and it
is on by default.

## `[[tokens]]`

Several credentials, each with its own scopes, beside the single
`[control] token` which still works and still carries everything.

| Key | Default | Meaning |
|---|---|---|
| `id` | required | legible, and recorded against every take in `program.history` |
| `secret` | required | the bearer token |
| `scopes` | `["read"]` | `read`, `operate`, `admin`. Anything more than read has to be asked for |
| `confirm` | `"none"` | `"required"` makes a destructive call answer -32020 with a confirm token first |
| `rehearsal` | false | accepted only by a core started with `--rehearsal` |
| `profile` | `"standard"` | which MCP tool surface this credential is meant for: `standard` or `minimal` |
| `agent` | false | this credential belongs to an unattended agent, so its `safety` override may only tighten |
| `safety` | none | `{ min_hold_ms, max_takes_per_minute, flash_guard }`, overriding `[safety]` for this token |

## Accounts

Usernames and passwords for people, optional, kept outside the config in
`<config stem>.users.toml` beside it (`godwinmix.users.toml` for
`godwinmix.toml`). There is nothing to set in the config itself. With no
accounts the mixer works on tokens as before. Once one exists:

* the page shows a sign in page instead of the token box;
* a port with no token is no longer open: it asks everybody to sign in;
* a sign in makes a session that authenticates exactly like a token whose
  scope is the account's role (`view` is `read`, `operate` is `operate`,
  `admin` is `admin`), with the account's `confirm` policy and `safety`
  numbers, and is recorded in `program.history` under the username;
* every token keeps working: `[control] token`, `[[tokens]]`, device tokens
  and plugin tokens.

The file holds argon2id password hashes and SHA-256 digests of session
secrets, mode 0600. It is rewritten whole when somebody signs in or an admin
changes something; manage it with Mixer settings > Users, the `user.*`
methods or `godwinmix users`, not by hand. A file that does not parse is left
alone and the mixer keeps the accounts it last read.

| Route | What it does |
|---|---|
| `GET /api/v1/auth/status` | `{"accounts", "user", "role", "via"}`: whether the mixer has accounts and who the request is. `via` is `session`, `token`, `open` or `none`. Needs no credential |
| `POST /api/v1/auth/login` | `{"username", "password"}`. 200 with the session cookie, 401 on a wrong pair, 429 with `Retry-After` after too many, 403 from another origin, 409 when the mixer has no accounts |
| `POST /api/v1/auth/logout` | ends the session the request carries and clears the cookie |

The cookie is `gmx_session_<port>`: HttpOnly, SameSite=Strict, Path=/, 30
days, Secure when the page is on HTTPS. Every route that takes a bearer token
takes it: REST, `/rpc`, uploads, snapshots, HLS and WHEP. A request is refused
the cookie when `Sec-Fetch-Site` is anything but `same-origin` or `none`, or
when `Origin` names another host than `Host`.

Sign in is held after 10 failures from one address or 5 against one username
in 15 minutes. Sessions last 30 days. Disabling, removing or changing the role
of an account ends or refreshes its sessions at once.

The methods are `user.list`, `user.add`, `user.update`,
`user.reset_password`, `user.remove`, `user.sessions` and `user.sign_out`
(admin), and `account.get` and `account.change_password` (anyone signed in).
See [Sign in with a username and password](../how-to/sign-in-with-a-username-and-password.md).

## `[[hooks]]`

Your code, called when something happens. One block each. A plugin declares its
own hooks in its manifest and does not appear here.

| Key | Default | Means |
|---|---|---|
| `event` | required | One of `take.before`, `take.after`, `source.added`, `source.removed`, `source.state`, `output.state`, `alert.raised`, `session.start`, `session.end`, `plugin.loaded`, `plugin.failed`, `plugin.state` |
| `http` | | A URL to POST the event to |
| `command` | | A command line; the event arrives as JSON on stdin |
| `plugin` | | A plugin to call over JSON-RPC |
| `timeout_ms` | 20 | `take.before` only, 1 to 100 |
| `name` | | What `event/hook.blocked` calls this one |

Exactly one of `http`, `command` and `plugin`.

```toml
[[hooks]]
event = "take.after"
http = "https://tally.example/on-take"
```

Only `take.before` can delay anything, and only by its own `timeout_ms`. A hook
that does not answer in time is skipped, the take goes ahead, and
`event/hook.blocked` says so. A block that does not parse is reported at
startup and skipped; the mixer comes up.

Full detail in [hooks](hooks.md) and
[run your own code when something happens](../how-to/hooks.md).

## `[security]`

| Key | Default | Meaning |
|---|---|---|
| `allow_exec_sources` | false | allow `exec:` sources, which run a command line on this machine |

Off by default and deliberately so. An `exec:` source is arbitrary code
execution for anyone who can reach the control port, which is a much larger
grant than "can switch cameras".

## `[browser]`

How `web+` sources are rendered. The preferred renderer is the CEF sidecar
`godwinmix-browser`. When it is not found, `web+` falls back to GStreamer's
`wpesrc`.

| Key | Default | Meaning |
|---|---|---|
| `sidecar` | unset | path to `godwinmix-browser`. Unset means look next to this executable, then on `PATH`. A path that does not exist makes `web+` fail with a clear message rather than silently falling back |
| `args` | `[]` | extra arguments appended to the sidecar's command line |
| `env` | `{}` | environment for the sidecar on top of the mixer's own. On a headless Linux box this is where `DISPLAY` and `PULSE_SINK` go |
| `overlay_fps` | 10 | frames per second the browser draws at while it is only drawing the page over video the mixer decodes itself |

`overlay_fps` is worth understanding before raising it. A superimposing page's
frames carry an alpha channel and cross raw, at 4 bytes a pixel against I420's
1.5, so a 720p page at the full canvas rate is 110 MB/s where an ordinary
source is 41. The compositor holds the last page frame between updates, so the
picture still leaves at the canvas rate with the video moving underneath.

## `[stall]`

What the supervisor does with a source that has stopped delivering.

| Key | Default | Meaning |
|---|---|---|
| `restart_after_secs` | 10 | seconds a source may deliver nothing before its pipeline is rebuilt. Doubles with each restart that does not hold, to 16 times this at most, and counts a quarter while the programme itself is short of frames; see [sources](sources.md#when-a-source-stops-delivering) |
| `connect_timeout_secs` | 15 | seconds a source that pulls its feed from a server may go from a start or restart without delivering anything before it is restarted. Zero turns it off. Listeners and plugin sources are never held to it; see [sources](sources.md#when-a-source-never-delivers) |
| `rebuild_attempts` | 3 | attempts at full speed before the backoff starts |
| `rebuild_backoff_secs` | 30 | first delay after those attempts |
| `rebuild_backoff_max_secs` | 300 | ceiling the delay doubles up to |
| `hold_last_frame` | true | keep the last frame of a source on programme for up to 45 seconds while it is stalled, restarting or being rebuilt, instead of cutting to the slate; see [sources](sources.md#what-the-programme-shows-meanwhile) |

The backoff exists because of two specific nights: 485 rebuilds one night and
1,174 the next, on a superimposed source that could not recover. The counter is
cleared once the source has stayed live for a minute after its last restart,
not at its first frame: on 2026-10-05 a page that came back for two seconds
between stalls was rebuilt 43 times in an hour because its first frame cleared
it every time.

## `[memory]`

The show's memory guard. Every five seconds the show reads its own private
memory (the commit size on Windows, the resident anonymous memory on Linux,
the resident size on macOS) and compares it with this.

| Key | Default | Meaning |
|---|---|---|
| `guard_mb` | unset | megabytes past which the show raises a `memory` alarm, names its five fullest queues in the log and restarts the source whose queue holds the most. Unset is a quarter of the machine's memory or 4096, whichever is lower. 0 switches the guard off. Takes effect at the next check, without a restart |

The guard restarts a source only when one of its queues holds at least
64 MB and filled by its byte or buffer limit rather than its time limit. It
then waits 30 seconds before it restarts anything else, and five minutes
before it restarts the same source again. The
programme, the encoder and the outputs are never restarted by it: their
queues are named in the log and left alone. The alarm clears when the show
falls under nine tenths of the threshold. [Show health](show-health.md#memory)
says how it reaches the wall.

It is the second line, not the first. Every queue the mixer builds already
has a byte and a buffer limit behind its time limit, so a source whose
timestamps stop counting is held where it is rather than queued without end.

## `[vitals]`

This show's alarms on its own programme: black, freeze, silence, failed and
shed outputs, sent as `event/health` when they change.

| Key | Default | Meaning |
|---|---|---|
| `alarms` | false | judge black, freeze and silence, and keep a mosaic up for black and freeze while nobody is looking, which costs a few percent of one core. Off, only failed and shed outputs are judged. Silence is judged only while a source with sound is heard on programme |
| `black_secs`, `freeze_secs`, `silence_secs` | 4, 10, 10 | seconds before each alarm; 0 switches that check off |
| `black_luma`, `black_ratio`, `freeze_diff`, `silence_db` | 38, 0.98, 0.002, -60 | what counts as black, still and quiet |

`docs/reference/show-health.md` has every threshold and what each costs.

## `[ingest]`

What encoders are told, for a mixer they reach through something else: a
proxy, a NAT, a name in DNS. Every place the studio shows where to publish
(the channels panel, its copy buttons, `channel.list` and `channel.get`)
uses these instead of this machine's own address and port. Each channel adds
its own part as usual. Unset, nothing changes.

| Key | Default | Meaning |
|---|---|---|
| `advertise_rtmp` | unset | the RTMP server part, for example `"rtmp://live.example.com"`. A channel adds `/<app>` |
| `advertise_rtmps` | unset | the RTMPS server part, for example `"rtmps://live.example.com:1936"`. A channel adds `/<app>` |
| `advertise_srt` | unset | the SRT server part, for example `"srt://live.example.com:9000"`. A channel adds `?streamid=<app>/<key>` (or `<app>/main&passphrase=<key>` when its key is not the stream name) |

`channel.list` carries what is set under `advertise`, and `hosts` then lists
the advertised hosts rather than this machine's addresses.

### `[ingest.channel_names]`

The name each channel is shown with, by its application name:

```toml
[ingest.channel_names]
live = "Sunday service"
```

The channel and the input its stream becomes are shown with that name
everywhere: the channels list, the scene sources and the alerts. An input
from the stream `main`, which is what an encoder sends unless told
otherwise, takes the channel's name alone; another stream adds its own
name after it. The name is applied at start whenever it differs from the
one this table gave last time, so a rename with `channel.set` holds until
the table gives the channel a new name.

## `[ui]` `show_ingest_ports`

| Key | Default | Meaning |
|---|---|---|
| `show_ingest_ports` | true | false hides the "Open ports" line and every port number in the channels panel, for a mixer whose encoders use the `[ingest]` addresses. `channel.list` says `show_ports: false` |

## `[scenes]`

| Key | Default | Meaning |
|---|---|---|
| `auto_add_first_input` | false | in a fresh studio, where the first scene is empty and no scene places a source, the first input to go live is put into the first scene, as `scene.item.add` would. Once anything is placed, by this or by a person, it does nothing more |

## `[runtime]`

| Key | Default | Meaning |
|---|---|---|
| `lazy_media` | false | start with no media running. See below |
| `lazy_media_linger_seconds` | 60 | how long the media side stays up after the last input and the last studio client are gone |

With `lazy_media` on, the mixer starts with its control port, its channels
and the ingest listener, and nothing else: no show process, so no programme
pipeline, no encoders, no preview renderers, and no encoder calibration. The
first of these wakes the show:

* a channel stream goes live (its input is added once the show is up);
* a studio client opens its connection (`/rpc`, or a preview or sound
  stream);
* anything else asks the show for something over the API.

Once no stream is live, no studio client is connected, nothing is going out
(no output streaming and no recording) and nothing has asked the show for
anything for `lazy_media_linger_seconds`, the show is stopped again. A show stopped from the shows panel stays stopped: lazy media wakes
only the shows it put to sleep. A machine with no stored encoder calibration
runs it once, 30 seconds after the first wake rather than beside the show's
own start, so it does not hold up the first picture.

Measured with a release build on a 28 core x86 machine that had other work on
it, one default channel, the ingest plugin installed, no publisher and no
client (`dev/lazy-media.sh` checks all of this and prints the numbers):

| | Default | `lazy_media = true` |
|---|---|---|
| Resident memory, the mixer and its children | 180 MB | 41 MB |
| Threads | 103 | 45 |
| Encoder calibration at idle | runs at start | none |
| First RTMP packet to the picture on the programme | 1.7 s (show already running) | 1.3 to 1.6 s (show asleep) |

Of the 41 MB, the ingest listener is about 9 MB and the station about 32 MB,
of which some 7 MB is its own memory and the rest clean pages of the program
and its libraries, which every instance of the same binary on a machine
shares. The control port's runtime starts one thread per core, 29 of the 45
here; `TOKIO_WORKER_THREADS=2` in the environment takes the idle count to 19.

## `[[sources]]`

One table per source. Sources added over the API are written to
`<config>.runtime.toml` beside the config file; once that file exists it is the
authoritative list and these are not merged in. Delete it to go back to the
config.

| Key | Default | Meaning |
|---|---|---|
| `id` | required | the slug the API and the UI use. Legible, stable across restarts |
| `name` | unset | what the operator sees. Defaults to the id |
| `uri` | required | see [sources](sources.md) for every scheme |
| `stall_timeout_secs` | 2.0 | seconds without a frame before the source is treated as dead and faded to the slate rather than frozen |
| `rtmp_client` | `"auto"` | `auto`, `rtmp2` or `librtmp`. The two GStreamer RTMP clients do not work with the same servers |
| `superimpose` | `"off"` | `off`, `auto` or `on`. Web pages only. `auto` hands the page's video to the mixer's own decoder where it can |
| `gain` | 1.0 | the operator's fader, 0.0 silent through 1.0 unity to a ceiling of 10.0, saved so a restart brings the desk back where it was left |
| `muted` | false | muted by the operator, saved separately from the fader so unmuting returns to the level it had |
| `on_loss` | unset | what to show in this source's place when it goes down; see below |

### `on_loss`

A backup for the source: another source drawn wherever this one appears once
it has gone down, and taken off again when it is back. How to use it is
[keep the show on air when a feed drops](../how-to/keep-the-show-on-air-when-a-feed-drops.md).

```toml
on_loss = { backup = "cam-wide", after_secs = 3, transition = "dissolve", duration_ms = 500, return = "auto" }
```

| Key | Default | Meaning |
|---|---|---|
| `backup` | required | the id of the source to show instead. Any source this mixer has. When it is down too, its own `on_loss` backup is used, and so on down the chain |
| `after_secs` | 3 | seconds from the source reading stalled or failed to the backup going on. 0 switches at once. The last frame is held meanwhile, for longer than the usual 45 seconds if this asks for longer. A source that has never connected goes on to its backup at `stall.connect_timeout_secs` (15) after it was added, or at this, whichever is later |
| `transition` | `"fade"` | the transition both ways, any a take can name: `cut`, `fade` (also written `dissolve`), `wipe`, `slide`, `push`, `zoom`, `zoom-out`, `box`, `dip`, or a transition plugin's name. Not `stinger`, which needs a clip of its own |
| `duration_ms` | the transition's own, 300 | how long the transition runs, up to 10000 |
| `return` | `"auto"` | `auto` goes back once the source has been live for `return_after_secs`; `manual` stays on the backup until `source.backup.return` |
| `return_after_secs` | 5 | with `return = "auto"`, how long the source has to stay live before it goes back. A drop inside it starts the count again |

A backup that is not a source here, a source that is its own backup, and a loop
of backups (`a` falls back to `b` and `b` to `a`) stop the config loading, with
the loop spelled out. A transition this build does not have is let through
with a warning, since a transition plugin may bring it; if none does, the
switch is a cut. Values are read in seconds and may be fractions.

## `[[outputs]]`

One table per destination. Each is supervised separately and one failing cannot
touch the programme.

| Key | Default | Meaning |
|---|---|---|
| `id` | required | the slug |
| `uri` | required | `rtmp://` or `rtmps://` |
| `policy` | `"own"` | `own` reconnects fast, for a server you control. `cdn` backs off much harder, because public ingests throttle aggressive reconnects |
| `queue_secs` | 5.0 | seconds of encoded data held before the muxer. This is the buffer that makes a short hiccup invisible to the viewer |

### `[outputs.reconnect]`

Overrides the policy outright. All three keys together.

| Key | Meaning |
|---|---|
| `initial_delay_ms` | first delay before a reconnect |
| `max_delay_ms` | ceiling |
| `multiplier` | how fast the delay grows |

## `[plugins]`

Two different things share this table, and TOML tells them apart by shape. A
sub table is a plugin's own settings, handed to the plugin of that name and
read by nothing else. A plain value is a switch about installing plugins.

```toml
[plugins]
allow_unsigned = true
allow_wasi = []

[plugins.ndi]
discovery_interval_secs = 5
```

| Key | Default | Meaning |
|---|---|---|
| `allow_unsigned` | `true` | whether a plugin nothing signed may be installed. True is what `gmx plugin add ./my-plugin` needs, and it is the whole of the developer path. A mixer running unattended channels sets it false, and then only a signed release installs. |
| `allow_wasi` | `[]` | which WebAssembly plugins may be given the WASI grants their manifest asks for. Empty means none: a component gets no filesystem and no sockets until an operator names it here. The manifest's `wasi` key is the other half, and neither works alone. |
| `[plugins.<name>]` | none | that plugin's settings. The core never reads inside one. |

Four keys inside a `[plugins.<name>]` table are the core's rather than the
plugin's, and the core does read those:

| Key | Default | Meaning |
|---|---|---|
| `max_rss_mb` | none | the memory ceiling. A process over it is restarted, disabled or logged per `on_over_budget`; a WebAssembly component is refused the allocation |
| `max_cpu_percent` | none | the same, for CPU. Processes only |
| `place` | none | which placement to run this plugin at. `wasm` sends a `service` or `transition` into the WebAssembly host instead of a process, when the manifest declares that placement |
| `wasm_fuel`, `wasm_deadline_ms` | 500,000,000 and 500 | what one call into a component may spend. Both are ceilings; lowering one makes a slow component fail sooner |

The trust label an install ends up with is in
[trust and signing](../explanation/trust-and-signing.md). What the WASM grants
mean is in [plugins as WebAssembly components](wasm.md).

## `[marketplaces]`

| Key | Default | Meaning |
|---|---|---|
| `only` | `[]` | which marketplaces a bare plugin name may be resolved through. Empty means every marketplace added with `gmx marketplace add`. A list pins it, which is how an organisation points its operators at its own listings. |

```toml
[marketplaces]
only = ["acme"]
```

It is a default rather than a lock: an operator can still install from an
explicit source. Set `[plugins] allow_unsigned = false` beside it for the
harder version. See [run a marketplace](../how-to/run-a-marketplace.md).

## Environment variables

| Variable | What it does |
|---|---|
| `GODWINMIX_TOKEN` | the control token; overrides `[control] token` |
| `GODWINMIX_ADMIN_USER` | with `GODWINMIX_ADMIN_PASSWORD_FILE`, the first admin account, made when the mixer starts with no account at all. Ignored once any account exists |
| `GODWINMIX_ADMIN_PASSWORD_FILE` | a file whose first line is that admin's password. Deleted once read, when the mixer may delete it |
| `GODWINMIX_ACCOUNTS_FILE` | set by a station for each show it starts, so every show reads the station's accounts. Not for a person to set |
| `GODWINMIX_URL` | where `gmx ctl` and `godwinmix mcp` look for a mixer |
| `GST_DEBUG` | GStreamer's own logging, 1 to 9. Start at 3 |
| `GMX_BROWSER_SWITCHES` | extra Chromium switches for the sidecar |
| `GMX_SIDECAR_LOG` | where the sidecar writes its log |
| `GODWINMIX_HOME` | the folder every per user file lives under, listed below. Default `~/.godwinmix` |
| `GODWINMIX_PLUGINS_DIR` | where plugins are installed and read, when `[control] plugins_dir` does not say. Default `plugins` under `GODWINMIX_HOME` |
| `GMX_GITHUB_TOKEN` | a token for the GitHub API, so a CI runner installing plugins is not rate limited. `GITHUB_TOKEN` and `GH_TOKEN` are read too |
| `GMX_CODEC_CHANNEL` | where `gmx codec update` fetches from. Default is the project's own release channel |
| `GODWINMIX_FX_GL` | `on` runs shader transitions on the GPU through GStreamer GL on Windows, where they run the software way by default; `off` keeps GL out of the mixer on any platform. See [the fx reference](fx.md) |
| `GMX_NO_COSIGN` | set to anything to skip the cosign check even where cosign is installed. For testing the fallback path |

The `LIVEBOXMIX_` spellings of the first two are read for one release and warn.
See [upgrading from LiveboxMix](../how-to/upgrade-from-liveboxmix.md).

## Where per user files live

Everything that belongs to the person running the mixer rather than to one
config sits under one folder: `GODWINMIX_HOME` when it is set, `~/.godwinmix`
when it is not. The core, a station, every show a station starts and `gmx`
all work it out the same way, so setting it once moves all of these:

| Path under `GODWINMIX_HOME` | What is in it |
|---|---|
| `plugins/` | installed plugins, `<name>/<version>/`. `[control] plugins_dir` wins over it, then `GODWINMIX_PLUGINS_DIR` |
| `secrets/` | the secret store for plugin settings and the HLS viewer key |
| `bus/` | the frame bus registry, unless a station set `GODWINMIX_BUS_DIR` |
| `presets/` | presets saved with `gmx preset save` |
| `marketplaces.json`, `marketplaces/` | the marketplaces added, and their cached listings |
| `codecs.toml` | the codec catalogue `gmx codec update` installed |

A `plugins_dir` in the config that starts with `~/` is read against the
user's home folder, the way a shell would read it.

Two things are left where they are on purpose. A recording with no
`directory` goes to `Videos/GodwinMix` in the home folder, because that is
where a person looks for it. `gmx skill install` writes into each AI agent's
own folder (`~/.claude/skills` and the like), because that is where the agent
reads skills.

Logs, sockets and the governor's book are per config, not per user: they go
in `.godwinmix` beside the config file, or `GODWINMIX_RUNTIME_DIR`.
