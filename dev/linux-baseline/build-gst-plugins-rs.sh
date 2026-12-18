#!/usr/bin/env bash
#
# Build the GStreamer plugins written in Rust that the app needs, and dav1d,
# into the GStreamer prefix of the Linux baseline image
# (dev/linux-baseline/Dockerfile), after build-gstreamer.sh has made it.
#
#   build-gst-plugins-rs.sh /opt/gst
#
# Ubuntu and Debian do not package gst-plugins-rs, so before this the Linux
# packages had no cmafmux (the CMAF and LL-HLS packager), no livesync, no WHIP
# or WHEP plugin elements and no dav1ddec. The official Windows and macOS
# runtimes carry all of them.
#
# Built here:
#   * dav1d 1.5.5, shared, for dav1ddec. 22.04 has 0.9.2 and the dav1d crate
#     needs 1.0 or later. Its assembly picks AVX2 and AVX-512 at run time, so
#     it still loads on a baseline x86-64 CPU.
#   * gst-plugins-rs at the tag that matches the GStreamer release in the
#     prefix, one plugin per cargo run, so each asks for the oldest GStreamer
#     its own code needs and no more (cargo unifies features within a run):
#       rswebrtc     (needs GStreamer 1.22) whipclientsink, whipserversrc, whepclientsrc and
#                    whepserversink. Only the WHIP and WHEP signallers, with
#                    rustls on ring: no AWS, LiveKit, Janus or web server.
#       rswebrtchttp whipsink and whepsrc, the older pair the WHIP plugin
#                    falls back to.
#       isobmff      cmafmux, isofmp4mux and the rest of the MP4 muxers
#                    (the fmp4 plugin of older releases). Needs 1.26.
#       livesync     livesync.
#       dav1d        dav1ddec.
#
# The plugins land in <prefix>/lib/gstreamer-1.0 beside the C ones, where
# dev/gst_trim.py finds them for the .deb and the AppImage. The release
# workflow also copies them into the server archives.

set -euo pipefail

PREFIX="${1:?usage: build-gst-plugins-rs.sh <prefix>}"
# The gst-plugins-rs tag made for the GStreamer release in the prefix, and the
# commit it names, so a moved tag cannot change what is built.
RS_TAG=gstreamer-1.28.10
RS_COMMIT=d0857091eee3c8f8628e2769bee753c23b66f62c
DAV1D=1.5.5
DAV1D_SHA=ca96b1d0ba3f01f55de7231d775892b64994ba061aaeeaaa4f662a390b3abf9e
JOBS="$(nproc)"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

export PKG_CONFIG_PATH="$PREFIX/lib/pkgconfig"
export LD_LIBRARY_PATH="$PREFIX/lib"
export PATH="$PREFIX/bin:$PATH"

# --- dav1d ---------------------------------------------------------------------

curl -fsSL --retry 5 --retry-all-errors -o "$WORK/dav1d.tar.xz" \
    "https://downloads.videolan.org/pub/videolan/dav1d/$DAV1D/dav1d-$DAV1D.tar.xz"
echo "$DAV1D_SHA  $WORK/dav1d.tar.xz" | sha256sum -c --quiet - \
    || { echo "dav1d-$DAV1D.tar.xz does not match its pinned SHA-256" >&2; exit 1; }
tar -xf "$WORK/dav1d.tar.xz" -C "$WORK"
meson setup "$WORK/dav1d-$DAV1D/_build" "$WORK/dav1d-$DAV1D" --prefix="$PREFIX" --libdir=lib \
    --buildtype=release -Denable_tools=false -Denable_tests=false -Denable_examples=false
meson compile -C "$WORK/dav1d-$DAV1D/_build" -j "$JOBS"
meson install -C "$WORK/dav1d-$DAV1D/_build"

# --- gst-plugins-rs --------------------------------------------------------------

git clone --quiet --depth 1 --branch "$RS_TAG" \
    https://gitlab.freedesktop.org/gstreamer/gst-plugins-rs.git "$WORK/rs"
got="$(git -C "$WORK/rs" rev-parse HEAD)"
[[ "$got" == "$RS_COMMIT" ]] || { echo "$RS_TAG is $got, expected $RS_COMMIT" >&2; exit 1; }

# No debug information: the workspace asks for it, and it is stripped anyway.
export CARGO_PROFILE_RELEASE_DEBUG=false
export CARGO_TARGET_DIR="$WORK/target"
export CARGO_BUILD_JOBS="$JOBS"
build() {
    echo "--- cargo build $*" >&2
    (cd "$WORK/rs" && cargo build --release --locked "$@")
}
build -p gst-plugin-webrtc --no-default-features --features whip,whep,rustls-ring
build -p gst-plugin-webrtchttp
build -p gst-plugin-isobmff
build -p gst-plugin-livesync
build -p gst-plugin-dav1d

for name in rswebrtc rswebrtchttp isobmff livesync dav1d; do
    so="$CARGO_TARGET_DIR/release/libgst$name.so"
    [[ -f "$so" ]] || { echo "the build made no $so" >&2; exit 1; }
    install -m 0755 "$so" "$PREFIX/lib/gstreamer-1.0/"
    strip --strip-unneeded "$PREFIX/lib/gstreamer-1.0/libgst$name.so"
    printf '%-22s %s\n' "libgst$name.so" "$(du -h "$PREFIX/lib/gstreamer-1.0/libgst$name.so" | cut -f1)"
done
rm -rf "${CARGO_HOME:-$HOME/.cargo}/registry/cache" "${CARGO_HOME:-$HOME/.cargo}/git/db"

# --- prove each loads out of the prefix ---------------------------------------

export GST_REGISTRY="$WORK/registry.bin" GST_PLUGIN_SYSTEM_PATH="$PREFIX/lib/gstreamer-1.0"
failed=0
for element in whipclientsink whipserversrc whepclientsrc whepserversink whipsink whepsrc \
        cmafmux isofmp4mux livesync dav1ddec; do
    if "$PREFIX/bin/gst-inspect-1.0" "$element" >/dev/null 2>&1; then
        echo "$element ok"
    else
        echo "$element FAILED to load" >&2
        failed=1
    fi
done
if [[ $failed -ne 0 ]]; then
    rm -f "$GST_REGISTRY"
    GST_DEBUG=GST_PLUGIN_LOADING:2 "$PREFIX/bin/gst-inspect-1.0" -b 2>&1 | grep -iE 'rs|isobmff|livesync|dav1d' | head -20 >&2 || true
    exit 1
fi
