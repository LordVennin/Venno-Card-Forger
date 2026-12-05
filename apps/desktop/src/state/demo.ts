/**
 * For the app's own check (the demo hook in `card.ts`, driven by VITE_CARDSMITH_DEMO): the
 * editor's side of it, done with made-up pointer events where a person would use the mouse.
 */
import type { Layer } from "@cardsmith/doc";
import { tick } from "svelte";
import { commitText, editText, newText, select } from "./document";
import { panels } from "./panels.svelte";
import { dpr, ed, live, type Tool } from "./editor.svelte";
import { dragging } from "./input";
import { fillSelected, heal } from "./pictures";
import { copySelection, eraseSelection, featherSelection, invertSelection, wandAt } from "./selecting";
import { actualSize, applyView, fit, setCopyUnder, setRedrawOnResize } from "./view";

/** The card's art layer, wherever it is in the tree. */
const art = () => layerBy("card.art");

/** A layer by its role or id, wherever it is in the tree (a visible one first, as templates keep hidden spares). */
function layerBy(key: string): Layer | undefined {
  return find(key, true) ?? find(key, false);
}
function find(key: string, shown: boolean): Layer | undefined {
  const walk = (list: Layer[]): Layer | undefined => {
    for (const l of list) {
      if ((l.role === key || l.id === key) && (!shown || l.visible)) return l;
      if (l.kind === "group") {
        const inner = walk(l.children);
        if (inner) return inner;
      }
    }
  };
  return walk(ed.doc!.root.children);
}

/** Select the art, mark out this rectangle and fill it. */
export async function demoFill([x, y, width, height]: [number, number, number, number]) {
  select(ed.layers.find((l) => l.layer.role === "card.art")?.layer.id);
  ed.sel = { x, y, w: width, h: height, mask: new Uint8Array(width * height).fill(255) };
  ed.fillTier = "patchmatch";
  await fillSelected();
}

/** The magic wand on the art at a point (fractions of the art), then the selection's actions in turn. */
export async function demoSelect(point: [number, number], actions: string[]) {
  const layer = art();
  if (!layer || layer.kind !== "art" || !layer.asset) return;
  select(layer.id);
  ed.tool = "select";
  ed.selectMode = "wand";
  const [a, , tx, , , ty] = layer.transform;
  const asset = ed.doc!.assets[layer.asset]!;
  await wandAt({ x: tx + point[0] * (asset.width ?? 1) * a, y: ty + point[1] * (asset.height ?? 1) * a }, "replace");
  for (const action of actions) {
    if (action === "feather") featherSelection();
    else if (action === "invert") invertSelection();
    else if (action === "copy") await copySelection();
    else if (action === "erase-outside") eraseSelection(true);
    else if (action === "hide-art") await ed.core!.execute({ type: "setLayerProps", id: layer.id, props: { visible: false } }, "Hide the art");
    await new Promise((r) => setTimeout(r, 300));
  }
}

/** The art selected, a path brushed over it with the healing brush, as a hand would. */
export async function demoHeal(path: [number, number][], brush: number) {
  const layer = ed.layers.find((l) => l.layer.role === "card.art")?.layer ?? art();
  if (!layer || layer.kind !== "art" || !layer.asset) return;
  select(layer.id);
  ed.tool = "heal";
  ed.size = brush;
  const [a, , tx, , , ty] = layer.transform;
  const asset = ed.doc!.assets[layer.asset]!;
  await heal(path.map(([u, v]) => ({ x: tx + u * (asset.width ?? 1) * a, y: ty + v * (asset.height ?? 1) * a })));
}

