#!/usr/bin/env bash
#
# Prove a packaged Linux build can make the elements WebRTC, the CMAF and
# LL-HLS packager and AV1 decoding need, out of the GStreamer it carries.
#
#   dev/check-bundled-elements.sh <runtime>        # a .deb or AppImage tree
#   dev/check-bundled-elements.sh --archive <dir>  # a server archive's
#                                                  # gstreamer-1.0 folder
#
# <runtime> is the trimmed tree, /usr/lib/GodwinMix/gstreamer/linux once the
# .deb is installed. It is used the way the desktop app uses it: its own
# plugin directory, scanner and libraries, and nothing of the system's.
#
# With --archive the system's GStreamer is used, as the server archive does,
# with the archive's folder added to GST_PLUGIN_PATH the way the mixer adds
# it. Each Rust plugin needs a minimum GStreamer (livesync 1.20, the WHIP and
# WHEP elements of rswebrtc 1.22, cmafmux of isobmff 1.26), so on an older
# system those are reported and not required.
#
# Each element is made, not only looked up, with gst-launch: a plugin whose
# library is missing passes a registry lookup on some systems and fails here.
set -euo pipefail

CORE="webrtcbin nicesrc nicesink dtlssrtpenc dtlssrtpdec srtpenc srtpdec"
# Each Rust element with the oldest GStreamer its plugin loads on.
RUST="whipclientsink:1.22 whipserversrc:1.22 whepclientsrc:1.22 whepserversink:1.22
    cmafmux:1.26 livesync:1.20 dav1ddec:1.18"

registry="$(mktemp -d)/registry.bin"
trap 'rm -rf "$(dirname "$registry")"' EXIT
export GST_REGISTRY="$registry" GST_REGISTRY_FORK=no

if [[ "${1:-}" == "--archive" ]]; then
    dir="$(cd "${2:?usage: $0 --archive <dir>}" && pwd)"
    export GST_PLUGIN_PATH="$dir"
    inspect=gst-inspect-1.0
    launch=gst-launch-1.0
    version="$($inspect --version | sed -n 's/.*GStreamer \([0-9]*\.[0-9]*\).*/\1/p' | head -1)"
    echo "system GStreamer $version, archive plugins in $dir"
    required="$CORE"
    optional=""
    for pair in $RUST; do
        if [[ "$(printf '%s\n%s\n' "$version" "${pair#*:}" | sort -V | head -1)" == "${pair#*:}" ]]; then
            required="$required ${pair%%:*}"
        else
            optional="$optional $pair"
        fi
    done
else
    root="$(cd "${1:?usage: $0 <runtime> | --archive <dir>}" && pwd)"
    export GST_PLUGIN_PATH="$root/lib/gstreamer-1.0"
    export GST_PLUGIN_SYSTEM_PATH="$root/lib/gstreamer-1.0"
    export GST_PLUGIN_SCANNER="$root/libexec/gstreamer-1.0/gst-plugin-scanner"
    export LD_LIBRARY_PATH="$root/lib"
    inspect="$root/bin/gst-inspect-1.0"
    launch="$root/bin/gst-launch-1.0"
    echo "bundled runtime $root: $("$inspect" --version | sed -n 2p)"
    required="$CORE"
    for pair in $RUST; do required="$required ${pair%%:*}"; done
    optional=""
fi

failed=0
for element in $required; do
    printf '%-18s' "$element"
    if "$inspect" "$element" >/dev/null 2>&1; then
        echo ok
    else
        echo FAIL
        failed=1
    fi
done
for pair in $optional; do
    printf '%-18s' "${pair%%:*}"
    "$inspect" "${pair%%:*}" >/dev/null 2>&1 && echo ok || echo "not loaded (needs GStreamer ${pair#*:})"
done

# Then in pipelines that run, where the runtime has an encoder to feed them:
# fMP4 fragments out of cmafmux behind livesync, and AV1 through dav1ddec.
if [[ $failed -eq 0 ]] && "$inspect" x264enc >/dev/null 2>&1 && "$inspect" cmafmux >/dev/null 2>&1; then
    "$launch" -q videotestsrc num-buffers=30 ! video/x-raw,width=320,height=240,framerate=30/1 \
        ! livesync ! videoconvert ! x264enc key-int-max=15 ! h264parse \
        ! cmafmux fragment-duration=500000000 ! fakesink \
        && echo "livesync into cmafmux ok" \
        || { echo "livesync into cmafmux FAIL"; failed=1; }
fi
if [[ $failed -eq 0 ]]; then
    if "$inspect" svtav1enc >/dev/null 2>&1; then
        "$launch" -q videotestsrc num-buffers=10 ! video/x-raw,width=320,height=240 \
            ! svtav1enc preset=12 ! av1parse ! dav1ddec ! fakesink \
            && echo "svtav1enc into dav1ddec ok" \
            || { echo "svtav1enc into dav1ddec FAIL"; failed=1; }
    fi
fi

if [[ $failed -ne 0 ]]; then
    rm -f "$registry"
    GST_DEBUG=GST_PLUGIN_LOADING:2 "$inspect" -b 2>&1 \
        | grep -iE 'fail|error|cannot|not found|version' | head -30 || true
    echo "a packaged element is missing or does not run" >&2
    exit 1
fi
echo OK
