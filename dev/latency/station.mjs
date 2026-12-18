// Stand up a station for the delivery latency benchmark: a channel with a
// watch link offering every way, the ingest plugin listening for RTMP, and
// the clock source publishing into it. Prints one JSON line with the watch
// page's address and keeps running until Ctrl+C, or until a file named stop
// appears in its folder.
//
//   node dev/latency/station.mjs [--bind 0.0.0.0] [--port 8790] [--profile debug]
//        [--server "hls://?segment_ms=1000&part_ms=200"] [--ui-from-disk] [--keyint 30] [--size 1280x720]
//
// Everything it writes goes under $AMESH_SCRATCH, or the system's temp folder.

import { spawn, execFileSync } from "node:child_process";
import { cpSync, createWriteStream, existsSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { createServer } from "node:net";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const args = process.argv.slice(2);
const opt = (name, d) => (args.includes(name) ? args[args.indexOf(name) + 1] : d);
const REPO = resolve(import.meta.dirname, "../..");
const EXE = process.platform === "win32" ? ".exe" : "";
const profile = opt("--profile", "debug");
const bin = join(REPO, "target", profile, `godwinmix${EXE}`);
const port = Number(opt("--port", "8790"));
const bind = opt("--bind", "127.0.0.1");
const server = opt("--server", "hls://?segment_ms=1000&part_ms=200");
const dir = join(process.env.AMESH_SCRATCH || tmpdir(), `gmx-latency-${port}`);

const free = () => new Promise((ok) => { const s = createServer().listen(0, "127.0.0.1", () => { const p = s.address().port; s.close(() => ok(p)); }); });

async function rpc(url) {
  const ws = new WebSocket(url);
  await new Promise((ok, no) => { ws.onopen = ok; ws.onerror = no; });
  let id = 0;
  const waiting = new Map();
  ws.onmessage = (e) => { const m = JSON.parse(e.data); if (waiting.has(m.id)) { waiting.get(m.id)(m); waiting.delete(m.id); } };
  return {
    call: (method, params) => new Promise((ok) => { id += 1; waiting.set(id, ok); ws.send(JSON.stringify({ jsonrpc: "2.0", id, method, params })); }),
    close: () => ws.close(),
  };
}

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

rmSync(dir, { recursive: true, force: true });
mkdirSync(join(dir, "plugins"), { recursive: true });
const rtmp = await free();
let config = execFileSync(bin, ["--example-config"]).toString();
config = config.replace('bind = "0.0.0.0:8080"', `bind = "${bind}:${port}"`).replace('# ui_dir = "/opt/godwinmix/ui"', args.includes("--ui-from-disk") ? `ui_dir = ${JSON.stringify(join(REPO, "ui"))}` : "").replace('# plugins_dir = "~/.godwinmix/plugins"', `plugins_dir = ${JSON.stringify(join(dir, "plugins"))}`);
writeFileSync(join(dir, "godwinmix.toml"), `${config}\n[plugins.ingest]\nrtmp_port = ${rtmp}\n`);
const ingest = join(dir, "ingest-src");
for (const f of ["gmx-plugin.toml", "README.md"]) cpSync(join(REPO, "plugins/ingest", f), join(ingest, f));
for (const d of ["schemas", "skills", "designer"]) cpSync(join(REPO, "plugins/ingest", d), join(ingest, d), { recursive: true });
mkdirSync(join(ingest, "bin"), { recursive: true });
cpSync(join(REPO, "target", profile, `gmx-ingest${EXE}`), join(ingest, "bin", `gmx-ingest${EXE}`));

const env = { ...process.env, GODWINMIX_RUNTIME_DIR: join(dir, "runtime"), GODWINMIX_HOME: join(dir, "home") };
delete env.GODWINMIX_TOKEN;
const station = spawn(bin, ["--config", join(dir, "godwinmix.toml")], { env, stdio: ["pipe", "ignore", "pipe"] });
station.stderr.pipe(createWriteStream(join(dir, "station.log")));
const base = `http://127.0.0.1:${port}`;
for (let i = 0; i < 120; i++) {
  try { if ((await fetch(`${base}/watch/clock`)).ok) break; } catch { /* starting */ }
  await sleep(500);
}
const r = await rpc(`ws://127.0.0.1:${port}/rpc`);
const said = [];
said.push(await r.call("plugin.add", { source: ingest }));
const added = await r.call("channel.add", { name: "Bench" });
said.push(added);
const secret = added.result?.key?.secret;
said.push(await r.call("channel.destination.add", { id: "bench", platform: "hls", server }));
await sleep(3000);
const source = spawn(join(REPO, "target", profile, "examples", `clock_source${EXE}`), [`rtmp://127.0.0.1:${rtmp}/bench/main?psk=${secret}`, "--keyint", opt("--keyint", "30"), "--size", opt("--size", "1280x720")], { stdio: ["ignore", "ignore", "inherit"] });
let link = null;
for (let i = 0; i < 120 && !link; i++) {
  await sleep(1000);
  const got = await r.call("channel.get", { id: "bench" });
  const d = (got.result?.destinations || []).find((x) => x.platform === "hls");
  if (d?.state === "live") link = d;
}
const master = link?.playback?.master_url_path || "";
const key = new URLSearchParams(master.split("?")[1] || "").get("key");
console.log(JSON.stringify({ ok: !!link, watch: `/watch/?channel=bench&link=${link?.id}&key=${key}`, port, link: link?.id, key, errors: said.filter((s) => s.error).map((s) => s.error.message) }));

const stop = () => { source.kill(); r.close(); station.stdin.end(); setTimeout(() => { station.kill(); process.exit(0); }, 3000); };
process.on("SIGINT", stop);
// A file named stop in the folder stops everything, for runs with no terminal.
setInterval(() => existsSync(join(dir, "stop")) && stop(), 1000);