/** Select the art, move it by dragging on the canvas, then make it smaller by its bottom-right handle; time both as the window sees them. */
export async function demoDrag(): Promise<string> {
  const layer = art()!;
  // After the build and its fill, with the art's outline known.
  for (let i = 0; i < 600 && ed.busy; i++) await new Promise((r) => setTimeout(r, 100));
  select(layer.id);
  for (let i = 0; i < 100 && !ed.box; i++) await new Promise((r) => setTimeout(r, 100));
  const frames = (n: number) =>
    new Promise((r) => {
      let k = 0;
      const tick = () => (++k >= n ? r(null) : requestAnimationFrame(tick));
      requestAnimationFrame(tick);
    });
  const report = async (what: string, target: () => Element, from: { x: number; y: number }, to: { x: number; y: number }) => {
    live.dragTimes = [];
    const at = (x: number, y: number) => ({ clientX: x, clientY: y, button: 0, bubbles: true, pointerId: 7, pointerType: "mouse" });
    const started = performance.now();
    target().dispatchEvent(new PointerEvent("pointerdown", at(from.x, from.y)));
    for (let i = 1; i <= 30; i++) {
      target().dispatchEvent(new PointerEvent("pointermove", at(from.x + ((to.x - from.x) * i) / 30, from.y + ((to.y - from.y) * i) / 30)));
      await frames(1);
    }
    const moving = performance.now() - started;
    target().dispatchEvent(new PointerEvent("pointerup", at(to.x, to.y)));
    const ending = performance.now();
    while (dragging()) await frames(1);
    await frames(30); // so "settled" includes this wait of about half a second
    const sorted = [...live.dragTimes].sort((a, b) => a - b);
    return `${what}: 30 moves over ${moving.toFixed(0)} ms, ${live.dragTimes.length} core steps, median ${sorted[Math.floor(sorted.length / 2)]?.toFixed(0)} ms, worst ${sorted[sorted.length - 1]?.toFixed(0)} ms; release to settled ${(performance.now() - ending).toFixed(0)} ms`;
  };
  const canvas = ed.canvas!;
  const c = canvas.getBoundingClientRect();
  const middle = { x: c.left + c.width / 2, y: c.top + c.height * 0.35 };
  const moved = await report("move", () => canvas, middle, { x: middle.x + 40, y: middle.y + 30 });
  await new Promise((r) => setTimeout(r, 500));
  const handle = () => document.querySelectorAll(".outline .handle")[3]!;
  const h = handle().getBoundingClientRect();
  const corner = { x: h.left + h.width / 2, y: h.top + h.height / 2 };
  const scaled = await report("resize", handle, corner, { x: corner.x - 120, y: corner.y - 90 });
  return `${moved} | ${scaled}`;
}

/** Drag the fourth row up onto the top half of the first, then the first row down below the third. */
export async function demoReorder(): Promise<string> {
  // The rows are dragged in the layers panel, so it is opened if it was hidden.
  if (!panels.layersOpen) {
    panels.toggleLayers();
    await tick();
  }
  const rows = () => [...document.querySelectorAll<HTMLElement>("aside ul li[data-layer]")];
  const names = () =>
    rows()
      .slice(0, 5)
      .map((r) => r.querySelector(".name")!.textContent!.trim().split(/\s+/)[0])
      .join(", ");
  const dragRow = async (from: number, to: number, fraction: number) => {
    const [a, b] = [rows()[from]!.getBoundingClientRect(), rows()[to]!.getBoundingClientRect()];
    const at = (x: number, y: number) => ({ clientX: x, clientY: y, button: 0, bubbles: true, pointerId: 1 });
    rows()[from]!.dispatchEvent(new PointerEvent("pointerdown", at(a.left + 60, a.top + a.height / 2)));
    for (let i = 1; i <= 5; i++) window.dispatchEvent(new PointerEvent("pointermove", at(a.left + 60, a.top + ((b.top + b.height * fraction - a.top) * i) / 5)));
    window.dispatchEvent(new PointerEvent("pointerup", at(b.left + 60, b.top + b.height * fraction)));
    await new Promise((r) => setTimeout(r, 50));
  };
  const before = names();
  await dragRow(3, 0, 0.25);
  const up = names();
  await dragRow(0, 2, 0.75);
  return `rows: ${before} | 4th dragged up to the top: ${up} | then the top one dragged down: ${names()}`;
}

