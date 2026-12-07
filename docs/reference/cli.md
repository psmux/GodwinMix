# The command line

## Starting the mixer

`godwinmix` with no subcommand is the mixer. The flags a deployment reaches for:

| Flag | Environment | What it does |
|---|---|---|
| `--config <path>` | `GODWINMIX_CONFIG` | the config file, `godwinmix.toml` by default. When it is not there a first run config is written at that path and the mixer starts on it; see [first run](../how-to/first-run.md) |
| `--bind <addr>` | | the control address, over the config's `[control] bind` |
| `--supervised` | `GODWINMIX_SUPERVISED` (`1`, `true`, `yes` or `on`) | something starts this mixer again when it exits. Only then does `core.restart` exit, and `core.info` answers `restart: {possible: true, how: "supervised"}`. The systemd unit, the compose file and the desktop app set it. Off by default, because a restart that never comes back is worse than none |
| `--example-config` | | print the first run config and exit |
| `--rehearsal` | | refuse `output.add` and accept only rehearsal tokens |
| | `GODWINMIX_ICE_TCP` (`0`, `off` or `false`) | stop WebRTC viewers' and guests' connections from listening on a TCP port on every network address (ICE-TCP). On by default, so someone on a network that blocks UDP can still connect. The core's own WebRTC tests turn it off, because on one machine those listeners only ask Windows to allow each test program through the firewall |

A mixer leaving because of `core.restart` exits with status 75. The desktop app
starts its mixer again on that status and on no other, so its Quit stays a quit.


The daemon is headless and controlled entirely over HTTP. `godwinmix ctl` is a
thin client for that same API, so scripting it does not mean assembling JSON by
hand. Point it elsewhere with `--url` or `GODWINMIX_URL`, and pass `--token`
when the mixer has one. `gmx` is the same binary under a shorter name, so
`gmx ctl status` and `godwinmix ctl status` are one command.

Every request has a deadline of sixty seconds, so a core that has stopped answering is an error rather than a command that never returns. `GODWINMIX_HTTP_TIMEOUT_SECS` raises or lowers it.

```sh
godwinmix ctl status
godwinmix ctl take cam2                 # or: take   (with no id, cuts to black)
godwinmix ctl take --scene "wide" --transition fade --duration 400
godwinmix ctl take --scene "half-time" --transition stinger --clip stinger.mp4
godwinmix ctl take --scene "wide" --transition wipe --direction up --easing ease-out
godwinmix ctl take --scene "wide" --transition dip --colour white --duration 800
godwinmix ctl source add hls1 https://host/stream.m3u8 --name "Roof camera"
godwinmix ctl source add strap "text:Ada Lovelace" --param size=44
godwinmix ctl source set strap --param text="Grace Hopper"   # on air, no rebuild
godwinmix ctl source remove hls1
godwinmix ctl source backup set cam1 wide --after 3 --transition fade   # wide stands in when cam1 drops
godwinmix ctl source backup return cam1                                 # cam1 back on air now
godwinmix ctl output add youtube rtmp://a.rtmp.youtube.com/live2/KEY --policy cdn
godwinmix ctl output list
godwinmix ctl ad /srv/ads/spot.mp4 --return-to cam1
godwinmix ctl media
godwinmix ctl golive https://example.com/event/42 --rtmp rtmp://a.rtmp.youtube.com/live2/KEY --superimpose auto
```

`--param key=value` gives a source's kind a param, and repeats. A value that
reads as JSON is taken as JSON (`size=44`, `shadow=true`, `items=["A","B"]`);
anything else is a string. `source set` sends only the params it names; a text
or a ticker takes them in place, and any other kind is built again with them.

`golive` is `POST /api/golive`: the page becomes a web source, the destination
is added if given, and the mixer takes the page to programme by itself once it
is live. It is the call a customer's backend makes behind a "Go Live" button.

