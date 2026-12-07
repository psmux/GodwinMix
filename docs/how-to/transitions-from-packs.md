# Use transitions and effects from packs

Light leaks, bokeh, glitches, film burns, stingers, luma wipes and shader
transitions: the kind of pack people buy or download for Premiere, After
Effects, Resolve or OBS. This page gets one from a download folder onto the
programme, from the page, from the command line and from an AI agent.

What each file becomes and why is in
[the fx reference](../reference/fx.md).

## What you need

A mixer, and the pack's files: clips (WebM, MOV, MP4), still pictures for a
luma wipe, or `.glsl` shaders. The mixer reads a `.zip` as it is. Eight
starter items ship with it, so you can try everything below before you have a
pack: `light-leak`, `bokeh`, `glitch`, `film-burn`, `iris`, `ripple`,
`glitch-slice` and `motion-blur`.

If a pack only has project files for an editor (a MOGRT, an `.aep`, a
Resolve `.drfx`), render the transition out of that editor first, as ProRes
4444 or WebM with alpha for a stinger and as anything for a light leak.

## From the page

Studio mode puts the take bar between preview and programme. Under Take and
Cut is the transition the next take uses.

1. Press it. A list opens with every transition, the built in ones and then,
   under **From packs**, every imported one, each moving in a small preview
   over a blue scene that becomes an orange one.
2. Press **Import**, or drop the files or the zip onto the list. The mixer
   looks at each file, decides what it is and where it covers the picture,
   and adds it. A file it cannot use is listed with the reason.
3. Press **Use** on one. The control under Take now names it, and Take uses
   it. Once it has been taken with a few times it joins the three quick picks.
4. Press **Default** to use it whenever a take names no transition, or
   **For** a scene to use it whenever that scene is taken. Cut is still a cut.

Effects are behind one **Effects** button on the take bar, with how many there
are. It opens the list; each plays over whatever is on air and goes when its
clip ends. Alt+1 to Alt+9 play the first nine without opening it. On a Mac
whose Option key types a symbol, give them other keys in the shortcuts list.

On a phone both lists fill the bottom of the screen, two previews to a row,
and every button is big enough for a thumb.

The Graphics gallery lists every transition and effect too, as those kinds,
with its still and its loop. Dropping a light leak or a `.glsl` shader on the
gallery imports it the same way.

## From the command line

```bash
gmx ctl rpc fx.import '{"path": "C:/Users/me/Downloads/light-leaks.zip"}'
gmx ctl rpc fx.list '{"role": "transition"}'
gmx ctl rpc program.take '{"scene": "wide", "transition": "light-leaks-04"}'
gmx ctl rpc fx.fire '{"name": "bokeh"}'
```

`fx.import` answers with what it made and, under `skipped`, any file it did
not take and why. This is the test pack in
`crates/godwinmix-core/tests/fixtures/fx-pack.zip`, a film burn and a wipe with
a licence beside them, with `dir` and the trace left out:

```json
{"imported": [
  {"name": "pack-burn", "title": "Pack Burn", "kind": "overlay", "blend": "screen",
   "file": "pack-burn.webm", "duration_ms": 1500, "cut_at_measured_ms": 766,
   "coverage": 1.0, "transition": true, "effect": true, "origin": "library",
   "licence": "CC0 1.0 Universal: a test pack for GodwinMix, no rights reserved.",
   "source": "Pack_Burn.webm", "preview": "/api/v1/fx/pack-burn/preview.jpg"},
  {"name": "pack-wipe", "title": "pack wipe", "kind": "matte", "blend": "normal",
   "file": "pack-wipe.png", "duration_ms": 1000, "softness": 0.1,
   "transition": true, "effect": false, "origin": "library",
   "licence": "CC0 1.0 Universal: a test pack for GodwinMix, no rights reserved.",
   "source": "pack-wipe.png", "preview": "/api/v1/fx/pack-wipe/preview.jpg"}]}
```

The film burn was found to be light on black, so Screen, and its cut is the
middle of the frames where it covers the picture. The wipe is a grey ramp, so
a matte. Both took the pack's licence with them.