/**
 * Type into a text layer on the canvas as a person would: the layer found by its role (e.g.
 * "card.name") or id, the caret put at the end of its words, `keys` typed one by one (with
 * "\b" a backspace), then kept, or left open (`keep` false) for a screenshot of the caret.
 */
export async function demoType(want: { layer: string; keys: string; keep?: boolean; newText?: boolean }) {
  if (want.newText) {
    newText();
    await new Promise((r) => setTimeout(r, 800));
  }
  const found = want.newText ? ed.selected : layerBy(want.layer);
  if (!found) return;
  if (!want.newText) await editText(found.id);
  await new Promise((r) => setTimeout(r, 300));
  const box = document.querySelector<HTMLTextAreaElement>("textarea.keys");
  if (!box || !ed.typing) return;
  // The caret at the end, as a click past the last letter would put it (with no keys, the words stay selected).
  if (want.keys) {
    box.setSelectionRange(box.value.length, box.value.length);
    box.dispatchEvent(new KeyboardEvent("keydown", { key: "End" }));
  }
  for (const k of want.keys) {
    const at = box.selectionStart;
    box.value = k === "\b" ? box.value.slice(0, Math.max(0, at - 1)) + box.value.slice(box.selectionEnd) : box.value.slice(0, at) + k + box.value.slice(box.selectionEnd);
    const after = k === "\b" ? Math.max(0, at - 1) : at + k.length;
    box.setSelectionRange(after, after);
    box.dispatchEvent(new InputEvent("input", { bubbles: true }));
    await new Promise((r) => setTimeout(r, 60));
  }
  await new Promise((r) => setTimeout(r, 500));
  if (want.keep !== false) await commitText(true);
}

/**
 * Drag on the canvas with a tool, as a hand would: from one point to another, given as fractions
 * of the card's width and height (for the shape and gradient tools, or any other).
 */
export async function demoDraw(want: { tool: Tool; from: [number, number]; to: [number, number]; layer?: string }[]) {
  const canvas = ed.canvas;
  const doc = ed.doc;
  if (!canvas || !doc) return;
  for (const step of want) {
    // Not while the card is still being built: the canvas takes no input then.
    while (ed.busy) await new Promise((r) => setTimeout(r, 100));
    ed.tool = step.tool;
    // A layer to work on, by its role or id (the art, for the brushes).
    if (step.layer) select(layerBy(step.layer)?.id);
    await tick();
    const c = canvas.getBoundingClientRect();
    // A document point to the window's: through the view, then the canvas's place.
    const at = ([u, v]: [number, number]) => ({ x: c.left + ((u * doc.width - ed.view.x) * ed.view.scale) / dpr(), y: c.top + ((v * doc.height - ed.view.y) * ed.view.scale) / dpr() });
    const [from, to] = [at(step.from), at(step.to)];
    const ev = (x: number, y: number) => ({ clientX: x, clientY: y, button: 0, bubbles: true, pointerId: 9, pointerType: "mouse" });
    canvas.dispatchEvent(new PointerEvent("pointerdown", ev(from.x, from.y)));
    for (let i = 1; i <= 10; i++) {
      canvas.dispatchEvent(new PointerEvent("pointermove", ev(from.x + ((to.x - from.x) * i) / 10, from.y + ((to.y - from.y) * i) / 10)));
      await new Promise((r) => setTimeout(r, 16));
    }
    canvas.dispatchEvent(new PointerEvent("pointerup", ev(to.x, to.y)));
    await new Promise((r) => setTimeout(r, 600));
  }
  // What was done, for the screenshot.
  await new Promise((r) => setTimeout(r, 3000));
  ed.status = `History: ${ed.history?.labels.join(" · ") ?? "none"}`;
}

/**
 * Zoom to actual pixels, then jump the view sideways and keep the screen as it is drawn at the next
 * frame, before the core's answer with what came into view is back: with the smaller copy under
 * what is not drawn yet, and without. Returns two PNGs.
 */
