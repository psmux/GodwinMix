# Lifecycle: ingest display, first run and lazy media

How the changes in this round meet each role over the life of a mixer: an
encoder at any frame rate, advertised ingest addresses, configured channel
names, the first input placed by itself, the banner about things left
running, and `[runtime] lazy_media`.

Roles: the person who installs and configures the machine (owner), an
administrator of the mixer (admin), an operator at the desk, and a viewer of
a watch link. Support is whoever the owner asks for help, reading the same
pages and logs.

| Moment | Owner and admin | Operator | Viewer |
|---|---|---|---|
| Arriving | Writes `[ingest] advertise_*`, `[ingest.channel_names]`, `[ui] show_ingest_ports`, `[scenes] auto_add_first_input` and `[runtime] lazy_media` once in the config; `docs/reference/configuration.md` says what each does. With `lazy_media` the idle mixer costs its control port, channels and ingest listener only | Opens the studio for the first time: no "Still receiving from before" banner unless something really was left running. The channel carries the configured name and the address encoders really use, with no internal port shown | Nothing changes |
| Coming back | Restarts keep a channel renamed with `channel.set`; a new name in the config wins at the next start | A stream that was already coming in at the last visit and kept on is still announced by the banner, as before | Nothing changes |
| Joining others | A second admin sees the same names and addresses; nothing is stored per browser except the banner's "last seen" time | Each browser keeps its own "last seen" time, so the first visit from a new browser does not raise the receiving banner | Nothing changes |
| Everyday use | Measures with `dev/lazy-media.sh`; `dev/ingest-rates.sh` and `dev/studio-first-run.sh` check the rest end to end | Points an encoder at 23.976, 24, 25, 29.97, 30, 50, 59.94 or 60 fps and gets the picture. A fresh studio with auto add on shows the first encoder in the first scene. With lazy media the first picture takes about a second and a half from the encoder starting | Watches as before; with lazy media a watch link keeps the show awake only while it is fed by a live stream or a studio client |
| Changing things | Edits the config and restarts; renames from the studio still work. Turning `lazy_media` off starts the show at boot as before | Places, removes and renames inputs as usual; once anything is placed, auto add does nothing more | Nothing changes |
| Things going wrong | An input that will not negotiate is logged with the GStreamer detail; the alert names the source by its name. A show stopped by lazy media is started again by the next stream or client; a show stopped from the shows panel stays stopped | If the show is asleep when a page opens, the page connects and the show starts; the first calls wait for it rather than failing | A watch link with nothing live shows what it showed before |
| Leaving | Removing the keys from the config returns every default. With lazy media, the show stops `lazy_media_linger_seconds` after the last stream and client go | Closing the studio lets a lazy show sleep after the linger | Nothing changes |

What is not covered: a channel renamed with `channel.set` while its stream is
live keeps the old name on its input until the stream next starts. Lazy media
keeps a show up while it has anything going out (a stream or a recording),
whether or not anyone is connected.
