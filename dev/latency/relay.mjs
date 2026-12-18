// Carry TCP from --listen to --to, byte for byte, Nagle off both ways. For
// measuring across the network from a machine whose firewall lets node in
// but not a fresh build of godwinmix: HTTP, HLS, WHEP signalling and the
// fast mode's WebSocket all pass. WebRTC's media does not; it goes straight
// to the station's UDP ports (see run.mjs for how ICE finds a way in).
//
//   node dev/latency/relay.mjs --listen 0.0.0.0:8791 --to 127.0.0.1:8790

import { createServer, connect } from "node:net";

const args = process.argv.slice(2);
const opt = (name, d) => (args.includes(name) ? args[args.indexOf(name) + 1] : d);
const [lh, lp] = opt("--listen", "0.0.0.0:8791").split(":");
const [th, tp] = opt("--to", "127.0.0.1:8790").split(":");
createServer((c) => {
  const up = connect(Number(tp), th);
  for (const s of [c, up]) {
    s.setNoDelay(true);
    s.on("error", () => { c.destroy(); up.destroy(); });
  }
  c.pipe(up);
  up.pipe(c);
}).listen(Number(lp), lh, () => console.log(`relaying ${lh}:${lp} to ${th}:${tp}`));
