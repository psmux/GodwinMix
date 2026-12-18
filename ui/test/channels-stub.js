// A stand in for a core with channels, answering in the shapes the real
// channel.* methods answer with (checked against a running core and the
// ingest plugin), for the tests and the preview page. It keeps
// channels in memory, answers the channel.* methods and sends
// event/channel.changed the way the core will, through the client's own
// `event` listeners.

import { slugify } from "../panels/channels/model.js";

/** What the core shows of a destination's address and key: the server
 * without its query when the key is kept apart, and the key's last four. */
function shown(server, key) {
  if (!key || !String(key).trim()) return {};
  const k = String(key).trim();
  const out = { server: String(server || "").replace(/[?#].*$/, "").replace(/\/\/[^/@]*@/, "//") };
  if (k.length >= 8) out.key_hint = k.slice(-4);
  return out;
}

export class ChannelStub {
  constructor(opts = {}) {
    this.channels = new Map();
    this.secrets = new Map();
    this.calls = [];
    this.listeners = new Map();
    this.patterns = new Map();
    this.state = { connected: true, sources: [], outputs: [] };
    this.urls = opts.urls || ["rtmp://10.0.0.5:1935", "rtmp://192.168.1.20:1935"];
    this.n = 0;
  }

  on(name, fn) {
    if (!this.listeners.has(name)) this.listeners.set(name, new Set());
    this.listeners.get(name).add(fn);
    return () => this.listeners.get(name).delete(fn);
  }

  emit(name, arg) {
    for (const fn of this.listeners.get(name) || []) fn(arg);
  }

  /** The client's subscription bookkeeping, counted so a test can see it. */
  listen(pattern) {
    this.patterns.set(pattern, (this.patterns.get(pattern) || 0) + 1);
    return () => {
      const n = this.patterns.get(pattern) - 1;
      if (n > 0) this.patterns.set(pattern, n);
      else this.patterns.delete(pattern);
    };
  }

  onRender() {
    return () => {};
  }

  /** Send a channel as the core would after any change to it. */
  changed(id) {
    this.emit("event", { name: "channel.changed", params: { channel: this.channels.get(id) } });
  }

  async call(method, params = {}) {
    // The planner's and the governor's reads are not what these tests are
    // about, and the Channels panel now makes them on its own; renditions-stub
    // answers them when a test wants them.
    if (!/^(rendition|governor)\./.test(method)) this.calls.push({ method, params });
    const fn = METHODS[method];
    if (!fn) throw Object.assign(new Error(`no method ${method}`), { code: -32601, data: {} });
    return structuredClone(fn.call(this, params));
  }

  channel(id) {
    const c = this.channels.get(id);
    if (!c) throw Object.assign(new Error(`There is no channel "${id}". Add it first.`), { code: -32602, data: { id } });
    return c;
  }

  /** A new feed, as the core keeps it: a pull's address is never shown, only its host. */
  feed(c, f) {
    if (f.kind === "pull") {
      if (!/^\w+:\/\/[^/]/.test(f.url || "")) throw Object.assign(new Error("a pull address starts with its scheme."), { code: -32602, data: { field: "feed.url" } });
      c.feed = { kind: "pull", uri_host: f.url.replace(/^(\w+:\/\/[^/?]+).*$/, "$1"), state: "connecting" };
    } else if (f.kind === "programme") {
      c.feed = { kind: "programme", output: `to-channel-${c.id}`, state: "waiting", ...(f.show ? { show: f.show } : {}) };
    } else {
      c.feed = { kind: "encoder", state: "waiting" };
    }
  }

  newKey(c, label, typed) {
    this.n += 1;
    // Different every time, and the same on every run, so a test can say what it expects.
    const abc = "Xq7Lm2Pz9Rv4Tw8YbN3cK6hJ5dF";
    const secret = typed || "k" + this.n + [...Array(14)].map((_, i) => abc[(i * 7 + this.n * 5) % abc.length]).join("");
    const key = { id: `key-${this.n}`, label: label || `Key ${c.keys.length + 1}`, created: "2026-09-29T10:00:00Z", hint: secret.slice(-4) };
    if (typed) key.imported = true;
    c.keys.push(key);
    this.secrets.set(key.id, secret);
    return { id: key.id, label: key.label, secret };
  }
}

/** The ports the channels need, as the core reports them, all open. */
function listeners(channels) {
  const on = (p) => channels.filter((c) => c.enabled && (c.protocols || ["rtmp"]).includes(p)).map((c) => c.id);
  const rows = [
    { protocol: "rtmp", transport: "tcp", port: 1935, open: on("rtmp").length > 0, because: on("rtmp") },
    { protocol: "srt", transport: "udp", port: 9000, open: on("srt").length > 0, because: on("srt") },
    { protocol: "whip", transport: "tcp", port: 8080, open: on("whip").length > 0, because: on("whip") },
  ];
  for (const c of channels.filter((c) => c.enabled && c.rtmps && c.rtmps.enabled)) {
    rows.push({ protocol: "rtmps", transport: "tcp", port: c.rtmps.port, open: true, because: [c.id] });
  }
  return rows;
}

const METHODS = {
  "channel.list"() {
    const channels = [...this.channels.values()];
    return { channels, rtmp: { port: 1935, urls: this.urls, listening: true }, listeners: listeners(channels), hosts: ["10.0.0.5", "192.168.1.20"], certificate: this.certificate || null };
  },
  "channel.certificate.generate"() {
    this.certificate = { source: "self_signed", names: ["10.0.0.5", "localhost"], fingerprint: "AB:CD:EF:01:23:45:67:89:AB:CD:EF", created: "2026-09-30T10:00:00Z" };
    return this.certificate;
  },
  "channel.get"({ id }) {
    return this.channel(id);
  },
  "channel.add"({ name, app, auto_source, key_mode, secret, feed }) {
    // The id is always a slug; the address keeps what was typed, as the core does.
    const id = slugify(app || name);
    const address = app || id;
    const other = [...this.channels.values()].find((c) => c.app.toLowerCase() === address.toLowerCase());
    if (other) throw Object.assign(new Error(`the address '${address}' is already the channel '${other.id}'. Two channels cannot share one.`), { code: -32602, data: { field: "app", channel: other.id } });
    if (this.channels.has(id)) throw Object.assign(new Error(`A channel called "${id}" is here already. Pick another name.`), { code: -32602, data: { id } });
    if (secret !== undefined && secret.length < 6) throw Object.assign(new Error("that secret cannot be a key: it is too short."), { code: -32602, data: { field: "secret", min_len: 6 } });
    const c = {
      id, name, app: address, enabled: true, auto_source: auto_source !== false, key_mode: key_mode || "query", keys: [],
      protocols: ["rtmp"], rtmps: { enabled: false, port: 443 },
      publish: { server: `${this.urls[0]}/${address}`, example: `${this.urls[0]}/${address}/main?psk=<key>` },
      streams: [], destinations: [], feed: { kind: "encoder", state: "waiting" },
    };
    this.channels.set(id, c);
    const key = this.newKey(c, undefined, secret);
    if (feed) this.feed(c, feed);
    this.changed(id);
    return { channel: c, key };
  },
  "channel.set"(p) {
    const c = this.channel(p.id);
    for (const k of ["name", "enabled", "auto_source", "key_mode", "protocols", "rtmps"]) if (p[k] !== undefined) c[k] = p[k];
    if (p.feed) this.feed(c, p.feed);
    this.changed(c.id);
    return c;
  },
  "channel.remove"({ id }) {
    this.channel(id);
    this.channels.delete(id);
    this.emit("event", { name: "channel.removed", params: { id } });
    return { removed: id };
  },
  "channel.key.add"({ id, label, secret }) {
    const c = this.channel(id);
    const twin = c.keys.find((k) => this.secrets.get(k.id) === secret);
    if (secret && twin) throw Object.assign(new Error(`the channel '${id}' already has that secret, as its key '${twin.id}'.`), { code: -32602, data: { field: "secret", channel: id, key: twin.id } });
    const key = this.newKey(c, label, secret);
    this.changed(id);
    return { key };
  },
  "channel.key.reveal"({ id, key }) {
    const c = this.channel(id);
    if (!c.keys.some((k) => k.id === key)) throw Object.assign(new Error(`there is no key '${key}'.`), { code: -32004, data: { channel: id } });
    return { secret: this.secrets.get(key) };
  },
  "channel.key.remove"({ id, key }) {
    const c = this.channel(id);
    c.keys = c.keys.filter((k) => k.id !== key);
    this.changed(id);
    return c;
  },
  "channel.destination.add"(p) {
    const c = this.channel(p.id);
    // The core names a destination after its label, or its platform.
    const base = slugify(p.label || "") || p.platform;
    let n = 1;
    while (c.destinations.some((d) => d.id === (n === 1 ? base : `${base}-${n}`))) n++;
    c.destinations.push({
      id: n === 1 ? base : `${base}-${n}`, platform: p.platform, label: p.label || "", uri_host: (p.server || "").replace(/^(\w+:\/\/[^/?]+).*$/, "$1"),
      // A whole address pasted into a custom server carries its own key.
      has_key: !!p.key || p.platform === "srt" || p.platform === "file" || p.platform === "hls" || (p.platform === "custom" && /^\w+:\/\/[^/]+\/[^/]+\/./.test(p.server || "")), stream: p.stream || "*", enabled: p.enabled !== false, state: p.enabled === false ? "off" : "waiting",
      since_ms: 0, kbps: 0, reconnects: 0, error: null,
      ...(p.rendition ? { rendition: p.rendition } : {}),
      ...shown(p.server, p.key),
    });
    this.changed(c.id);
    return c;
  },
  "channel.destination.set"(p) {
    const c = this.channel(p.id);
    const d = c.destinations.find((x) => x.id === p.destination);
    if (p.enabled !== undefined) {
      d.enabled = p.enabled;
      // On again, it waits for the stream; the listener's report moves it on.
      d.state = p.enabled ? "waiting" : "off";
    }
    if (p.key) d.has_key = true;
    if (p.key) Object.assign(d, shown(p.server || d.server || d.uri_host, p.key));
    else if (p.server && d.server) d.server = shown(p.server, "k").server;
    if (p.label !== undefined) d.label = p.label;
    if (p.stream !== undefined) d.stream = p.stream;
    // A watch link's ways, as the core reads them back off its address.
    if (p.ways !== undefined || p.part_ms !== undefined) {
      const was = d.watch || { ways: ["fast", "webrtc", "llhls", "hls"], segment_ms: 2000, part_ms: 333 };
      const ways = p.ways ? ["fast", "webrtc", "llhls", "hls"].filter((w) => w === "hls" || p.ways.includes(w)) : was.ways;
      d.watch = { ways, segment_ms: was.segment_ms, part_ms: p.part_ms ?? was.part_ms };
    }
    this.changed(c.id);
    return c;
  },
  // Only what the Channels panel reads: whether this build has WebRTC.
  "core.info"() {
    return { features: this.features || ["whep"] };
  },
  "channel.destination.remove"(p) {
    const c = this.channel(p.id);
    c.destinations = c.destinations.filter((d) => d.id !== p.destination);
    this.changed(c.id);
    return c;
  },
  // A saved destination sent as the programme: the core reads the key, adds
  // the output with the destination's format, and takes it off the channel.
  "channel.destination.to_output"(p) {
    const c = this.channel(p.id);
    const d = c.destinations.find((x) => x.id === p.destination);
    let id = d.id;
    for (let n = 2; this.state.outputs.some((o) => o.id === id); n++) id = `${d.id}-${n}`;
    const o = { id, uri_host: d.uri_host, has_key: d.has_key, state: "connecting", reconnects: 0, queue_secs: 0, ...(d.rendition ? { rendition: d.rendition } : {}) };
    this.state.outputs.push(o);
    if (p.remove !== false) {
      c.destinations = c.destinations.filter((x) => x.id !== p.destination);
      this.changed(c.id);
    }
    return o;
  },
  // The programme sent to a platform instead, from the note on a channel
  // with no encoder. The core answers with the output, without its address.
  "output.add"(p) {
    if (this.state.outputs.some((o) => o.id === p.id)) throw Object.assign(new Error(`output ${p.id} already exists`), { code: -32602, data: { id: p.id } });
    const o = { id: p.id, uri_host: p.uri.replace(/^(\w+:\/\/[^/?]+).*$/, "$1/…"), has_key: true, state: "connecting", reconnects: 0, queue_secs: 0 };
    this.state.outputs.push(o);
    return o;
  },
};

/** A publisher arriving on a channel, as the server would describe it. */
export function liveStream(name, over = {}) {
  return {
    name, state: "live", since_ms: Date.now() - 754000, from: "10.0.0.23:51514", key: "key-1", dropped_gops: 0,
    video: { codec: "h264", width: 1920, height: 1080, fps: 30, kbps: 4500 },
    audio: { codec: "aac", channels: 2, sample_rate: 48000, kbps: 160 },
    source: null, ...over,
  };
}
