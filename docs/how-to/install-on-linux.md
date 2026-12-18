# Install on Linux

Download the `.deb` (Debian and Ubuntu) or the `.AppImage` (any other
distribution) from the [latest release](https://github.com/psmux/GodwinMix/releases/latest). To build it yourself instead,
see [CONTRIBUTING.md](../../CONTRIBUTING.md).

From a source checkout, `cargo run --release -- --config
godwinmix.example.toml` is complete. The web page renderer and the first party
plugins set themselves up the first time a web page or a camera is added; see
[What the first run sets up by itself](../../CONTRIBUTING.md#what-the-first-run-sets-up-by-itself).
The renderer's build needs CMake and Ninja: `sudo apt install cmake
ninja-build`.

Three ways in, depending on what you are doing: the `.deb` on a desktop that
runs Debian or Ubuntu, the AppImage on anything else, and the plain binary or
the container on a server with no screen.

* [Which file to download](#which-file-to-download)
* [The .deb](#the-deb)
* [The AppImage](#the-appimage)
* [The server, with no desktop at all](#the-server-with-no-desktop-at-all)
* [Where your config and your logs live](#where-your-config-and-your-logs-live)
* [Pointing the app at a mixer on another machine](#pointing-the-app-at-a-mixer-on-another-machine)
* [When it does not start](#when-it-does-not-start)

## Which file to download

From the [releases page](https://github.com/psmux/GodwinMix/releases):

| File | For |
|---|---|
| `GodwinMix_<version>_amd64.deb` | Debian, Ubuntu and their derivatives on a PC |
| `GodwinMix_<version>_arm64.deb` | Raspberry Pi OS on a Pi 4 or 5, and Debian or Ubuntu on any arm64 board |
| `GodwinMix_<version>_amd64.AppImage` | Fedora, Arch, openSUSE, anything else on a PC |
| `GodwinMix_<version>_aarch64.AppImage` | the same on an arm64 machine |
| `godwinmix-<version>-x86_64-unknown-linux-gnu.tar.gz` | a server: the mixer and `gmx`, no desktop app |
| `godwinmix-<version>-aarch64-unknown-linux-gnu.tar.gz` | a Raspberry Pi or an arm64 server, no desktop app |
| `ghcr.io/psmux/godwinmix:<version>` | a container, which carries its own GStreamer |

### What it runs on

Every Linux file is built on Ubuntu 22.04, so it needs glibc 2.35 or later:

* Ubuntu 22.04 and later, Linux Mint 21 and later, Pop!_OS 22.04 and later
* Debian 12 and later, and Raspberry Pi OS bookworm and later
* Fedora 36 and later, and any rolling distribution

Any 64 bit x86 CPU will do, including ones from before 2013 with no AVX, such
as a Xeon X5670 or a Core 2. Every release is started under an emulated 2008
Nehalem before it is published, and CI fails one that needs a newer glibc or a
newer CPU than this. The server archive also needs the distribution's
GStreamer, 1.20 or later, which every system on that list has.

A GPU is optional. The bundled GStreamer carries the VA-API plugin for Intel
and AMD, NVIDIA's encoder plugin, and the V4L2 one for a Raspberry Pi's
encoder, and each comes on only when its hardware and driver are there. With
none of them, x264 encodes on the CPU.

Check what you downloaded against `SHA256SUMS` in the same release:

```sh
sha256sum -c SHA256SUMS --ignore-missing
```

Linux has no Gatekeeper and no SmartScreen, so nothing warns you and nothing
has to be clicked past. That cuts both ways: check the hash.

## The .deb

```sh
sudo apt install ./GodwinMix_0.2.0_amd64.deb
```

The `.deb` carries the same trimmed GStreamer as the other installers, and the
app uses that copy, so what you see matches the Windows and macOS builds. It
also depends on the distribution's GStreamer packages, which `apt` pulls in
with it:

```
libgstreamer1.0-0, libgstreamer-plugins-base1.0-0, gstreamer1.0-plugins-base,
gstreamer1.0-plugins-good, gstreamer1.0-plugins-bad, libgstrtspserver-1.0-0
```

and recommends `gstreamer1.0-libav`, which `apt` installs unless you pass
`--no-install-recommends`. It is a fallback only; see
[run-without-ffmpeg.md](run-without-ffmpeg.md).

Those serve `godwinmix` when you run it from a terminal rather than from the
app, as `godwinmix doctor` or an AI agent does. The package is about 435 MB
for that reason; dropping the bundled copy from the `.deb` is an open item.

What the package does carry is the camera, the screen, the microphone and
the ingest plugin, and the web page renderer under
`/usr/lib/GodwinMix/browser`, where the mixer looks for it. The plugins add
about 4 MB, and the app copies them into
`~/.local/share/mix.godwin.desktop/plugins` the first time it starts the
mixer. So a webcam is in the add source list from the first launch with
nothing to install and nothing to type.

Two packages `apt` will not install for you, worth adding by hand:

```sh
# hardware encode on Intel and AMD
sudo apt install gstreamer1.0-vaapi va-driver-all
# x264, which is GPL, and the AAC encoder
sudo apt install gstreamer1.0-plugins-ugly
```

Then check the machine before you point cameras at it:

```sh
godwinmix doctor
godwinmix --probe
```

`doctor` names anything missing and the package it comes from. `--probe`
prints which encoder it picked.

## The AppImage

```sh
chmod +x GodwinMix_0.2.0_amd64.AppImage
./GodwinMix_0.2.0_amd64.AppImage
```

The AppImage does carry its own GStreamer, trimmed to what the codec catalogue
and the pipelines name, which is why it is about 110 MB against the `.deb`'s
20. That is the point of an AppImage: one file, no package manager, the same
plugin set on every distribution.

Some distributions no longer ship the FUSE 2 library an AppImage needs. If you
get "dlopen(): error loading libfuse.so.2":

```sh
# Debian and Ubuntu
sudo apt install libfuse2
# Fedora
sudo dnf install fuse-libs
```

Or extract it and run it from the directory, which needs no FUSE at all:

```sh
./GodwinMix_0.2.0_amd64.AppImage --appimage-extract
./squashfs-root/AppRun
```

Hardware encode is the one thing an AppImage cannot bring with it: VA-API talks
to the kernel driver through a `.so` that has to match your graphics stack, so
the AppImage uses the one on the machine. Install `va-driver-all` (Debian) or
`libva-intel-driver` / `mesa-va-drivers` (Fedora) and `godwinmix --probe` will
find it.

## The server, with no desktop at all

This is the path most installations take, and the desktop app is not part of
it. Full instructions are in
[Run it on a headless server](headless-server.md); the short version:

```sh
sudo apt install gstreamer1.0-plugins-base gstreamer1.0-plugins-good \
  gstreamer1.0-plugins-bad gstreamer1.0-libav gstreamer1.0-tools \
  gstreamer1.0-nice ca-certificates
tar xzf godwinmix-0.2.0-x86_64-unknown-linux-gnu.tar.gz
cd godwinmix-0.2.0-x86_64-unknown-linux-gnu
./godwinmix          # writes godwinmix.toml here on the first run
# stop it, put a token in godwinmix.toml, then start it again
```

`gstreamer1.0-nice` is what WebRTC (the WHEP output, phone cameras, guests)
connects with, and the WHIP and WHEP elements read the system's
`ca-certificates` when they are created. No distribution packages the GStreamer plugins written in Rust,
so the archive carries the ones the mixer uses in a `gstreamer-1.0` folder
beside the binary: the WHIP and WHEP elements, `cmafmux` for LL-HLS,
`livesync` and `dav1ddec`. Keep that folder next to `godwinmix` and the mixer
finds it. Each needs a recent enough GStreamer from the distribution:
`livesync` and `dav1ddec` load on 1.20 (Ubuntu 22.04), the WHIP and WHEP
elements on 1.22 (Debian 12) and later, and `cmafmux` on 1.26 (Debian 13) and
later. The .deb and the AppImage carry GStreamer 1.28 with all of them.

The archive also carries `deploy/systemd/godwinmix.service` for running it as a
service. Or skip all of it and use the container, which has its GStreamer
inside:

```sh
docker run -d --name godwinmix -p 127.0.0.1:8080:8080 \
  -e GODWINMIX_TOKEN=change-me ghcr.io/psmux/godwinmix:latest
```

A desktop app on your laptop then connects to it over the network. See
[pointing the app at a mixer on another machine](#pointing-the-app-at-a-mixer-on-another-machine).

## Where your config and your logs live

For the desktop app:

| What | Where |
|---|---|
| `godwinmix.toml`, your config | `~/.local/share/mix.godwin.desktop` |
| `core-token`, the token the local mixer is started with | the same folder |
| `gstreamer-registry.bin`, GStreamer's plugin cache | the same folder |
| `mixer.log` and `mixer.log.1` | `~/.local/share/mix.godwin.desktop/logs` |

**Open config folder** and **Open logs folder** in the app's menu go straight
there.

For a mixer you started yourself, the config is wherever you pointed `--config`
and the log is whatever you redirected stderr to. Under systemd it is
`journalctl -u godwinmix`.

The AppImage's `--headless-check` proves the bundled runtime is the one being
loaded, the same way the Windows and macOS builds do:

```sh
./squashfs-root/AppRun --headless-check
```

## Pointing the app at a mixer on another machine

1. Open the app. If it is already connected to the mixer on this computer,
   choose **Connect** from the menu.
2. Pick **Another machine**.
3. Give it an address: `studio.local:8080`, or a full
   `https://mix.example.org` if it is behind a reverse proxy.
4. Give it the token that mixer's config sets.

The app never starts and never stops a mixer it did not start. Quitting leaves
a remote mixer exactly as it found it.

## When it does not start

**The `.deb` installs and the app opens on a blank window.** The webview comes
from WebKitGTK, which the `.deb` depends on but which some minimal desktops do
not pull in fully. `sudo apt install libwebkit2gtk-4.1-0`. On a machine with
no GPU driver, `WEBKIT_DISABLE_COMPOSITING_MODE=1` before the app is the usual
fix.

**"The mixer did not answer within 25 seconds".** The first launch builds
GStreamer's plugin registry. Try again; the second start uses the cache. If it
happens every time, delete `gstreamer-registry.bin` from the config folder and
read `mixer.log`.

**No camera in the list.** `ls /dev/video*`. If the devices are there but not
readable, your user is not in the `video` group:
`sudo usermod -aG video $USER`, then log out and back in.

**No audio.** GodwinMix uses PulseAudio or PipeWire through `pulsesrc`, and
falls back to `alsasrc`. `gst-device-monitor-1.0 Audio` lists what GStreamer
can see, which is the list the mixer sees too.

**Hardware encode is not picked.** `godwinmix --probe` says what it chose and
why. `vainfo` says whether VA-API works at all on this machine; if that fails,
the mixer is right to use the software encoder.

**Wayland and screen capture.** `ximagesrc` only works under X11. On Wayland
the screen capture path goes through PipeWire and the desktop portal, which
asks you which window to share the first time.

**Something else.** `godwinmix doctor`, or the log. Then
[Debug a show](debug-a-show.md).

## See also

* [Run it on a headless server](headless-server.md)
* [Run it on a Raspberry Pi](run-on-a-raspberry-pi.md)
* [The desktop app](desktop-app.md)
* [Cross platform differences](../explanation/cross-platform.md), what is gated where and why
* [Install on Windows](install-on-windows.md), [Install on macOS](install-on-macos.md)
