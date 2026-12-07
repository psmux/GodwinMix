// The operator's stylesheet field and the watch page's link buttons, against
// a stub client and a detached DOM.

import { customStyleField } from "../shell/custom-style.js";
import { applyCustomStyle } from "../shell/theme.js";
import { drawLinks, safeHref } from "../watch/links.js";

const tick = () => new Promise((r) => setTimeout(r, 0));

export async function styleLinkTests(test, eq, ok) {
  const calls = [];
  let kept = ":root { --accent: red; }";
  const client = {
    call: async (method, params) => {
      calls.push([method, params]);
      if (method === "ui.style.set") kept = params.css;
      return { css: kept, bytes: kept.length, max_bytes: 65536, href: "/custom.css", version: calls.length };
    },
  };
  const node = customStyleField(client);
  await tick();
  test("the stylesheet field reads what the mixer keeps", () => {
    eq(calls[0][0], "ui.style.get");
    eq(node.querySelector("textarea").value, ":root { --accent: red; }");
    ok(node.textContent.includes("1 KiB of 64 KiB"), node.textContent);
  });
  const button = (label) => [...node.querySelectorAll("button")].find((b) => b.textContent === label);
  node.querySelector("textarea").value = ":root { --accent: blue; }";
  button("Apply").click();
  await tick();
  await tick();
  test("Apply sends the whole sheet and links it after the theme with a new version", () => {
    eq(JSON.stringify(calls[1]), JSON.stringify(["ui.style.set", { css: ":root { --accent: blue; }" }]));
    const link = document.getElementById("gmx-custom-style");
    ok(link && /custom\.css\?v=2$/.test(link.getAttribute("href")), link && link.getAttribute("href"));
    const theme = document.getElementById("gmx-theme");
    ok(!theme || theme.nextElementSibling === link, "the sheet sits right after the theme");
  });
  button("Reset").click();
  await tick();
  await tick();
  test("Reset sends an empty sheet and empties the box", () => {
    eq(JSON.stringify(calls[2]), JSON.stringify(["ui.style.set", { css: "" }]));
    eq(node.querySelector("textarea").value, "");
  });
  applyCustomStyle();

  test("a viewer link takes http and https only", () => {
    eq(safeHref("https://give.example/x"), "https://give.example/x");
    eq(safeHref("javascript:alert(1)"), null);
    eq(safeHref("data:text/html,<b>"), null);
    eq(safeHref("not a url"), null);
  });

  test("links land in their place, escaped, opening a new tab with noopener", () => {
    const below = document.createElement("nav");
    const over = document.createElement("nav");
    const counts = drawLinks(document, below, over, [
      { id: "give", label: "<img src=x onerror=alert(1)>", url: "https://give.example/", place: "below" },
      { id: "order", label: "Order of service", url: "https://a.example/o", place: "over" },
      { id: "bad", label: "Bad", url: "javascript:alert(1)", place: "below" },
    ]);
    eq(JSON.stringify(counts), '{"below":1,"over":1}');
    const a = below.querySelector("a");
    eq(a.textContent, "<img src=x onerror=alert(1)>");
    eq(below.querySelector("img"), null);
    eq(a.rel, "noopener noreferrer");
    eq(a.target, "_blank");
    ok(!below.hidden && !over.hidden);
    drawLinks(document, below, over, []);
    ok(below.hidden && over.hidden, "no links, no empty bars");
  });
}
