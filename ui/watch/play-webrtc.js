// WebRTC (WHEP) on the page's <video>, tuned for the smallest delay the
// browser allows: no jitter buffer target, no playout delay, NACK and
// keyframe requests left on (the browser offers both for video).

/** Wait for ICE gathering to finish, or `ms`, whichever comes first. */
function gathered(pc, ms) {
  if (pc.iceGatheringState === "complete") return Promise.resolve();
  return new Promise((ok) => {
    const t = setTimeout(ok, ms);
    pc.addEventListener("icegatheringstatechange", () => {
      if (pc.iceGatheringState === "complete") {
        clearTimeout(t);
        ok();
      }
    });
  });
}

/** Hold every receiver to the least delay it supports. */
export function tighten(receivers) {
  if (new URLSearchParams(location.search).get("tight") === "0") return;
  for (const r of receivers) {
    if ("jitterBufferTarget" in r) r.jitterBufferTarget = 0;
    if ("playoutDelayHint" in r) r.playoutDelayHint = 0;
  }
}

/** The delay from the stats: the server's clock against the sender's
 * report when the browser gives it, else what the receiver holds back. */
export function delayFrom(stats, nowServerMs) {
  let video = null;
  let rtt = 0;
  stats.forEach((s) => {
    if (s.type === "inbound-rtp" && s.kind === "video") video = s;
    if (s.type === "candidate-pair" && s.nominated && s.currentRoundTripTime) rtt = s.currentRoundTripTime;
  });
  if (!video) return NaN;
  if (video.estimatedPlayoutTimestamp) {
    const d = (nowServerMs + 2208988800000 - video.estimatedPlayoutTimestamp) / 1000;
    if (d > 0 && d < 30) return d;
  }
  const held = video.jitterBufferEmittedCount ? video.jitterBufferDelay / video.jitterBufferEmittedCount : 0;
  const decode = video.framesDecoded ? (video.totalDecodeTime || 0) / video.framesDecoded : 0;
  return held + decode + rtt / 2;
}

/** Play the WHEP endpoint `url`. Answers { stop, behind }. */
export async function playWebrtc(video, url, { offset, fail }) {
  if (!window.RTCPeerConnection) throw new Error("this browser has no WebRTC");
  const pc = new RTCPeerConnection({ bundlePolicy: "max-bundle" });
  pc.addTransceiver("video", { direction: "recvonly" });
  pc.addTransceiver("audio", { direction: "recvonly" });
  const stream = new MediaStream();
  pc.ontrack = (e) => {
    stream.addTrack(e.track);
    tighten(pc.getReceivers());
    // A new stream each time: the answer names no stream, and a <video>
    // given a stream before its video track arrived may never show it.
    video.srcObject = new MediaStream(stream.getTracks());
    video.play().catch(() => {});
  };
  let location = "";
  let failed = false;
  const giveUp = (why) => {
    if (failed) return;
    failed = true;
    fail(why);
  };
  pc.onconnectionstatechange = () => {
    if (pc.connectionState === "failed") giveUp("the connection failed: ICE found no path");
    if (pc.connectionState === "disconnected") setTimeout(() => pc.connectionState === "disconnected" && giveUp("the connection dropped"), 4000);
  };
  await pc.setLocalDescription(await pc.createOffer());
  await gathered(pc, 2000);
  const res = await fetch(url, { method: "POST", headers: { "Content-Type": "application/sdp" }, body: pc.localDescription.sdp });
  if (!res.ok) {
    pc.close();
    let why = `the server said ${res.status}`;
    try {
      why = (await res.json()).error?.message || why;
    } catch {
      /* not JSON */
    }
    throw new Error(why);
  }
  location = res.headers.get("Location") || "";
  await pc.setRemoteDescription({ type: "answer", sdp: await res.text() });
  tighten(pc.getReceivers());
  video.hidden = false;
  let last = NaN;
  const poll = setInterval(async () => {
    try {
      last = delayFrom(await pc.getStats(), Date.now() + offset());
    } catch {
      /* closed */
    }
  }, 1000);
  const firstFrame = setTimeout(() => {
    if (!video.videoWidth) giveUp("no picture arrived in 10 s");
  }, 10000);
  const stop = () => {
    clearInterval(poll);
    clearTimeout(firstFrame);
    failed = true;
    pc.close();
    video.srcObject = null;
    if (location) fetch(new URL(location, url).href + new URL(url).search, { method: "DELETE" }).catch(() => {});
  };
  return { stop, behind: () => last, pc };
}
