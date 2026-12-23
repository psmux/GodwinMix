# Add a theme

A theme is one CSS file of custom properties. There is no build step, no
preprocessor and no JavaScript in it. Copy a file, change some colours, done.

If you only want to change some colours on one install, you do not need a
theme at all: paste your own stylesheet in Settings, as the next section shows.

## The themes there are

| Theme | File | What it is |
|---|---|---|
| Studio (default) | `ui/themes/premium.css` | near black surfaces with a cool tint, hairlines, Inter, one strong Take, glowing tally frames, picture cards for scenes |
| Classic dark | `ui/themes/dark.css` | the look before Studio: neutral greys, bordered buttons |
| Light, High contrast, Follow the system | `light.css`, `high-contrast.css`, `system.css` | as named |

Settings, Theme switches between them, and the choice is remembered per
device. A device that had chosen Light, High contrast or Follow the system
keeps it; one that never chose opens on Studio.

Studio is the one theme that carries structure as well as custom properties.
Every such rule is scoped to `:root[data-theme="premium"]`, so it does nothing
under any other theme. Its typeface, Inter, ships in `ui/fonts/` under the SIL
Open Font License (`ui/fonts/OFL.txt`); nothing is fetched from the internet.

## Four steps

1. Copy `ui/themes/dark.css` to `ui/themes/midnight.css`.
2. Change the values. Leave the property names alone.
3. Add one line to the list at the top of `ui/shell/theme.js`:

   ```js
   { id: "midnight", title: "Midnight", href: "themes/midnight.css" },
   ```

4. Add the file to the `ASSETS` table in `crates/godwinmix/src/ui.rs` so it
   ships in the binary.

Reload. It is in the theme picker under Settings, and the choice is remembered
per device.

While you are working, skip step 4 and point the core at your checkout instead:

```toml
[control]
ui_dir = "/home/you/GodwinMix/ui"
```

Files are then read from disk at request time, so a save and a reload is the
whole loop.

## Your own stylesheet, without touching code

Open Settings, stay on the Simple tab, and open **Your own stylesheet** under
the theme picker. Paste CSS into the box, or press **Load a file** to read a
`.css` file from this computer, then press **Apply**. It takes effect at once
on this page. **Reset** removes it and the theme is as it was.

The stylesheet is kept on the mixer, not in the browser, so every page of this
install gets it: another operator's laptop, the Tauri app, and the viewer
watch page at `/watch/`. Other pages that are already open pick it up the next
time they load. The mixer keeps it beside its config as
`godwinmix.style.css` (the config's own name with `.style.css`) and serves it
at `/custom.css`, which the page links straight after the chosen theme, so
anything in it wins over the theme.

A minimal example, a warm accent on the dark theme:

```css
:root {
  --accent: #e0a020;
  --select: #e0a020;
  --bg: #101418;
  --radius: 10px;
}
```

The rules:

* 64 KiB at most. A bigger one is refused with its size in the error.
* Setting it needs an admin token; reading it needs a read token.
* `</` is refused, because no CSS needs it.
* The page's content security policy still applies. A `url()` for a font or a
  picture works for the mixer's own files and `data:` addresses; a font from
  another site does not load.

The same from a terminal, or from an agent:

```sh
gmx ctl style set warm.css      # keep warm.css as the stylesheet
gmx ctl style get               # print what is kept
gmx ctl style reset             # remove it
gmx ctl rpc ui.style.set '{"css": ":root { --accent: #e0a020; }"}'
```

The methods are `ui.style.get` and `ui.style.set`, with the MCP tools
`get_ui_style` and `set_ui_style`. Their schemas are in
[protocol.md](../../protocol.md).

On the watch page the properties are `--watch-bg`, `--watch-fg`,
`--watch-accent`, `--watch-accent-fg` and `--watch-radius`, and a viewer
button is `.watch-link`, so one stylesheet can brand both:

```css
:root { --accent: #e0a020; --watch-accent: #e0a020; --watch-accent-fg: #000; }
```

## The properties that matter

`ui/themes/base.css` defines the complete set on `:root` and then uses nothing
else, so a theme that redefines three properties is valid and one that redefines
all of them is complete. These are the ones you will actually reach for.

| Property | What it paints |
|---|---|
| `--bg` | the page behind everything |
| `--panel`, `--panel2`, `--raise` | surfaces, back to front |
| `--line`, `--line-soft` | borders, loud and quiet |
| `--text`, `--dim`, `--faint` | text in three weights of attention |
| `--live` | what is going out, and nothing else |
| `--bad` | faults, deliberately duller than `--live` |
| `--ok`, `--warn` | green and amber |
| `--accent`, `--select`, `--select-fill` | focus, primary buttons, selection, the marquee |
| `--kind-camera`, `--kind-stream`, `--kind-file`, `--kind-page`, `--kind-graphic`, `--kind-other` | the default tile colour per kind |
| `--radius`, `--gap`, `--pad`, `--tile-w`, `--border` | geometry |
| `--anim`, `--anim-take` | motion. Both `0s` gives a still interface |

The full table, with the geometry and type properties, is in
`ui/themes/README.md`.

## The one rule

Red means going out. `--live` is spent on the tally, the on air tile's frame,
the ad pill and the top of a meter. If errors are also red, an operator glancing
across the room cannot tell a camera that failed from a camera that is live.
Faults use `--bad`, and `--bad` has to be visibly duller.

## Four themes ship

* `dark.css`, the default. Near black, so a lit studio picture is the brightest
  thing on the screen.
* `light.css`, for a bright room and for a projector.
* `high-contrast.css`, pure black behind white, thicker borders, every text pair
  above 7:1. It also changes `--border` and the kind colours, which is the
  example to copy if your theme needs more than a palette swap.
* `system.css`, which follows the operating system by redefining only the light
  palette inside `@media (prefers-color-scheme: light)`.

## A theme inside a preset

A theme is a product the same way a preset is, and the quickest way to ship one
is inside a preset. Put `theme.css` beside the manifest and name it:

```toml
[provides.preset]
theme = "calm"                     # the id, and what Settings shows
theme_css = "theme.css"            # the file, relative to the preset root
```

That is the whole of it. `gmx preset apply` writes the name into the `[ui]`
section, `core.info` carries it, and the page loads the stylesheet from
`/presets/<name>/theme.css`, which the core serves out of the preset it was
applied from. No rebuild, no entry in `ui/themes/`, and no line in
`shell/theme.js`.

Four of the six official presets do this: `calm` in `church` (warm, low
contrast between panels, for a screen seen from a few metres away), `daylight`
in `classroom` (a light room with a projector on), `neon` in `esports` and
`broadcast` in `broadcast`. Each is about twenty five lines of custom
properties. Copy one:

```sh
cp presets/church/theme.css presets/my-church/theme.css
```

A preset whose `theme` is not one of the four built in ones and which ships no
`theme_css` is refused by the loader, with the names it could have used. That is
deliberate: a preset that applies cleanly and then renders unstyled is worse
than one that will not apply.

The operator still wins. A preset chooses where somebody starts; the moment they
pick another theme in Settings, their choice is what loads. Applying a different
preset is a deliberate act and does move it.

See `ui/themes/CONTRIBUTING.md` for the paragraph version of that, and
[the presets reference](../reference/presets.md) for the rest of the manifest.
