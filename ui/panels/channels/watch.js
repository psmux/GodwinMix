// A channel's watch link under its tiles: the link with Copy, a QR code
// for a phone, a preview where the browser plays HLS, and the code to put
// the stream on a web page of your own. The card is the one an HLS output
// of the programme has, so the two read alike.
//
// Loaded only once a channel has a watch link switched on.

import { el } from "../../shell/dom.js";
import { hlsCard, hlsUrl, reachableBase } from "../renditions/hls-card.js";
import { keyed, write, copy } from "./keyed.js";
import { embedCode } from "./model.js";
import { reachable } from "../../shell/devices-share.js";
import { run } from "../../shell/commands.js";
import { viewerLinks, viewerPage } from "./viewer-links.js";

/** One link's card, with its embed code below. Call `update` with each state. */
export function watchCard(view, channel, first) {
  const client = view.client;
  const card = hlsCard(client, first);
  const code = el("textarea.chn-embed", { readOnly: true, rows: 7, spellcheck: false, "aria-label": "Embed code" });
  const copyCode = el("button.btn", { type: "button", text: "Copy the code" });
  const embed = el("details.chn-more-opts", {}, [
    el("summary", { text: "Embed on a web page" }),
    el("p.chn-dim", { text: "Paste this into a page. Safari and phones play the link by themselves; hls.js, fetched from a CDN, plays it everywhere else." }),
    code,
    copyCode,
  ]);
  // A mixer that answers on this computer only gives a phone nothing to open.
  const alone = el("p.chn-dim", { hidden: true }, [
    "This link opens on this computer only, because the mixer is not on the network yet. ",
    el("button.btn.sm", { type: "button", text: "Let other devices in", onclick: () => run("help.devices") }),
  ]);
  client.call("core.info", {}).then((info) => { alone.hidden = reachable(info); }).catch(() => {});
  // The page to send viewers: the player and the buttons switched on below.
  const pageLink = el("a", { target: "_blank", rel: "noopener" });
  const copyPage = el("button.btn.sm", { type: "button", text: "Copy", onclick: () => copy(copyPage, pageLink.href) });
  const page = el("div.chn-viewer-page", { hidden: true }, [el("span.chn-dim", { text: "Viewer page, with your buttons:" }), pageLink, copyPage]);
  const node = el("div.chn-watch", {}, [el("span.chn-kicker", { text: `Watch ${channel.name}` }), alone, card.node, page, embed]);
  let base = (client.transport && client.transport.base) || location.origin;
  let dest = first;
  const draw = () => {
    write(code, "value", embedCode(hlsUrl(dest, base) || "the link appears once it has started"));
    const href = viewerPage(hlsUrl(dest, base), base);
    page.hidden = !href;
    if (href) write(pageLink, "textContent", href), write(pageLink, "href", href);
  };
  reachableBase(client).then((b) => { base = b; draw(); });
  copyCode.onclick = () => copy(copyCode, code.value);
  return {
    node,
    update(next) {
      dest = next;
      card.update(next);
      draw();
    },
  };
}

const editors = new WeakMap();

/** The cards for every watch link of a channel that is switched on, and the
 *  viewer page's buttons under them. */
export function watchCards(view, box, rows, channel) {
  const links = (channel.destinations || []).filter((d) => d.platform === "hls" && d.enabled);
  keyed(box, rows, links, (d) => d.id, (d) => watchCard(view, channel, d));
  let editor = editors.get(box);
  if (!editor) editors.set(box, (editor = viewerLinks(view)));
  if (box.lastChild !== editor.node) box.appendChild(editor.node);
  editor.update(channel);
  box.hidden = !links.length;
}
