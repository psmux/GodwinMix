// HLS and LL-HLS on the page's <video>, through the browser's own player
// where it has one (Safari) and hls.js elsewhere.
//
// LL-HLS asks hls.js to sit a few parts behind the live edge and to speed
// up a little to get back there; plain HLS keeps hls.js's three segments.

let loading = null;
function loadHls() {
  if (window.Hls) return Promise.resolve(window.Hls);
  loading ||= new Promise((ok, fail) => {
    const s = document.createElement("script");
    s.src = "../vendor/hls.light.min.js";
    s.onload = () => (window.Hls ? ok(window.Hls) : fail(new Error("the player did not load")));
    s.onerror = () => fail(new Error("the player did not load"));
    document.head.append(s);
  });
  return loading;
}

/** hls.js settings for a way and the link's part length. */
export function hlsConfig(low, partMs) {
  if (!low) return { lowLatencyMode: false, backBufferLength: 30 };
  const part = Math.max(100, partMs || 333) / 1000;
  // Three parts, and never under 0.45 s: at 0.3 s one late part over a LAN
  // stalled playback and left it two seconds behind for most of a minute.
  const sync = Math.round(Math.max(0.45, part * 3) * 1000) / 1000;
  return {
    lowLatencyMode: true,
    liveSyncDuration: sync,
    liveMaxLatencyDuration: sync + 1.5,
    maxLiveSyncPlaybackRate: 1.3,
    backBufferLength: 4,
    maxBufferLength: 4,
  };
}

/** Play `src`. Answers { stop, behind }; `fail(why)` once if it cannot. */
export async function playHls(video, src, { low, partMs, offset, fail }) {
  video.hidden = false;
  if (video.canPlayType("application/vnd.apple.mpegurl") && !window.MediaSource) {
    video.src = src;
    video.play().catch(() => {});
    const behind = () => {
      const start = video.getStartDate && video.getStartDate();
      const t = start && start.getTime();
      return t ? (Date.now() + offset() - t - video.currentTime * 1000) / 1000 : NaN;
    };
    return { stop: () => video.removeAttribute("src"), behind };
  }
  const Hls = await loadHls();
  if (!Hls.isSupported()) throw new Error("this browser has no Media Source");
  const hls = new Hls(hlsConfig(low, partMs));
  let fatal = 0;
  hls.on(Hls.Events.ERROR, (_, d) => {
    if (!d.fatal) return;
    if (d.type === Hls.ErrorTypes.MEDIA_ERROR && fatal++ < 2) return hls.recoverMediaError();
    if (d.type === Hls.ErrorTypes.NETWORK_ERROR && fatal++ < 3) return setTimeout(() => hls.startLoad(), 1000);
    fail(d.details || "the stream stopped");
  });
  hls.loadSource(src);
  hls.attachMedia(video);
  video.play().catch(() => {});
  const behind = () => {
    const when = hls.playingDate;
    if (when) return (Date.now() + offset() - when.getTime()) / 1000;
    return Number.isFinite(hls.latency) ? hls.latency : NaN;
  };
  return { stop: () => hls.destroy(), behind };
}