export async function demoPan(): Promise<Uint8Array[]> {
  const shots: Uint8Array[] = [];
  const frame = () => new Promise((r) => requestAnimationFrame(r));
  const wait = (ms: number) => new Promise((r) => setTimeout(r, ms));
  for (const on of [true, false]) {
    setCopyUnder(on);
    fit();
    await wait(800);
    actualSize();
    await wait(1500);
    // Far enough that nothing now on screen was on screen before.
    for (const step of [1, 2]) {
      // Each run to a side the other has not drawn: right with the copy, left without.
      const side = (on ? 1 : -1) * (step === 1 ? 1 : -1);
      ed.view = { ...ed.view, x: ed.view.x + side * (ed.canvas!.width / ed.view.scale) * 0.9 };
      applyView();
      await frame();
      await frame();
      if (step === 1) {
        const blob = await new Promise<Blob | null>((r) => ed.canvas!.toBlob(r, "image/png"));
        shots.push(new Uint8Array(await blob!.arrayBuffer()));
      }
      await wait(1200);
    }
  }
  setCopyUnder(true);
  fit();
  return shots;
}

/**
 * Fold the layers panel and read the middle of the canvas just after it is resized, before the
 * screen is drawn: with the redraw on resize, and without. Says whether the card was there.
 */
export async function demoResize(): Promise<string> {
  const canvas = ed.canvas!;
  const wait = (ms: number) => new Promise((r) => setTimeout(r, ms));
  const results: string[] = [];
  for (const on of [true, false]) {
    setRedrawOnResize(on);
    await wait(800);
    const seen = await new Promise<number>((resolve) => {
      // Registered after the canvas's own observer, so it runs after it in the same frame.
      const watch = new ResizeObserver(() => {
        watch.disconnect();
        const ctx = canvas.getContext("2d")!;
        resolve(ctx.getImageData(Math.floor(canvas.width / 2), Math.floor(canvas.height / 2), 1, 1).data[3]!);
      });
      watch.observe(canvas);
      panels.toggleLayers();
    });
    results.push(`${on ? "with" : "without"} the redraw: ${seen ? "card shown" : "EMPTY"}`);
    await wait(800);
    panels.toggleLayers();
  }
  setRedrawOnResize(true);
  return results.join("; ");
}

/**
 * Time the everyday actions, each from the action until the window has drawn its result (the next
 * frame after the panels have updated): select a layer, open a group, hide a layer, undo, change
 * opacity, switch tools, rebuild the card. `rebuild` is the card panel's build.
 */
export async function demoUi(rebuild: () => Promise<unknown>): Promise<string> {
  const { toggle, run } = await import("./document");
  const { chooseTool } = await import("./input");
  const out: string[] = [];
  const drawn = () => new Promise((r) => requestAnimationFrame(() => r(null)));
  const time = async (name: string, action: () => unknown) => {
    await new Promise((r) => setTimeout(r, 400));
    const started = performance.now();
    await action();
    await tick();
    await drawn();
    out.push(`${name} ${Math.round(performance.now() - started)}`);
  };
  const doc = ed.doc!;
  const group = doc.root.children.find((l) => l.kind === "group" && l.children.length > 5) ?? doc.root.children[0]!;
  const shown = doc.root.children.filter((l) => l.visible);
  const target = art() ?? shown[shown.length - 1]!;
  await time("select", () => select(target.id));
  await time("select another", () => select(group.id));
  await time("open a group", () => (ed.expanded = new Set([...ed.expanded, group.id])));
  await time("hide a layer", () => toggle(target));
  await time("undo", () => run("Undo", () => ed.core!.undo()));
  await time("opacity", () => run("Opacity", () => ed.core!.execute({ type: "setLayerProps", id: target.id, props: { opacity: 0.6 } }, "Opacity")));
  await time("brush tool", () => chooseTool("brush"));
  await time("move tool", () => chooseTool("move"));
  await time("rebuild", rebuild);
  return `${out.join(" · ")} ms · ${ed.layers.length} rows in the layers list`;
}
