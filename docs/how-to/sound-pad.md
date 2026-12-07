# Fire sound effects from a pad

A sound pad is a grid of buttons for short sounds: applause, a sting, a
door bell, a laugh. Press one and it plays once into the programme mix.
Several can sound over each other, and Stop all cuts every one. You bring
your own files: wav, mp3, ogg, flac or m4a, up to two minutes each.

Nothing is in the programme's pipeline while no pad is playing. A file is
read once into memory when it is imported or first fired, and each press
adds one small source to the audio mixer for as long as it sounds. The
methods are in [the sound pad reference](../reference/sound-pad.md).

## From the page

The pad sits in the Audio panel, under the bus desk.

1. Press **Import** and pick a sound file. It goes up to the media library
   and becomes a pad labelled with the file's name.
2. Press the pad. It lights while it plays.
3. Press the small button in a pad's corner (or right click the pad) to
   change its label, its gain in dB, the bus it plays into and its key.
   Pick **Programme** to play it into the programme mix.
4. A key is a letter or a function key. The keys the page already uses
   (the digits, Space, `f`, F2, F10) are refused. Press it anywhere on the page,
   outside a text box, to fire the pad.
5. **Stop all** cuts every pad that is sounding.

## From the command line

`gmx ctl sfx` takes the shapes a person types. Point it at your mixer with
`--url` or `GODWINMIX_URL`, and add `--token` when it has one.

```sh
gmx ctl sfx import C:/Users/me/Music/applause.wav --label Applause --gain-db -6
gmx ctl sfx import C:/Users/me/Music/sting.mp3
gmx ctl sfx list
gmx ctl sfx play applause
gmx ctl sfx stop
```

Every method also goes through `gmx ctl rpc`. Importing two files and
asking for the list answered this on a test mixer, with the trace left out:

```sh
gmx ctl rpc sfx.import '{"path": "C:/Users/me/Music/tone.wav", "label": "Tone", "gain_db": -6}'
gmx ctl rpc sfx.import '{"path": "C:/Users/me/Music/sting.mp3", "hotkey": "F5"}'
gmx ctl rpc sfx.list
```

```json
{"formats": ["wav", "mp3", "ogg", "flac", "m4a"],
 "pads": [{"duration_ms": 2499, "file": "tone.wav", "gain_db": -6.0, "label": "Tone", "name": "tone"},
          {"duration_ms": 1541, "file": "sting.mp3", "gain_db": 0.0, "hotkey": "F5", "label": "sting", "name": "sting"}],
 "playing": []}
```

Fire a pad, louder or quieter than its own gain for this one play, or into a
bus for this play:

```sh
gmx ctl rpc sfx.play '{"name": "sting"}'
gmx ctl rpc sfx.play '{"name": "sting", "gain_db": -20}'
gmx ctl rpc sfx.play '{"name": "sting", "bus": "monitor"}'
```

Each play answers its own id, the pad's name and a count:

```json
{"duration_ms": 1541, "id": "sting-2", "pad": "sting"}
```

Stop one play by that id, every play of a pad by its name, or everything:

```sh
gmx ctl rpc sfx.stop '{"id": "sting-2"}'
gmx ctl rpc sfx.stop '{"name": "sting"}'
gmx ctl rpc sfx.stop
```

## From an AI agent

The tools are behind `search_tools`; ask for "sound pad". Then:

```
list_sound_pads {}
import_sound_pad {"path": "/home/me/sounds/laugh.ogg", "label": "Laugh"}
play_sound_pad {"name": "laugh"}
stop_sound_pad {}
```

## Send a pad to one bus

A pad with a `bus` plays into that bus and not the programme, which is how a
cue for the floor manager's earpiece or a sound for a stage monitor stays off
air. The bus has to exist: add it first with `audio.bus.add` (see
[mix audio with buses](mix-audio-with-buses.md)).

```sh
gmx ctl rpc sfx.set '{"name": "sting", "bus": "monitor"}'
gmx ctl rpc sfx.set '{"name": "sting", "bus": ""}'
```

The second line puts it back on the programme.

## Where the pads are kept

In `sfx/` in the mixer's library folder, beside the fx and LUT libraries:
each file under the pad's name and `pads.toml` listing them. They stay with
the install, so a restart or an update keeps them. `sfx.remove` deletes a
pad and its file.

## Your own processing on a pad

A pad plays its file as it is, at its gain. To shape the whole programme,
reverb or compression for example, put a sound filter on the programme: see
[sound filters](../reference/sound-filters.md).
