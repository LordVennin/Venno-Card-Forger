/**
 * The document: reading it back from the core, choosing a layer, and the edits made from the
 * layers panel, the toolbar and the canvas (each goes through the core, so undo covers it).
 */
import type { Adjustment, Effect, Layer } from "@cardsmith/doc";
import type { Edit } from "../lib/core";
import { hasNative, native } from "../lib/native";
import { changeOf, caretAt, partAt, spliceRuns, toTyped } from "../lib/textedit";
import { artMoved, buildTyped, edit, editLine, editPt, loadImages } from "./card-panel.svelte";
import { card } from "./card.svelte";
import { withCard } from "./cardpng";
import { base, ed, find, live, newId, rgb, type Typing } from "./editor.svelte";
import { dragBox, ellipsePath, rectPath } from "../lib/shapes";
import { fx } from "./effects.svelte";
import { fit, prepareSoon } from "./view";

/** Re-read the document and history from the core. */
export async function refresh() {
  if (!ed.core) return;
  const now = await ed.core.snapshot(ed.active ?? null);
  ed.doc = now.doc;
  ed.history = now.state;
  ed.fonts = now.fonts;
  if (ed.active && !find(ed.active)) ed.active = undefined;
  ed.box = ed.active ? now.box : null;
  prepareSoon();
}

export function select(id: string | undefined) {
  ed.active = id;
  ed.box = null;
  if (id && ed.core) {
    void ed.core.layerBox(id).then(
      (found) => {
        if (ed.active !== id) return;
        ed.box = found;
        if (live.drag && live.drag.id === id && !live.drag.box) live.drag.box = found;
      },
      () => {},
    );
  }
}

/** Tell the card panel the art moved, so the fill around it can follow (the panel is only there with the native side). */
export function artWasMoved(id: string) {
  if (hasNative && find(id)?.layer.role === "card.art") artMoved();
}

/** Run something that changes the document, then show the result. */
export async function run(label: string, action: () => unknown) {
  const started = performance.now();
  try {
    await action();
  } catch (err) {
    ed.status = `${label} refused: ${err instanceof Error ? err.message : err}`;
    return;
  }
  ed.status = `${label}: ${(performance.now() - started).toFixed(0)} ms`;
  await refresh();
  // A layer just shown may need a picture that has not been loaded yet.
  if (hasNative) void loadImages();
}

/** Load the chosen font files into the core. Text that was waiting for them is drawn. */
export async function loadFonts(event: Event) {
  const input = event.currentTarget as HTMLInputElement;
  const files = [...(input.files ?? [])];
  input.value = "";
  const loaded: string[] = [];
  const refused: string[] = [];
  for (const file of files) {
    const bytes = new Uint8Array(await file.arrayBuffer());
    try {
      loaded.push(...(await ed.core!.addFont(bytes)));
    } catch {
      refused.push(file.name);
    }
  }
  await refresh();
  ed.status = `Loaded ${loaded.length} font${loaded.length === 1 ? "" : "s"}` + (refused.length ? `; not usable: ${refused.join(", ")}` : "");
}

