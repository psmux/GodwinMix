# Sound pad

Short audio files fired once into the programme mix or an audio bus. How to
use it is in [fire sound effects from a pad](../how-to/sound-pad.md).

## Methods

| Method | Scope | MCP tool | What it does |
|---|---|---|---|
| `sfx.list` | read | `list_sound_pads` | Every pad, and the plays sounding now. |
| `sfx.import` | operate | `import_sound_pad` | Copy a file into the pads folder as a pad, or give a pad of that name a new file. |
| `sfx.set` | operate | `set_sound_pad` | Change a pad's label, gain, bus or hotkey. Only what is named moves. |
| `sfx.remove` | operate | `remove_sound_pad` | Stop every play of a pad, then delete it and its file. |
| `sfx.play` | operate | `play_sound_pad` | Play a pad once. Answers the play's id. |
| `sfx.stop` | operate | `stop_sound_pad` | Stop one play by `id`, every play of a pad by `name`, or with neither every play. |

Each is also at `POST /api/v1/sfx/<verb>` (`/api/v1/sfx/play` and so on). The
tools are in the `search` profile. The schemas are in `protocol.md`.

## A pad

| Field | Type | Meaning |
|---|---|---|
| `name` | slug | What a call names it by. Made from the label or the file name when `sfx.import` is given none. |
| `label` | string | What the button says. |
| `file` | string | The copy in the pads folder, `<name>.<ext>`. |
| `gain_db` | number | -60 to 12. 0 plays the file as it is. |
| `bus` | slug | The audio bus it plays into. Absent, the programme mix. |
| `hotkey` | string | A `KeyboardEvent.key` name the web page fires it with: `F5`, `a`, `1`. The core only keeps it. |
| `duration_ms` | integer | How long it plays, measured when it was imported. |

`sfx.import` takes `path` (a path on the mixer's machine, or a name in the
media library) and any of `name`, `label`, `gain_db`, `bus`, `hotkey`.
`sfx.set` takes `name` and any of `label`, `gain_db`, `bus`, `hotkey`; an
empty `bus` or `hotkey` clears it. `sfx.play` takes `name` and, for this play
only, `gain_db` and `bus`.

## Files

wav, mp3, ogg, flac and m4a, by extension. A file is read on import to check
it is sound, so a file nothing can decode is refused there and not at the
first press. Anything past two minutes is cut: a pad is a one shot, and an
audio file source is the tool for a music bed.

The pads live in `sfx/` in the library folder, with `pads.toml`:

```toml
[[pad]]
name = "applause"
label = "Applause"
file = "applause.wav"
gain_db = -6.0
hotkey = "F5"
duration_ms = 4210
```

## What is built

Nothing, until a pad is played. A file is decoded once, on a worker thread
and in a small pipeline of its own, into the programme's own sample format
(S16LE, interleaved, at the canvas rate and channel count), and kept in
memory until its file changes or the pad is removed. A play is one `appsrc`
named `sfx-<id>` on a request pad of `amix`, or of the bus's mixer, with the
pad's gain as that pad's `volume`. Its buffers are stamped from the
programme's running time at the press, so it starts at once and never
waits on the programme.

The play is taken out once its length and the mixer's one second of
latency have passed, or at once by `sfx.stop`. While no pad is playing the
programme is exactly what it was before the sound pad existed.

## Errors

| When | Code | `data` |
|---|---|---|
| the file is not one of the five types, or cannot be decoded | `-32602` | `list`, `formats` |
| no pad of that name | `-32602` | `list`, `formats` |
| `gain_db` outside -60 to 12 | `-32602` | `list`, `formats` |
| the pad's bus is not built, or the programme is not running yet | `-32001` | `list` |
