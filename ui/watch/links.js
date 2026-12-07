// The buttons under or over the player. Built with textContent and a checked
// href, never innerHTML, so a label or an address cannot become markup.

/** True for an address a viewer link may point at: http or https only. */
export function safeHref(raw) {
  try {
    const u = new URL(String(raw));
    return u.protocol === "http:" || u.protocol === "https:" ? u.href : null;
  } catch {
    return null;
  }
}

/** One link's button, or null when its address is not a web address. */
export function linkButton(doc, link) {
  const href = safeHref(link && link.url);
  if (!href) return null;
  const a = doc.createElement("a");
  a.className = "watch-link";
  a.href = href;
  a.target = "_blank";
  a.rel = "noopener noreferrer";
  a.textContent = String(link.label || href);
  a.dataset.link = String(link.id || "");
  return a;
}

/** Put each shown link in its place. Returns how many went in each. */
export function drawLinks(doc, below, over, links) {
  const counts = { below: 0, over: 0 };
  below.replaceChildren();
  over.replaceChildren();
  for (const link of links || []) {
    const a = linkButton(doc, link);
    if (!a) continue;
    const place = link.place === "over" ? "over" : "below";
    (place === "over" ? over : below).append(a);
    counts[place]++;
  }
  below.hidden = !counts.below;
  over.hidden = !counts.over;
  return counts;
}