/** Write the card, drawn at full size, to a PNG file of the user's choosing. */
export async function exportPng() {
  const { core, doc } = ed;
  if (!core || !doc || ed.busy) return;
  const name = String((doc.card as { name?: string } | undefined)?.name ?? "card").replace(/[\\/:*?"<>|]/g, "") || "card";
  ed.busy = true;
  try {
    const started = performance.now();
    const path = await native.savePng(`${name}.png`, async () => {
      ed.status = "Drawing the card at full size…";
      // With the card it shows saved inside (docs/CARD_PNG.md).
      return withCard(await core.exportPng());
    });
    ed.status = path ? `Exported ${doc.width}×${doc.height} to ${path} in ${((performance.now() - started) / 1000).toFixed(1)} s` : "Export cancelled";
  } catch (err) {
    ed.status = `The card could not be exported: ${err instanceof Error ? err.message : err}`;
  } finally {
    ed.busy = false;
  }
}

/** The card panel changed the document: show what was redrawn. */
export function cardChanged() {
  return refresh();
}

/** The card panel opened a template. */
export async function cardOpened() {
  ed.active = undefined;
  await refresh();
  fit();
}

// ---- layers --------------------------------------------------------------------------

export const toggle = (layer: Layer) =>
  run(layer.visible ? "Hide" : "Show", () => ed.core!.execute({ type: "setLayerProps", id: layer.id, props: { visible: !layer.visible } }, `${layer.visible ? "Hide" : "Show"} ${layer.name}`));

export function newPaintLayer() {
  run("New paint layer", async () => (ed.active = await ed.core!.addPaintLayer("Paint")));
}

/** Put a new layer just above the selected one, or on top. */
function addLayer(layer: Record<string, unknown>, label: string, extra: Edit[] = []) {
  const above = ed.active ? find(ed.active) : null;
  const edit: Edit = { type: "addLayer", parent: above?.parent ?? ed.doc!.root.id, layer, ...(above ? { index: above.index + 1 } : {}) };
  // Selected once it exists and the list has been read again.
  return run(label, () => ed.core!.execute(extra.length ? { type: "batch", edits: [...extra, edit] } : edit, label)).then(() => select(layer.id as string));
}

export function newText() {
  const { core, doc, fonts } = ed;
  if (!core || !doc) return;
  if (!fonts.length) {
    ed.status = "Load fonts first (File › Load fonts…, or a fonts folder in Settings): a text layer needs one.";
    return;
  }
  const id = newId("text");
  const size = Math.round(doc.height / 22);
  addLayer(
    { ...base(id, "Text"), kind: "text", box: { x: doc.width * 0.15, y: doc.height * 0.45, w: doc.width * 0.7, h: size * 1.6 }, content: { runs: [{ text: "Text" }] }, style: { font: fonts.find((f) => /beleren|plantin/i.test(f)) ?? fonts[0], size, color: [0, 0, 0, 1], align: "center" }, fit: "none" },
    "New text layer",
  ).then(() => editText(id));
  ed.tool = "move";
}

/** What each kind of adjustment is called, and what a new one starts as (no change). */
export const ADJUSTMENTS: Record<Adjustment["type"], { name: string; start: Adjustment }> = {
  hueSaturation: { name: "Hue/Saturation", start: { type: "hueSaturation", hue: 0, saturation: 0, lightness: 0 } },
  brightnessContrast: { name: "Brightness/Contrast", start: { type: "brightnessContrast", brightness: 0, contrast: 0 } },
  levels: { name: "Levels", start: { type: "levels", inBlack: 0, inWhite: 1, gamma: 1, outBlack: 0, outWhite: 1 } },
};

/** A new adjustment layer just above the selected one: it changes everything beneath it. */
export function newAdjustment(type: Adjustment["type"]) {
  if (!ed.doc) return;
  const { name, start } = ADJUSTMENTS[type];
  const id = newId("adjust");
  return addLayer({ ...base(id, name), kind: "adjustment", adjustment: start }, `New ${name.toLowerCase()} layer`);
}

/** Show the selected adjustment layer doing this while a slider moves (`setAdjustment` keeps it). */
export function tryAdjustment(adjustment: Adjustment) {
  if (ed.active) tryEdit({ type: "setLayerProps", id: ed.active, props: { adjustment } });
}

export function setAdjustment(adjustment: Adjustment, label = "Adjust") {
  if (ed.active) return keepTried({ type: "setLayerProps", id: ed.active, props: { adjustment } }, label);
}

/** A shape or gradient dragged out on the canvas, made into a layer just above the selected one. */
export function finishDrawing(from: { x: number; y: number }, to: { x: number; y: number }, square: boolean) {
  const { doc } = ed;
  if (!doc) return;
  if (ed.tool === "shape") {
    const b = dragBox(from, to, square);
    if (b.width < 2 || b.height < 2) return;
    const name = ed.shapeKind === "ellipse" ? "Ellipse" : "Rectangle";
    const d = ed.shapeKind === "ellipse" ? ellipsePath(b.x, b.y, b.width, b.height) : rectPath(b.x, b.y, b.width, b.height, ed.corner);
    return addLayer({ ...base(newId("shape"), name), kind: "shape", path: { d }, fill: { type: "solid", color: rgb(ed.color) } }, `New ${name.toLowerCase()}`);
  }
  if (Math.hypot(to.x - from.x, to.y - from.y) < 2) return;
  // Over the selection's box if there is one, the whole card if not.
  const area = ed.sel ? { x: ed.sel.x, y: ed.sel.y, width: ed.sel.w, height: ed.sel.h } : { x: 0, y: 0, width: doc.width, height: doc.height };
  const stops = [
    { offset: 0, color: rgb(ed.color, 1) },
    { offset: 1, color: ed.gradientToClear ? rgb(ed.color, 0) : rgb(ed.gradientColor, 1) },
  ];
  const fill = { type: "gradient", gradient: { stops }, start: { x: from.x, y: from.y }, end: { x: to.x, y: to.y }, ...(ed.gradientRadial ? { radial: true } : {}) };
  return addLayer({ ...base(newId("gradient"), "Gradient"), kind: "shape", path: { d: rectPath(area.x, area.y, area.width, area.height) }, fill }, "New gradient");
}

export function newShape() {
  const { doc } = ed;
  if (!doc) return;
  const [w, h] = [doc.width * 0.3, doc.height * 0.12];
  const [x, y] = [(doc.width - w) / 2, (doc.height - h) / 2];
  addLayer({ ...base(newId("shape"), "Rectangle"), kind: "shape", path: { d: `M${x} ${y}L${x + w} ${y}L${x + w} ${y + h}L${x} ${y + h}Z` }, fill: { type: "solid", color: [0.5, 0.5, 0.5, 1] } }, "New rectangle");
  ed.tool = "move";
}

export async function newImage(event: Event) {
  const input = event.currentTarget as HTMLInputElement;
  const file = input.files?.[0];
  input.value = "";
  const { core, doc } = ed;
  if (!file || !core || !doc) return;
  try {
    const bytes = new Uint8Array(await file.arrayBuffer());
    const picture = await createImageBitmap(file);
    const id = newId("image");
    // At its own size unless it is bigger than the card, in the middle.
    const scale = Math.min(1, doc.width / picture.width, doc.height / picture.height);
    await core.addAsset(id, bytes, false);
    await addLayer(
      { ...base(id, file.name.replace(/\.[^.]+$/, "")), kind: "pixel", asset: id, transform: [scale, 0, Math.round((doc.width - picture.width * scale) / 2), 0, scale, Math.round((doc.height - picture.height * scale) / 2)] },
      "New image layer",
      [{ type: "setAsset", id, asset: { kind: "image", path: `assets/${id}.png`, width: picture.width, height: picture.height } }],
    );
    ed.tool = "move";
  } catch (err) {
    ed.status = `That picture could not be added: ${err instanceof Error ? err.message : err}`;
  }
}

/** Go back or forward through history to a step: `steps` undos if negative, redos if positive. */
export function travel(steps: number) {
  run(steps < 0 ? "Undo" : "Redo", async () => {
    for (let i = 0; i < Math.abs(steps); i++) await (steps < 0 ? ed.core!.undo() : ed.core!.redo());
  });
}

/** Move the selected layer one place up or down among the layers of its group. */
export function step(by: 1 | -1) {
  const found = ed.active ? find(ed.active) : null;
  if (!found) return;
  const doc = ed.doc!;
  const siblings = found.parent === doc.root.id ? doc.root.children.length : ((find(found.parent)?.layer as Layer & { kind: "group" }).children.length ?? 0);
  const index = found.index + by;
  if (index < 0 || index >= siblings) {
    ed.status = by > 0 ? "It is already the top layer of its group." : "It is already the bottom layer of its group.";
    return;
  }
  run("Reorder", () => ed.core!.execute({ type: "moveLayer", id: found.layer.id, parent: found.parent, index }, `Move ${found.layer.name} ${by > 0 ? "up" : "down"}`));
}

/** Put a layer above or below another in that one's group, or into a group at its top. */
export function moveLayer(id: string, to: string, where: "above" | "below" | "inside") {
  const [from, target] = [find(id), find(to)];
  if (!from || !target) return;
  // A group cannot go inside itself.
  if (from.layer.kind === "group" && (target.layer.id === id || find(target.layer.id, from.layer as Layer & { kind: "group" }))) {
    ed.status = "A group cannot be moved into itself.";
    return;
  }
  let parent = target.parent;
  let index: number;
  if (where === "inside" && target.layer.kind === "group") {
    parent = target.layer.id;
    index = target.layer.children.length - (from.parent === parent ? 1 : 0);
  } else {
    // The list shows the top layer first, so "above" in the list is a higher place in the group.
    // Places are counted after the layer has left its old one.
    const shift = from.parent === parent && from.index < target.index ? 1 : 0;
    index = target.index - shift + (where === "above" ? 1 : 0);
  }
  run("Reorder", () => ed.core!.execute({ type: "moveLayer", id, parent, index }, `Reorder ${from.layer.name}`));
  select(id);
}

/** Flip the selected layer left for right (`across`) or upside down, in place. */
export function flipSelected(across: boolean) {
  const id = ed.active;
  if (!id) return;
  return run(across ? "Flip left to right" : "Flip upside down", () => ed.core!.flip(id, across)).then(() => artWasMoved(id));
}

export function duplicateSelected() {
  if (!ed.active) return;
  const id = ed.active;
  run("Duplicate", async () => {
    const copy = await ed.core!.duplicate(id);
    ed.active = copy;
  });
}

export function removeSelected() {
  const found = ed.active ? find(ed.active) : null;
  if (!found) return;
  run("Delete layer", () => ed.core!.execute({ type: "removeLayer", id: found.layer.id }, `Delete ${found.layer.name}`));
}

/** Change a property of the selected layer. */
export function setProp(props: Record<string, unknown>, label: string) {
  if (!ed.active) return;
  const id = ed.active;
  run(label, () => ed.core!.execute({ type: "setLayerProps", id, props }, label));
}

// ---- edits tried before they are kept ---------------------------------------------------------

let trying = false;
let latest: { edit: Edit; then?: () => unknown; sharp?: boolean } | null = null;
let pumping = false;

/**
 * Show an edit without a step of history (a slider being dragged, words being typed); `keepTried`
 * makes the step, `dropTried` takes it back. While the core is drawing one, only the newest of
 * those asked for meanwhile is drawn next. `then` runs after it is drawn.
 */
export function tryEdit(edit: Edit, then?: () => unknown, sharp = false) {
  if (!ed.core) return;
  latest = { edit, then, sharp };
  trying = true;
  if (pumping) return;
  pumping = true;
  void (async () => {
    while (latest) {
      const now = latest;
      latest = null;
      await ed.core!.tryEdit(now.edit, !now.sharp).catch(() => {});
      await now.then?.();
    }
    pumping = false;
  })();
}

/** Keep `edit` as one step of history, along with everything tried before it. */
export async function keepTried(edit: Edit, label: string) {
  if (!ed.core) return;
  const tried = trying;
  trying = false;
  latest = null;
  if (!tried) return run(label, () => ed.core!.execute(edit, label));
  await run(label, async () => {
    await ed.core!.tryEdit(edit, false);
    await ed.core!.dragEnd(true, label);
  });
}

/** Take back what was being tried. */
export async function dropTried() {
  latest = null;
  if (!trying || !ed.core) return;
  trying = false;
  await ed.core.dragEnd(false);
  await refresh();
}

/** Set the selected layer's effects, as one step of history (with what sliders showed before it). */
export async function setEffects(effects: Effect[], label = "Layer effects") {
  const id = ed.active;
  if (id) await keepTried({ type: "setLayerProps", id, props: { effects } }, label);
}

/** Show the selected layer with these effects while a slider is dragged, without a step of history. */
export function tryEffects(effects: Effect[]) {
  const id = ed.active;
  if (id) tryEdit({ type: "setLayerProps", id, props: { effects } });
}

/** Copy the selected layer's effects, to paste onto others. */
export function copyEffects() {
  const effects = ed.selected?.effects;
  if (effects?.length) {
    fx.copied = JSON.parse(JSON.stringify(effects)) as Effect[];
    ed.status = `Copied ${effects.length} effect${effects.length === 1 ? "" : "s"}`;
  }
}

/** Put the copied effects on the selected layer, in place of its own. */
export function pasteEffects() {
  if (fx.copied) void setEffects(structuredClone(fx.copied), "Paste effects");
}

/** Open or close a group's row; with `all`, every group inside it too. */
export function fold(group: Layer, all = false) {
  const next = new Set(ed.expanded);
  const opening = !next.has(group.id);
  const each = (layer: Layer) => {
    if (layer.kind !== "group") return;
    if (opening) next.add(layer.id);
    else next.delete(layer.id);
    if (all) layer.children.forEach(each);
  };
  each(group);
  ed.expanded = next;
}

/** The ids of the groups a layer is inside, outermost first. */
export function groupsAround(id: string): string[] {
  const path: string[] = [];
  const walk = (children: Layer[]): boolean => {
    for (const layer of children) {
      if (layer.id === id) return true;
      if (layer.kind === "group") {
        path.push(layer.id);
        if (walk(layer.children)) return true;
        path.pop();
      }
    }
    return false;
  };
  return ed.doc && walk(ed.doc.root.children) ? path : [];
}

// ---- text on the canvas ---------------------------------------------------------------

const CARD_FIELDS: Record<string, string> = { "card.name": "name", "card.mana": "mana_cost", "card.type": "type_line", "card.rules": "oracle_text", "card.pt": "pt", "card.collector": "line:card.collector", "card.legal": "line:card.legal", "card.artist": "line:card.artist", "card.set": "line:card.set" };

/** A card's text that is typed on the canvas as it shows, written back into the card when done. */
const CARD_TYPED: Record<string, string> = { "card.name": "name", "card.type": "type_line", "card.pt": "pt" };
const CREDIT_ROLES = ["card.collector", "card.legal", "card.artist", "card.set"];

/**
 * Start typing into a text layer where it sits: a caret at `at` (a document point), or with all
 * of it selected. A card's rules, flavor and cost are typed as the card's fields, symbols in braces
 * ({T}, {G}) that the card draws as it is built again; its credit lines likewise.
 */
export async function editText(id: string, at?: { x: number; y: number }) {
  const layer = find(id)?.layer;
  if (!layer || layer.kind !== "text" || !ed.core) return;
  if (ed.typing) await commitText(true);
  select(id);
  const role = layer.role ?? "";
  const onCard = !!ed.doc?.card;
  const drawn = layer.content.runs.map((r) => r.text).join("");
  const carets = await ed.core.textCarets(id);
  const clicked = at && carets ? caretAt(carets, at.x, at.y) : null;
  const start = (t: Omit<Typing, "carets" | "anchor" | "focus" | "changed" | "content" | "id" | "name">, from = 0, to = [...t.text].length) => {
    ed.typing = { id, name: layer.name, content: layer.content, carets, anchor: from, focus: to, changed: false, ...t };
  };
  if (onCard && (role === "card.rules" || role === "card.mana")) {
    let source = card.texts.find((s) => s.id === id);
    if (!source) {
      // Not built in this session yet (a card opened from a file): build it to know.
      await buildTyped();
      source = card.texts.find((s) => s.id === id);
    }
    if (!source?.parts.length) {
      // Text a layout made up, or rules with their reminder text taken out: typed in the card's text instead.
      ed.focusField = CARD_FIELDS[role] ?? null;
      return;
    }
    const which = clicked === null ? 0 : partAt(source.parts, clicked);
    const part = source.parts[which]!;
    const caret = clicked === null ? null : toTyped(part.map, clicked);
    start({ kind: "source", field: part.field, text: part.text, was: part.text, map: part.map }, caret ?? 0, caret ?? [...part.text].length);
    return;
  }
  if (onCard && CREDIT_ROLES.includes(role)) {
    // The line as the card gives it, the artist's brush written as ✒: one character for each drawn one.
    const line = card.creditLines.find((l) => l.role === role)?.text ?? drawn;
    start({ kind: "line", field: role, text: line, was: line }, clicked ?? 0, clicked ?? [...line].length);
    return;
  }
  start({ kind: CARD_TYPED[role] && onCard ? "field" : "layer", field: onCard ? CARD_TYPED[role] : undefined, text: drawn, was: drawn }, clicked ?? 0, clicked ?? [...drawn].length);
}

/** Read where each caret goes in the layer being typed into, once it is drawn as it now is. */
async function readCarets(id: string) {
  const carets = await ed.core!.textCarets(id);
  if (ed.typing?.id === id) ed.typing.carets = carets;
}

/** The words typed so far: shown on the card at once, and the carets read again. */
export function typed(text: string) {
  const t = ed.typing;
  const change = t && changeOf(t.text, text);
  if (!t || !change) return;
  t.text = text;
  t.changed = true;
  const id = t.id;
  if (t.kind === "source" || t.kind === "line") {
    // Into the card, which is built again (symbols appear as their braces close).
    if (t.kind === "line") editLine(t.field!, text);
    else edit(t.field!, text);
    void buildTyped().then(() => {
      const now = ed.typing;
      if (now?.id !== id) return;
      if (now.kind === "source") now.map = card.texts.find((s) => s.id === id)?.parts.find((p) => p.field === now.field)?.map ?? now.map;
      return readCarets(id);
    });
    return;
  }
  t.content = spliceRuns(t.content, change.start, change.end, change.insert);
  tryEdit({ type: "setLayerProps", id, props: { content: JSON.parse(JSON.stringify(t.content)) } }, () => readCarets(id), true);
}

/** Stop typing: keep the words (as one step of history), or put back what was there. */
export async function commitText(keep: boolean) {
  const done = ed.typing;
  if (!done) return;
  ed.typing = null;
  if (!done.changed) return;
  if (done.kind === "source" || done.kind === "line") {
    // Already in the card as typed; put back means typing in what was there.
    if (keep) return;
    if (done.kind === "line") editLine(done.field!, done.was);
    else edit(done.field!, done.was);
    return buildTyped();
  }
  if (!keep) return dropTried();
  if (done.kind === "field") {
    await dropTried();
    if (done.field === "pt") editPt(done.text);
    else edit(done.field!, done.text);
    return;
  }
  await keepTried({ type: "setLayerProps", id: done.id, props: { content: JSON.parse(JSON.stringify(done.content)) } }, `Edit ${done.name}`);
}