`godwinmix mcp` is the same client dressed as an MCP server over stdio, for a
model rather than a shell:

```sh
godwinmix mcp --url http://127.0.0.1:8080 --token TOKEN
```

`--http <addr>` serves the same tools over the Streamable HTTP transport
instead of stdio: `POST /mcp` for calls, `GET /mcp` for the server initiated
messages, which is where `notifications/gmx/agent.state` arrives.

```sh
gmx mcp --http 127.0.0.1:8765 --url http://127.0.0.1:8080
```

### `gmx agent cost`

What an agent pays to look at this mixer. Three tables: the size of
`agent.state` at 2, 6 and 16 sources against its budget, the MCP hot tool list
per profile against the committed baseline in `bench/agent-cost.json`, and one
snapshot at 320, 640 and 1280 wide with the tokens a vision model charges for
it. The tool list needs no mixer; the snapshots need a running one.

```sh
gmx agent cost
gmx agent cost --json
gmx agent cost --write-baseline     # move the CI baseline, on purpose
```

A test fails the build when the hot list grows by more than five percent
against that baseline, because a tool list is charged for on every call.

### `gmx skill install`

Drops `godwinmix-operate`, `godwinmix-develop` and `godwinmix-design` where an
AI coding tool reads them.

```sh
gmx skill install --for claude            # or opencode, pi, codex, gemini
gmx skill install --for codex --print     # show what it would write
gmx skill install --for claude --project  # into ./.claude/skills rather than ~
gmx skill list --for gemini               # the skills and where they would go
```

`--transition` takes `cut`, `fade`, `move`, `stinger`, `wipe`, `slide`,
`push`, `zoom`, `zoom-out`, `dip`, `box`, a name the scene collection knows, or
a transition plugin's name; `--duration` is milliseconds and defaults to 300;
`--clip` is a stinger's; `--direction` (`left`, `right`, `up`, `down`) is a
wipe's, a slide's or a push's; `--colour` (`black`, `white` or `#rrggbb`) is a
dip's; `--easing` (`linear`, `ease-in`, `ease-out`, `ease-in-out`) is every
built in one's. See [transitions](transitions.md).

`godwinmix-operate` is for running a show: the state document, the take, the
safety rules that will refuse it, what a look costs. `godwinmix-develop` is
for building on it: the manifest, the contract and the test loop.
`godwinmix-design` is for graphics: the template pack, writing an SVG template,
safe areas, placing and looking at a graphic.

`--for opencode` writes to `~/.config/opencode/skills` (`.opencode/skills`
with `--project`); `--for pi` writes to `.agents/skills`, which pi and other
tools that follow that convention read.

### `gmx agent setup` and `gmx agent tools`

Sets an AI agent tool up to use this mixer: its MCP config gets one entry,
`godwinmix`, that runs this executable as `godwinmix mcp`, and its skills
folder gets the three skills. Every other entry in the file is kept, and a
changed file is copied aside as `<file>.before-godwinmix` first. The same as
the Set up button in Help > Connect an AI agent (`agent.setup`); see
[agent setup](agent-setup.md) for every path on every system.

```sh
gmx agent tools                               # which tools are on this machine
gmx agent setup claude --dry-run              # what it would write, writing nothing
gmx agent setup opencode                      # for this user
gmx agent setup pi --project .                # for the project in this folder
gmx agent setup cursor --url http://studio-pc:8080 --token T   # a mixer elsewhere
gmx agent setup other                         # prints the entry for any MCP client
```

Tools: `claude`, `opencode`, `pi`, `codex`, `gemini`, `cursor`, `vscode`,
`other`. With `--url` the entry carries `GODWINMIX_URL` (and
`GODWINMIX_TOKEN` with `--token`); without them the agent finds the desktop
app's mixer on the same machine by itself.

### `gmx tool`

