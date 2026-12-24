// The windows' shared helpers (app/ui/common.js), run outside a browser: the script is
// loaded as the pages load it, with stand-ins for what it reaches for.
//
//   node --test app/tests/common.test.mjs
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import vm from "node:vm";

const source = readFileSync(new URL("../ui/common.js", import.meta.url), "utf8");

function page(setup) {
  const kept = new Map(setup ? [["setup", JSON.stringify(setup)]] : []);
  const calls = [];
  const emitted = [];
  const node = (tag) => ({
    tag, children: [], textContent: "", className: "",
    append(...c) { this.children.push(...c); },
  });
  const context = vm.createContext({
    window: {
      __TAURI__: {
        core: { invoke: async (cmd, args) => (calls.push([cmd, args]), cmd === "last_vocabulary" ? ["지호"] : null) },
        event: { listen: async () => () => {}, emit: async (event) => void emitted.push(event) },
      },
    },
    localStorage: { getItem: (k) => kept.get(k) ?? null, setItem: (k, v) => kept.set(k, v) },
    document: { createElement: node, createTextNode: (t) => ({ tag: "#text", textContent: t }), getElementById: () => null },
  });
  vm.runInContext(source, context);
  return { context, calls, emitted, kept: () => JSON.parse(kept.get("setup")) };
}

// objects made inside the vm have another realm's prototypes
const plain = (v) => JSON.parse(JSON.stringify(v));

async function startedWith(setup) {
  const p = page(setup);
  await p.context.startMeeting();
  return plain(p.calls.find(([cmd]) => cmd === "start_recording")[1]);
}

test("a call records both sides unless told otherwise", async () => {
  assert.deepEqual((await startedWith(null)).sources, ["mic", "system"]);
  assert.deepEqual((await startedWith({ place: "call", sources: ["system"] })).sources, ["system"]);
});

test("a meeting in the room records the microphone only, whatever the call's sources are", async () => {
  const started = await startedWith({ place: "room", sources: ["mic", "system"], language: "en", vocabulary: ["도윤"] });
  assert.deepEqual(started, { sources: ["mic"], language: "en", vocabulary: ["도윤"] });
});

test("choosing the room keeps the rest of the setup and tells the other windows", async () => {
  const p = page({ sources: ["system"], language: "en", vocabulary: ["도윤"] });
  p.context.updateSetup({ place: "room" });
  assert.deepEqual(p.kept(), { sources: ["system"], language: "en", vocabulary: ["도윤"], place: "room" });
  assert.deepEqual(p.emitted, ["setup"]);
});

test("one microphone cannot tell who speaks, so its lines carry no side", () => {
  const { context } = page();
  const mic = { channel: "me" };
  assert.equal(context.side(mic, ["mic"]), "");
  assert.equal(context.side(mic, ["mic", "system"]), "나");
  assert.equal(context.side({ channel: "them" }, ["mic", "system"]), "상대");
  assert.equal(context.side({ channel: "them" }, ["system"]), "상대");
  // an older session that did not keep its sources reads as before
  assert.equal(context.side(mic, []), "나");
});

test("a caption without a side has no empty label", () => {
  const { context } = page();
  const seg = { channel: "me", start: 3, text: "시작할게요." };
  const classes = (sources) => context.captionItem(seg, false, sources).children.map((c) => c.className ?? c.tag);
  assert.deepEqual(plain(classes(["mic"])).filter((c) => c === "who"), []);
  assert.deepEqual(plain(classes(["mic", "system"])).filter((c) => c === "who"), ["who"]);
});

test("the microphone alone is named as a microphone, not as me", () => {
  const { context } = page();
  assert.deepEqual(plain(context.sourceNames(["mic"])), ["마이크"]);
  assert.deepEqual(plain(context.sourceNames(["mic", "system"])), ["나", "상대"]);
  assert.deepEqual(plain(context.sourceNames(["system"])), ["상대"]);
});

test("a task nobody was named for says so", () => {
  const { context } = page();
  assert.equal(context.actionText({ owner: "", task: "질문 정리", due: "20일" }), "담당자 미정 · 질문 정리 · (20일)");
  assert.equal(context.actionText({ owner: "지호", task: "점검표 정리", due: "" }), "지호 · 점검표 정리");
});
