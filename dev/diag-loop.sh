#!/usr/bin/env bash
# Temporary: loop the tests that failed on the Windows runner, alone and side
# by side, and print what each failure said. Removed before merge.
set -u
lib=$(ls -t target/ci/deps/godwinmix_core-*.exe | head -1)
echo "lib $lib"; ls -la target/ci/deps/*.exe | head; which gst-inspect-1.0 || true
replay=$(ls -t target/ci/deps/replay-*.exe | head -1)
rtsp="mixer::tests::replug::an_rtsp_camera_comes_back_from_a_pulled_cable_and_stays_on_time"
mosaic="multiview::tests::a_subscriber_builds_the_mosaic_and_leaving_takes_it_away"
play="playback::an_event_plays_its_own_frames_at_full_and_half_speed_and_changes_angle"
mkdir -p diag; pass=0; fail=0
one() { # name exe filter
  if "$2" "$3" --exact --nocapture >"diag/$1.log" 2>&1 && grep -q "1 passed" "diag/$1.log"; then
    echo "$1 ok"; return 0
  fi
  echo "$1 FAILED"; grep -E "panicked|restart|ahead each|assert|left:|right:|mosaic|frames" "diag/$1.log" | cut -c1-400 | tail -n 25
  tail -n 8 "diag/$1.log" | cut -c1-300
  return 1
}
for round in $(seq 1 12); do
  one "rtsp-$round" "$lib" "$rtsp" & a=$!
  one "mosaic-$round" "$lib" "$mosaic" & b=$!
  one "play-$round" "$replay" "$play" & c=$!
  one "rtsp-b-$round" "$lib" "$rtsp" & d=$!
  for p in $a $b $c $d; do if wait $p; then pass=$((pass+1)); else fail=$((fail+1)); fi; done
done
echo "passed $pass, failed $fail"