Runs one MCP tool by name, with its arguments as a JSON object or `@file`:
the same tool table `godwinmix mcp` serves, for an agent with a shell and no
MCP, and for trying a tool by hand. A refusal prints and exits 1, and nothing
but the answer is printed, so an agent reading the shell's output reads the
answer.

```sh
gmx tool list
gmx tool search_tools '{"query": "lower third"}'
gmx tool call_tool '{"name": "list_scenes", "arguments": {}}'
gmx tool add_source '{"id": "lower", "uri": "template:news-lower-third"}'
```

The single quotes are for bash, zsh and Git Bash, which is what pi and Claude
Code use on Windows too. In PowerShell 7.3 or newer the same line works; in
Windows PowerShell 5.1 or `cmd`, put the JSON in a file and pass `@file.json`.

### `gmx ctl upload`

Puts a file in the media library and prints its name there:

```sh
gmx ctl upload backdrop.png
gmx ctl upload card.svg --name our-card.svg
```

### Which mixer a command talks to

`--url` and `--token`, else `GODWINMIX_URL` and `GODWINMIX_TOKEN`, else the
desktop app's own mixer on this machine (its address and token are read from
the app's data folder), else `http://127.0.0.1:8080`.

### Graphic templates and any method

```sh
gmx ctl template list                          # the pack and the library's templates, with fields
gmx ctl template get news-lower-third --out strap.svg
gmx ctl template save ours-lower-third strap.svg [--replace]
gmx ctl template fields strap                  # what each field of a running graphic shows
gmx ctl source set strap --param fields.title="Engine Research"
gmx ctl rpc scene.item.add @item.json          # any method, params as JSON or @file
```

### The UI's stylesheet and viewer links

```sh
gmx ctl style set warm.css                     # the web UI's own CSS, after the theme
gmx ctl style get                              # print it
gmx ctl style reset                            # remove it
gmx ctl link list sunday-service               # a channel's viewer page buttons
gmx ctl link add sunday-service "Give online" https://example.org/give [--hidden] [--over]
gmx ctl link show|hide|remove sunday-service give-online
```

