// "Ways viewers can watch" on a channel's watch link: the four ways with
// what each costs, only those this build carries offered, the LL-HLS part
// length, the encoder's keyframe interval, and what making and editing a
// link sends. Against the stub, no core.

import { ChannelStub } from "./channels-stub.js";

const wait = (ms = 30) => new Promise((r) => setTimeout(r, ms));
const dialogs = () => [...document.querySelectorAll(".dialog")];
const top = () => dialogs().at(-1);
const button = (root, text) => [...root.querySelectorAll("button")].find((b) => b.textContent.trim() === text);
const closeAll = () => { for (const d of dialogs()) d.parentElement.remove(); };
const box = (root, way) => root.querySelector(`input[data-way="${way}"]`);

async function until(test, limit = 4000) {
  const end = Date.now() + limit;
  while (!test() && Date.now() < end) await wait(20);
  return test();
}

export async function watchWaysTests(test, eq, ok) {
  const w = await import("../panels/channels/watch-ways.js");

  test("ways: what a pick sends, with HLS always on and parts only for LL-HLS", () => {
    eq(w.waysAsked(["fast", "webrtc", "llhls", "hls"], "200"), { ways: ["fast", "webrtc", "llhls", "hls"], part_ms: 200 });
    eq(w.waysAsked(["webrtc"], "100"), { ways: ["webrtc", "hls"], part_ms: 0 }, "no LL-HLS, no parts");
    ok(w.waysAsked(["llhls"], "50").error.includes("100 to 333"), "a part too short is refused before it is sent");
    ok(w.waysAsked(["llhls"], "400").error, "and one too long");
  });

  test("ways: a new link's address says only what differs from every way", () => {
    eq(w.waysServer({ ways: ["fast", "webrtc", "llhls", "hls"], part_ms: 0 }), "");
    eq(w.waysServer({ ways: ["fast", "webrtc", "llhls", "hls"], part_ms: 200 }), "hls://?part_ms=200");
    eq(w.waysServer({ ways: ["webrtc", "llhls", "hls"], part_ms: 100 }), "hls://?ways=webrtc,llhls,hls&part_ms=100");
  });

  test("ways: the keyframe line reads the stream the link sends, and calls over 1.5 s slow", () => {
    const ch = { streams: [{ name: "main", state: "live", video: { keyframe_ms: 2002 } }, { name: "cam2", state: "live", video: { keyframe_ms: 1000 } }] };
    eq(w.keyframeLine(ch), { text: "The encoder sends a keyframe every 2 s.", slow: true });
    eq(w.keyframeLine(ch, "cam2"), { text: "The encoder sends a keyframe every 1 s.", slow: false });
    ok(w.keyframeLine({ streams: [] }).text.includes("once the encoder is sending"), "not known yet");
    ok(w.KEYFRAME_HINT.includes("1 s is best for low delay"), w.KEYFRAME_HINT);
  });

  const stub = new ChannelStub();
  const { mount } = await import("../panels/channels/panel.js");
  const { addLocal, editLocal } = await import("../panels/channels/local.js");
  const host = document.createElement("div");
  host.client = stub;
  document.body.appendChild(host);
  mount(host);
  await wait();
  await stub.call("channel.add", { name: "Sunday service" });
  const channel = () => stub.channel("sunday-service");

  addLocal(host.view, channel(), "hls");
  await until(() => top() && top().querySelector(".chn-ways"));
  test("making a link: four ways, all ticked, each with what it costs, HLS not to be unticked", () => {
    const form = top();
    eq(form.querySelector(".chn-ways .chn-kicker").textContent, "Ways viewers can watch");
    for (const way of ["fast", "webrtc", "llhls", "hls"]) ok(box(form, way).checked, `${way} ticked`);
    ok(box(form, "hls").disabled && !box(form, "fast").disabled, "only HLS is fixed");
    ok(form.textContent.includes("About a tenth of a second behind") && form.textContent.includes("About three seconds behind"), "the costs");
    eq(form.querySelector(".chn-part").value, "200");
    ok(form.querySelector(".chn-keyint").textContent.includes("once the encoder is sending"), "no stream yet");
  });
  box(top(), "fast").click();
  top().querySelector(".chn-part").value = "100";
  button(top(), "Make the link").click();
  await wait(60);
  test("Make the link puts the ways and the part on the new link's address", () => {
    const sent = stub.calls.filter((c) => c.method === "channel.destination.add").at(-1);
    eq(sent.params, { id: "sunday-service", platform: "hls", enabled: true, server: "hls://?ways=webrtc,llhls,hls&part_ms=100" });
  });
  closeAll();

  stub.features = [];
  addLocal(host.view, channel(), "hls");
  await until(() => top() && top().querySelector(".chn-ways"));
  test("a build without WebRTC offers LL-HLS and HLS only, and says why", () => {
    ok(box(top(), "fast").disabled && !box(top(), "fast").checked, "Fast off");
    ok(box(top(), "webrtc").disabled && !box(top(), "webrtc").checked, "WebRTC off");
    ok(top().textContent.includes("Not in this build"), top().textContent);
  });
  closeAll();
  stub.features = undefined;

  const link = channel().destinations.find((d) => d.platform === "hls");
  link.watch = { ways: ["fast", "webrtc", "llhls", "hls"], segment_ms: 1000, part_ms: 200 };
  channel().streams = [{ name: "main", state: "live", video: { codec: "h264", width: 1280, height: 720, fps: 30, kbps: 3000, keyframe_ms: 2000 } }];
  editLocal(host.view, channel(), link);
  await until(() => top() && top().querySelector(".chn-ways"));
  test("editing a link: its ways, its part and the encoder's keyframe interval with the hint", () => {
    const form = top();
    eq(form.querySelector(".chn-keyint").textContent, "The encoder sends a keyframe every 2 s.");
    ok(form.querySelector(".chn-keyint").classList.contains("slow"), "2 s is marked");
    ok(form.textContent.includes("1 s is best for low delay"), "the hint");
    eq(form.querySelector(".chn-part").value, "200");
  });
  box(top(), "fast").click();
  box(top(), "llhls").click();
  test("unticking LL-HLS hides its part length", () => ok(top().querySelector(".chn-way-part").hidden, "hidden"));
  button(top(), "Save the ways").click();
  await wait(60);
  test("Save the ways sends ways and part_ms, and nothing that would rewrite the address", () => {
    const sent = stub.calls.filter((c) => c.method === "channel.destination.set").at(-1);
    eq(sent.params, { id: "sunday-service", destination: link.id, ways: ["webrtc", "hls"], part_ms: 0 });
    eq(channel().destinations.find((d) => d.id === link.id).watch.ways, ["webrtc", "hls"]);
  });
  closeAll();
  host.view.stop();
  host.remove();
}