A big pack answers with a `task_id` instead, because decoding twenty clips
takes longer than a call may hold you; `task.get` has the same answer when it
is done.

## From an AI agent

The tools are behind `search_tools`, so ask for them in words: "transition
effect light leak". Then:

```
import_fx {"path": "/home/me/Downloads/glitch-pack.zip"}
list_fx {"role": "effect"}
fire_fx {"name": "glitch"}
take {"scene": "Interview", "transition": "light-leak"}
assign_transition {"scene": "Interview", "transition": "light-leak"}
preview_fx {"name": "iris"}
```

`list_fx` says of each item whether `take` can use it (`transition`) and
whether `fire_fx` can play it (`effect`), so a small model does not have to
guess. A wrong name is answered with the names there are.

## When the cut shows

A stinger or a light leak cuts the scenes underneath at the frame where it
covers the most. If the old scene flashes before the cover, or the new one
shows too early, move the cut:

```bash
gmx ctl rpc fx.set '{"name": "light-leaks-04", "cut_at_ms": 1300}'
```

`"cut_at_ms": 0` puts back the frame the import measured. For one take only,
pass it in the take: `{"type": "light-leaks-04", "params": {"cut_at_ms": 1300}}`.

When `coverage` is under about 0.9 the clip never quite covers the picture,
and `fx.list` says so in its `note`. Such a clip is better fired as an effect
over a cut, or given `blend: add`, which covers more than Screen.

## When a light leak looks wrong

* It darkens the picture: it was imported as a stinger. Set `blend` to
  `screen`, or import again with `{"kind": "overlay"}`.
* Its black shows as a box: same cause, same fix.
* It is too strong as an effect: fire it with `{"opacity": 0.6}`.

## Make a motion blur of your own

`motion-blur` smears the old scene and slides it out to the right while the
new one comes in sharp behind it. It is written to be copied. Its file has
two lines that set it:

```glsl
uniform float angle; // = 0.0
uniform float strength; // = 0.6
```

`angle` is the way the old scene leaves, in degrees: 0 right, 90 up, 180
left, 270 down. `strength` is the length of the smear, from 0 (none) to 1 (a
third of the picture). To make one that leaves upwards with a longer smear:

1. Copy `graphics/starters/motion-blur/motion-blur.glsl` from the repository,
   or from the `motion-blur` folder in the mixer's fx library, to a file
   named `motion-blur-up.glsl`.
2. Change the two lines to `// = 90.0` and `// = 0.9`.
3. Import it: `gmx ctl rpc fx.import '{"path": "C:/Users/me/motion-blur-up.glsl"}'`.
4. Take with it: `gmx ctl rpc program.take '{"source": "cam-2", "transition": "motion-blur-up"}'`.

Keep the name starting with `motion-blur-`. That is what tells a machine
with no GPU (and Windows, which runs every shader that way) to draw it with
the motion blur's software version, which reads your two numbers from the
file. Under any other name the GPU draws it as written and a machine without
one dissolves.

The shader is also a starting point for something else entirely: the rest
of the file is a plain gl-transitions function, `getFromColor` for the old
scene, `getToColor` for the new, `progress` from 0 to 1.

## On a machine with no GPU

Clips and mattes always run on the CPU, and cost what the table in the
reference says. A shader runs on the GPU when GStreamer GL works there; on a
Raspberry Pi or a server with no display it runs its software version if it
has one (the three shipped shaders do) and as a dissolve if it does not.
`fx.list` says which in `runs`.

Windows runs shaders that way too, GPU or not, because the Intel GL driver
took the show down beside the hardware video decoder. To try the GPU on a
Windows machine anyway, start the mixer with `GODWINMIX_FX_GL=on` in its
environment and watch the log; if the show is ever started again with an
access violation, take the switch back out.

## See also

* [the fx reference](../reference/fx.md): formats, the folder, every method
* [change scene with a transition](transitions.md): the built in ones
* [transitions](../reference/transitions.md): how a transition lands on the frame
