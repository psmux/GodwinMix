// The peak hold, drawn: a thin tick on each bar where meter.js's hold sits,
// so the loudest moment of the last second stays readable after the fill has
// fallen away. meter.js already keeps the hold; this only shows it.

/** A tick for one channel's bar, added to that bar. */
export function holdTick(ch) {
  const tick = document.createElement("div");
  tick.className = "hold";
  ch.appendChild(tick);
  return tick;
}

/** Moves a tick to a position of 0 to 1 along the bar; at 0 it is hidden. */
export function paintTick(tick, pos, orient) {
  const pct = `${(pos * 100).toFixed(1)}%`;
  if (tick.dataset.at === pct) return;
  tick.dataset.at = pct;
  tick.hidden = pos <= 0;
  if (orient === "h") tick.style.left = `calc(${pct} - 2px)`;
  else tick.style.bottom = `calc(${pct} - 2px)`;
}
