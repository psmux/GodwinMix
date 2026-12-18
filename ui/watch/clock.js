// The server's clock as this page sees it, for the "behind" figure: the
// server stamps its frames and playlists with its own time, and this is how
// far ahead of the browser's clock that time runs.

/** Milliseconds to add to Date.now() for the server's time. Takes the
 * answer with the shortest round trip of a few, as NTP does. */
export async function serverOffset(url, tries = 5, fetchFn = fetch) {
  let best = null;
  for (let i = 0; i < tries; i++) {
    const t0 = Date.now();
    let body;
    try {
      const r = await fetchFn(url, { cache: "no-store" });
      if (!r.ok) break;
      body = await r.json();
    } catch {
      break;
    }
    const t1 = Date.now();
    const rtt = t1 - t0;
    const offset = body.server_us / 1000 - (t0 + t1) / 2;
    if (!best || rtt < best.rtt) best = { rtt, offset };
  }
  return best ? best.offset : 0;
}

/** One offset from a ping answered over a socket, kept if it is the best. */
export function better(best, sentMs, gotMs, serverUs) {
  const rtt = gotMs - sentMs;
  const offset = serverUs / 1000 - (sentMs + gotMs) / 2;
  return !best || rtt < best.rtt ? { rtt, offset } : best;
}

export function median(xs) {
  return quantile(xs, 0.5);
}

export function quantile(xs, q) {
  if (!xs.length) return NaN;
  const s = [...xs].sort((a, b) => a - b);
  const i = Math.min(s.length - 1, Math.max(0, Math.ceil(q * s.length) - 1));
  return s[i];
}
