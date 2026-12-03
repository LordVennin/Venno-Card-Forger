/** The selection: drawing it, the magic wand, and what is done with it. */
import * as Sel from "../lib/selection";
import { run, select } from "./document";
import { ed, find, live } from "./editor.svelte";

/** The rectangle or lasso just drawn, as a selection (its edge smooth), joined to the one there is. */
export function finishShape() {
  const { selection, outline } = ed;
  if (!selection || !ed.doc) return;
  const { x, y, width, height } = selection;
  const [x0, y0, w, h] = [Math.floor(x), Math.floor(y), Math.ceil(x + width) - Math.floor(x), Math.ceil(y + height) - Math.floor(y)];
  const canvas = document.createElement("canvas");
  [canvas.width, canvas.height] = [w, h];
  const ctx = canvas.getContext("2d")!;
  ctx.fillStyle = "#fff";
  ctx.beginPath();
  if (outline && outline.length > 2) outline.forEach((p, i) => (i ? ctx.lineTo(p.x - x0, p.y - y0) : ctx.moveTo(p.x - x0, p.y - y0)));
  else ctx.rect(x - x0, y - y0, width, height);
  ctx.closePath();
  ctx.fill();
  const pixels = ctx.getImageData(0, 0, w, h).data;
  const mask = new Uint8Array(w * h);
  for (let i = 0; i < mask.length; i++) mask[i] = pixels[i * 4 + 3]!;
  ed.sel = Sel.combine(ed.sel, { x: x0, y: y0, w, h, mask }, live.selectHow);
  ed.selection = null;
  ed.outline = null;
}

/** The magic wand: what of the selected layer is the color clicked, joined to the selection there is. */
export async function wandAt(p: { x: number; y: number }, how: Sel.Combine) {
  if (!ed.core || !ed.active) {
    ed.status = "Select the layer to pick a color from first.";
    return;
  }
  try {
    const found = await ed.core.selectColor(ed.active, p.x, p.y, ed.wandTolerance, ed.wandContiguous);
    ed.sel = Sel.combine(ed.sel, found, how);
    ed.status = ed.sel ? `Selected ${ed.sel.w} × ${ed.sel.h} px` : "Nothing is selected";
  } catch (err) {
    ed.status = err instanceof Error ? err.message : String(err);
  }
}

/** Select the whole card. */
export function selectAll() {
  if (!ed.doc) return;
  ed.sel = Sel.invert(null, ed.doc.width, ed.doc.height);
  ed.selection = null;
  ed.outline = null;
}

export function deselect() {
  ed.sel = null;
  ed.selection = null;
  ed.outline = null;
}

export function invertSelection() {
  if (!ed.doc) return;
  ed.sel = Sel.invert(ed.sel, ed.doc.width, ed.doc.height);
}

export function featherSelection() {
  if (!ed.sel || !ed.doc || ed.featherBy <= 0) return;
  ed.sel = Sel.feather(ed.sel, ed.featherBy, ed.doc.width, ed.doc.height);
}

/** Erase the selected layer inside the selection, or everything of it outside: how a figure is cut out. */
export function eraseSelection(outside: boolean) {
  if (!ed.sel || !ed.active) {
    ed.status = "Select a layer and mark out an area first.";
    return;
  }
  const chosen = ed.sel;
  const id = ed.active;
  run(outside ? "Erase outside" : "Erase inside", () => ed.core!.eraseSelection(id, chosen, outside));
}

/** Copy what of the selected layer is selected onto a layer of its own just above it (Photoshop's Layer via Copy). */
export async function copySelection() {
  const found = ed.active ? find(ed.active) : null;
  if (!ed.sel || !found || !ed.core) {
    ed.status = "Select a layer and mark out an area first.";
    return;
  }
  const chosen = ed.sel;
  let made = "";
  await run("Copy to a new layer", async () => void (made = await ed.core!.copySelection(found.layer.id, chosen, `${found.layer.name} (cut out)`)));
  if (made) select(made);
}
