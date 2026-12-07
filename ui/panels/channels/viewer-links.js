// Buttons on a channel's viewer page: a label and an http or https address,
// below the player or over it, each shown or hidden. Viewers watching now see
// a change within five seconds; the page asks /watch/links/<channel>.
//
// Kept on the channel by channel.link.add, .set and .remove.

import { el } from "../../shell/dom.js";
import { errorToast } from "../../shell/toast.js";
import { keyed, write } from "./keyed.js";

const PLACES = [["below", "Below the player"], ["over", "Over the picture"]];

/** The editor under a channel's watch cards. Call `update` with each channel. */
export function viewerLinks(view) {
  let channel = null;
  const rows = new Map();
  const list = el("div.chn-vlinks");
  const call = async (method, params) => {
    try {
      const answer = await view.client.call(method, { id: channel.id, ...params });
      draw(answer.links);
      return true;
    } catch (e) {
      errorToast(e, "Changing the viewer links");
      return false;
    }
  };
  const draw = (links) => keyed(list, rows, links || [], (l) => l.id, (l) => linkRow(call, l));
  const label = el("input", { type: "text", placeholder: "Give online", maxLength: 60, "aria-label": "Button label" });
  const url = el("input", { type: "url", placeholder: "https://", "aria-label": "Address" });
  const place = placeSelect("below");
  const add = el("button.btn", {
    type: "button",
    text: "Add the button",
    onclick: async () => {
      if (await call("channel.link.add", { label: label.value, url: url.value, place: place.value })) label.value = url.value = "";
    },
  });
  const node = el("div.chn-watch.chn-vlinks-box", {}, [
    el("span.chn-kicker", { text: "Buttons on the viewer page" }),
    el("p.chn-dim", { text: "Viewers see shown buttons within a few seconds, without reloading. Addresses must start with http:// or https://." }),
    list,
    el("div.chn-vlink-add", {}, [label, url, place, add]),
  ]);
  return {
    node,
    update(next) {
      channel = next;
      draw(next.links);
    },
  };
}

function linkRow(call, first) {
  let link = first;
  const shown = el("input", { type: "checkbox", title: "Shown to viewers", onchange: () => call("channel.link.set", { link: link.id, shown: shown.checked }) });
  const name = el("span.chn-vlink-label");
  const where = el("span.chn-dim.chn-vlink-url");
  const place = placeSelect(first.place, (v) => call("channel.link.set", { link: link.id, place: v }));
  const remove = el("button.btn.sm", { type: "button", text: "Remove", onclick: () => call("channel.link.remove", { link: link.id }) });
  const node = el("div.chn-vlink", {}, [el("label.inline", {}, [shown, name]), where, place, remove]);
  return {
    node,
    update(next) {
      link = next;
      write(shown, "checked", !!next.shown);
      write(name, "textContent", next.label);
      write(where, "textContent", next.url);
      write(place, "value", next.place || "below");
      node.classList.toggle("off", !next.shown);
    },
  };
}

function placeSelect(value, onChange) {
  const s = el("select", { "aria-label": "Where the button sits" }, PLACES.map(([id, text]) => el("option", { value: id, text })));
  s.value = value || "below";
  if (onChange) s.onchange = () => onChange(s.value);
  return s;
}

/** The viewer page for a watch link: /watch/?channel=&link=&key=. */
export function viewerPage(hls, base) {
  if (!hls) return null;
  const u = new URL(hls);
  const m = /\/hls\/channel\/([^/]+)\/([^/]+)\//.exec(u.pathname);
  if (!m) return null;
  const page = new URL("watch/", base);
  page.searchParams.set("channel", decodeURIComponent(m[1]));
  page.searchParams.set("link", decodeURIComponent(m[2]));
  const key = u.searchParams.get("key");
  if (key) page.searchParams.set("key", key);
  return page.href;
}