See [Add a theme](../how-to/add-a-theme.md) and
[Put buttons on a channel's viewer page](../how-to/add-viewer-links.md).

`--param` takes a dotted name, so `fields.title` changes that one field and
leaves the rest. See [graphic templates](graphic-templates.md).

`gmx ctl rpc` sends a method to the route the mixer's own method table gives
it. What the method acts on can be named the way its params name it, so
`{"scene": "wide"}` works for a `scene.*` method as well as `{"id": "wide"}`.
A name that is not a method is refused before anything is sent, with the
methods nearest to it, the same verb on another noun first. The first line of
that refusal is below; the same list follows it as JSON.

```
$ gmx ctl rpc scene.take '{"id": "wide"}'
Error: there is no method 'scene.take'. Nearest: program.take, scene.add, scene.get, scene.list, scene.remove, scene.apply_graphic, scene.apply_layout, scene.create_from. Call core.api for the whole list.
$ gmx ctl rpc program.take '{"scene": "wide"}'
```

Requests answer with the mixer's own reason for refusing rather than a bare
status code:

```
$ godwinmix ctl source add cam1 rtmp://host/live/x
Error: 400 Bad Request: source cam1 already exists
```

Nothing here needs the desktop app; it is only a window onto the same API.

### Token

Set `[control] token = "..."` in the config, or `GODWINMIX_TOKEN` in the
environment, and every `/api/*` route and `/ws` demand
`Authorization: Bearer <token>`. A GET, which is what a WebSocket upgrade is,
may send `?token=<token>` instead, because a browser cannot put a header on a
socket. Missing or wrong is a 401 with a one line JSON body. With no token
configured nothing changes and the port is open, as it always was.

The UI at `/` asks for the token once when it meets a 401 and keeps it in the
browser's localStorage. `ctl` takes `--token` or reads `GODWINMIX_TOKEN`:

```sh
GODWINMIX_TOKEN=change-me godwinmix ctl status
curl -H 'Authorization: Bearer change-me' http://mixer:8080/api/status
```

### Go live in one call

`POST /api/golive` is the "Go Live" button: a customer's page asks their
backend, the backend makes one request, and the page is on air as soon as it
renders. It adds the URL as a web source (id from the host unless `id` is
given; a source that already shows that URL is reused), adds an output for
`rtmp` unless one already sends there, and takes the source to programme the
moment it is live, waiting up to a minute before it gives up with a log line.
The reply is an immediate 202.

```sh
godwinmix ctl golive https://example.com/live-game --rtmp rtmp://a.rtmp.youtube.com/live2/KEY
curl -X POST localhost:8080/api/golive -H 'content-type: application/json' \
  -H 'Authorization: Bearer change-me' \
  -d '{"url": "https://example.com/live-game", "rtmp": "rtmp://a.rtmp.youtube.com/live2/KEY"}'
# {"source":"example-com","output":"a-rtmp-youtube-com","state":"connecting"}
```

`superimpose` defaults to `"auto"` here, the opposite of `/api/sources`,
because the caller is a machine and the saving is a CPU core. Pass `"off"`
to render the whole page in the browser.


## Accounts

`godwinmix --config <file> users ...` manages the usernames and passwords
people sign in with, on the file beside that config, whether or not the
mixer is running. Passwords come from `--password-stdin` or
`--password-file <path>`, never from the command line.

```sh
printf '%s\n' "$PASSWORD" | godwinmix --config /etc/godwinmix/godwinmix.toml users add sam --role admin --password-stdin
godwinmix --config /etc/godwinmix/godwinmix.toml users list --json
godwinmix --config /etc/godwinmix/godwinmix.toml users sessions revoke sam
```

`list`, `add`, `passwd`, `role`, `disable`, `enable`, `remove`, `sessions
list` and `sessions revoke`. The full table, and `GODWINMIX_ADMIN_USER` for an
unattended install, are in
[Sign in with a username and password](../how-to/sign-in-with-a-username-and-password.md).

## Many shows

`gmx shows` is for a machine running many shows at once, such as one per
channel of a headend. Like `ctl` it is a thin client of the station's `show.*`
methods, so the page, an agent over MCP and this command see the same thing.
`--url`, `--token` and their environment variables work as they do for `ctl`.

| Command | What it does |
|---|---|
| `gmx shows list` | every show: state, what is on air, what it sends, CPU and memory |
| `gmx shows add --from feeds.csv --dry-run` | price the whole list with `show.add_many`, add nothing |
| `gmx shows add --from feeds.csv` | add a show per feed, in one call; `-` reads standard input |
| `gmx shows add --from feeds.csv --compositing on` | the same, each show a whole mixer rather than a straight copy |
| `gmx shows stats` | one line per show, worst first: health, input kbps, fps, size, codecs, continuity errors, outputs sending, alarms with their age |
| `gmx shows stats --watch --interval 2` | the same table, drawn again in place until Ctrl-C |
| `gmx shows stats --ids bbc-one,bbc-two` | only those shows |
| `gmx shows set bbc-one --compositing on` | give one show scenes and a programme encode; `off` takes it back. It waits for the switch's task, up to half a minute, and prints the show with the `switch` report |
| `gmx shows set bbc-one --name "BBC One HD" --input udp://@239.1.1.9:5000` | rename it, or give it another input |

The feeds list is a CSV whose first line names its columns, or one address
per line:

```text
name,input,program,outputs,format
BBC One,udp://@239.1.1.1:5000,101,srt://10.0.0.9:9001,copy
BBC Two,udp://@239.1.1.2:5000,102,udp://10.0.0.9:6002;srt://10.0.0.9:9002,youtube-720p30
```

`program` picks one programme of a multi programme MPEG-TS feed and may be
left empty. `outputs` (or `output`) takes several addresses separated by
spaces or semicolons. `format` is `copy`, which sends the input's own bytes
and is the default, or a rendition preset id from `rendition.presets`, which
re-encodes every output of that row. Other columns are ignored, so the list
`gmx-scale feeds` writes is read as it is. Without a header a line is
`name,input,program,outputs,format` in that order, and a line holding only an
address gets a name made from it (`udp://@239.1.1.7:5000` is `239-1-1-7-5000`).
A line the command cannot read is refused with its line number before
anything is sent.

Each row becomes a show without compositing unless `--compositing on` is
given. The dry run answers how many would be added, each refusal by the line
it came from, and the cost against the governor. Shows that fit are added
whole; one that does not is named and the rest go ahead.

Three copies on a station whose inputs nothing is sending to yet:

```text
$ gmx shows add --from feeds.csv --dry-run
would add 3 of 3 shows
cost 0.0 cores, 0 MiB, 0 kbps out, fits on this machine
nothing was changed. Run it again without --dry-run to add them.
$ gmx shows add --from feeds.csv
added 3 of 3 shows
cost 0.0 cores, 0 MiB, 0 kbps out, fits on this machine
$ gmx shows list
SHOW                   KIND    STATE     ON AIR              OUT KBPS    CPU  MEMORY
main                   mix     running   -                          0     1%  157MiB
bbc-one                direct  running   -                          0     0%    0MiB
bbc-two                direct  running   -                          0     0%    0MiB
itv                    direct  running   -                          0     0%    0MiB
$ gmx shows stats
4 shows: 1 ok, 0 warning, 3 alarm, 0 off
SHOW                   HEALTH  IN KBPS   FPS      SIZE CODECS         CC OUTPUTS OUT KBPS  ALARMS
bbc-one                alarm         -     -         - -/-             -     0/1        0  no-input 0s
bbc-two                alarm         -     -         - -/-             -     0/1        0  no-input 0s
itv                    alarm         -     -         - -/-             -     0/1        0  no-input 0s
main                   ok            -     -         - -/-             -     0/0        0
```

A copy costs the governor nothing, so the cost line reads zero until a row
asks for a format. `KIND` is `direct` for a show without compositing and
`mix` for one with it. `OUTPUTS` is how many of a show's outputs are live out
of how many it has.

## Plugins

`gmx plugin new` and `gmx plugin test` need no running mixer. Everything else
is a thin client of the `plugin.*` methods, which is the same contract the web
UI and an agent use.

| Command | Does |
|---|---|
| `gmx plugin new <name> --kind source --lang rust\|python\|node\|go\|shell\|wasm` | write a plugin from a template, with every placeholder filled in |
| `gmx plugin new <name> --lang wasm` | a tier W plugin: a WebAssembly component, sandboxed, no media. `--kind` defaults to `service` there, and a media kind is refused |
| `gmx plugin test <dir> [--quick] [--offline]` | run the conformance harness; `--quick` skips the two slow checks, `--offline` replays a transcript with no core |
| `gmx plugin add <source>` | install, while live, from any of the seven source forms below |
| `gmx plugin search [<term>] [--json]` | find a plugin in the marketplaces this mixer knows |
| `gmx plugin update <name> [<source>]` | fetch a newer build, prove it starts, and roll back if it does not |
| `gmx plugin reload <name>` | read the directory again and swap the running instances one at a time |
| `gmx plugin remove <name>` | uninstall, unwinding every registration |
| `gmx plugin enable\|disable <name>` | turn one on or off without uninstalling it |
| `gmx plugin list [--json]` | every plugin, with what each instance costs |
| `gmx plugin describe <name> [--json]` | manifest, settings schemas and skill descriptions |
| `gmx plugin stats [--json]` | per instance cpu, memory, latency, dropped buffers and restarts |
| `gmx plugin bisect --check "<command>"` | binary search the enabled plugins for the one that breaks a check |

`--url` and `--token` take the mixer's address and credential, or the
`GODWINMIX_URL` and `GODWINMIX_TOKEN` environment variables.

### Where a plugin comes from

`<source>` in `add` and `update` is one of these. The signature and the `api`
level are checked before anything is copied, and what was checked shows in the
`TRUST` column of `gmx plugin list`.

| Form | Example | Notes |
|---|---|---|
| a marketplace name | `ndi` | resolved through the marketplaces this mixer knows, highest tier first |
| a GitHub release | `psmux/gmx-ndi`, `psmux/gmx-ndi@1.2.0` | the asset whose name carries this platform's triple, and the `.sigstore.json` beside it |
| a git repository | `https://host/x/y.git`, `...git#v2` | cloned and built here with the manifest's `[build]` command |
| a crate | `cargo:gmx-ndi`, `cargo:gmx-ndi@0.3.1` | the published source, then `cargo install` |
| an npm package | `npm:@x/gmx-chat` | `npm pack`, then `npm install --omit=dev` after it lands |
| a PyPI package | `pypi:gmx-director` | the source distribution, then a virtual environment |
| a container image | `oci:ghcr.io/x/y:1.0` | recognised and refused, with the next step |
| a directory | `./my-plugin` | development, and always `custom, unreviewed` |

## Marketplaces

A marketplace is a repository with `godwinmix-marketplace.json` (or
`index.json`) at its root, listing plugins and where each comes from. These
commands need no running mixer: the list belongs to the machine, beside the
config file, and the core reads it when it installs.

| Command | Does |
|---|---|
| `gmx marketplace add <owner/repo\|url\|path>` | fetch a marketplace, check it, and cache it |
| `gmx marketplace list [--json]` | every marketplace this machine knows, and how many plugins each lists |
| `gmx marketplace remove <name>` | forget one; plugins installed from it stay installed |
| `gmx marketplace refresh` | fetch every added marketplace again |

`[marketplaces] only = ["acme"]` in the config pins which of them a name may be
resolved through.

See [install a plugin](../how-to/install-a-plugin.md),
[test a plugin](../how-to/test-a-plugin.md),
[publish a plugin](../how-to/publish-a-plugin.md) and
[run a marketplace](../how-to/run-a-marketplace.md).

## Surfaces

A surface is a whole UI: a plugin whose manifest says `kind = "surface"` and
names the command to start and the protocol level it speaks. `gmx ui` finds one
and starts it against the mixer you are already talking to.

| Command | Does |
|---|---|
| `gmx ui` or `gmx ui list [--json]` | every surface this machine can start, with where its command was found or every place it was looked for |
| `gmx ui <name>` | start it, with `GODWINMIX_URL` and `GODWINMIX_TOKEN` in its environment and stdio inherited |
| `gmx ui <name> -- <args>` | everything after `--` goes to the surface untouched |

```sh
gmx ui tui                        # the terminal UI
gmx ui tui -- --multiview --fps 8 # with its own flags
```

A surface may not be called `list`, because `gmx ui list` is the listing.
`gmx ui` carries the surface's exit code out, so a script can act on it.

The command is looked for inside the plugin directory, then beside the `gmx`
binary, then on `PATH`. A surface whose protocol level is above the core's is
refused with both numbers.

`gmx preset apply` writes the preset's chosen surface into the runtime store,
and `gmx ui list` marks it with a star.

See [surfaces](surfaces.md).

## The session log

The session log is every command, every event and every supervisor decision in
one JSONL file. `godwinmix --info` prints the path. These three commands are
what turn it from a file into an artefact; the format is in
[the session log reference](session-log.md).

| Command | Does |
|---|---|
| `gmx session show <file>` | the log as a timeline a person reads |
| `gmx session show <file> --from 20:13 --to 20:16` | only that range; a prefix of the time of day is enough |
| `gmx session show <file> --all` | including the records the timeline folds away |
| `gmx session replay <file> --against test-core` | re-issue the commands at their recorded timing against a core built in this process, and compare what changed |
| `gmx session replay <file> --against test-core --source-fixture cam1.mkv` | with one media file standing in for every source |
| `gmx session replay <file> --against test-core --fast` | as fast as it will go, rather than at the recorded timing |
| `gmx session replay <file> --against test-core --write-expectations` | print the deltas it produced, as an `expect_changes.json` |
| `gmx session replay <file> --with-plugin ./my-plugin` | install a plugin into the test core first. Run it twice, with and without, and the difference is what the plugin does |
| `gmx session diff <a> <b>` | what changed between two runs |

`replay` and `diff` exit non zero when a state delta differs, which is what
makes a recorded session a regression test. `--against test-core` is the only
thing there is to replay against: replaying against a live mixer would mean
re-taking somebody's programme.

Sources are replaced with deterministic doubles, so a session recorded in a
church hall runs on a laptop with no network. `output.*`, `plugin.add`,
`media.upload` and `core.shutdown` are skipped and the report says why.

See [turn a bug into a test](../how-to/turn-a-bug-into-a-test.md) for the loop
this sits in, and `tests/sessions/README.md` for the corpus that runs in
`cargo test`.

## Chaos

Break something on purpose, to see that the programme survives it. Both
subcommands need the `admin` scope, and a core that is not in rehearsal refuses
them unless `--i-am-sure` is given.

| Command | Does |
|---|---|
| `gmx chaos kill <instance>` | SIGKILL a plugin's process, the way a segfault would |
| `gmx chaos stall <instance> --secs 12` | SIGSTOP it for a while, then resume: a camera unplugged rather than a plugin crashed |

The supervisor should cover either with the freeze frame and rebuild, and the
programme's frame interval should never exceed 34 ms while it does. That is
what the harness's kill check measures automatically; these commands are for
reproducing it against a real mixer.

Stalling needs `SIGSTOP`, so it is Linux and macOS only. Killing works
everywhere.

## Presets

A preset is a name for a working setup: the plugins it needs, a configuration, a
UI layout, a theme and the scenes. One command puts the whole of it on a
machine.

```sh
gmx preset list                          # every preset this machine can apply
gmx preset show church                   # what it is, and what applying it would do
gmx preset show church --readme          # the page written for the person using it
gmx preset diff church                   # only what would change in this config
gmx preset apply church --dry-run        # the whole plan, writing nothing
gmx preset apply church                  # do it
gmx preset apply ./my-church --force     # from a directory, preset values winning
gmx preset save my-church                # turn this machine back into a preset
```

Every one takes `--config` to name a config other than `godwinmix.toml`, and
`--json` to print the same object the `preset.*` methods return.

`apply` writes three files and nothing else: `godwinmix.toml`,
`godwinmix.scenes.json` and a `[ui]` section in `godwinmix.runtime.toml`. Your
own values win over the preset's unless `--force`; sources and outputs are
appended by id and never duplicated, so applying the same preset twice changes
nothing the second time. `--keep-sources` appends neither. It exits non zero
only on a real error: a plugin that is not installed is named and the rest is
applied.

`save` takes the control token, the `[[tokens]]` table and the tail of every
RTMP and SRT output URL out before it writes. Read the result before you publish
it anyway.

[The presets reference](presets.md) is every manifest key and the merge rules.

## Custom builds

```sh
gmx build --preset church --name "AcmeMix" --icon acme.png
```

Assembles a directory holding the core binary, the preset whole, a generated
config, the theme, a branded `tauri.conf.json` fragment and a README saying how
CI turns it into installers. It refuses to bundle a codec entry whose licence is
copyleft and names the ones it left out. See
[Make a custom build](../how-to/custom-build.md).
