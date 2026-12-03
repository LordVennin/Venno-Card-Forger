/**
 * Work on a picture layer done on the native side: filling a selection, spot healing and
 * upscaling. Each result goes in as an edit, so undo covers it, and the picture's own pixels
 * are never changed (fills and healing go on layers of their own).
 */
import type { Layer } from "@cardsmith/doc";
import type { Edit } from "../lib/core";
import { native } from "../lib/native";
import * as Sel from "../lib/selection";
import { artWasMoved, refresh } from "./document";
import { base, ed, find, newId } from "./editor.svelte";

let fillSeed = 1;

/**
 * Paint over what is selected of the selected picture, made up from what is around it (the
 * spot-healing engine, so any shape and a soft edge work). The result is a layer of its own.
 */
export async function fillSelected() {
  const found = ed.active ? find(ed.active) : null;
  const { core, sel } = ed;
  if (!core || !sel || !found) return;
  const layer = found.layer;
  if (layer.kind !== "pixel" && layer.kind !== "art" && layer.kind !== "fill") {
    ed.status = "Select an image layer (a picture, the art or a fill) to fill part of.";
    return;
  }
  const [a, b, tx, c, d, ty] = layer.transform;
  if (!layer.asset || b !== 0 || c !== 0 || Math.abs(a - d) > 1e-9 || a <= 0) {
    ed.status = "A turned or stretched layer cannot be filled this way yet.";
    return;
  }
  const shape = Sel.inPicture(sel, a, tx, ty);
  ed.busy = true;
  ed.status = "Filling the selection…";
  try {
    const seed = fillSeed++;
    const made = await native.healSpot(await core.assetBytes(layer.asset), shape.mask, shape.at, shape.size, ed.fillTier, seed);
    const id = newId("fill");
    await core.addAsset(id, await native.fillImage(made.ticket), false);
    const s = a * made.scale;
    const fill = { ...base(id, "Fill"), kind: "fill", source: made.provider, params: { seed, selection: [...shape.at, ...shape.size] }, asset: id, transform: [s, 0, tx + made.x * a, 0, s, ty + made.y * a] };
    const edits: Edit[] = [{ type: "setAsset", id, asset: { kind: "image", path: `assets/${id}.png`, width: made.width, height: made.height } }, { type: "addLayer", parent: found.parent, layer: fill, index: found.index + 1 }];
    await core.execute({ type: "batch", edits }, "Fill the selection");
    await refresh();
    ed.status = `Filled the selection with ${made.provider} in ${(made.ms / 1000).toFixed(1)} s` + (made.notices.length && ed.fillTier !== "auto" ? ` (${made.notices.join("; ")})` : "");
  } catch (err) {
    ed.status = `The selection could not be filled: ${err instanceof Error ? err.message : err}`;
  } finally {
    ed.busy = false;
  }
}

/** The selected layer, if it is a picture that can be healed; says why not otherwise. */
export function healable(): (Layer & { kind: "pixel" | "art" | "fill" }) | null {
  const layer = ed.active ? find(ed.active)?.layer : null;
  if (!layer || (layer.kind !== "pixel" && layer.kind !== "art" && layer.kind !== "fill") || !layer.asset) {
    ed.status = "Select an image layer (the art, a picture or a fill) to heal.";
    return null;
  }
  const [a, b, , c, d] = layer.transform;
  if (b !== 0 || c !== 0 || Math.abs(a - d) > 1e-9 || a <= 0) {
    ed.status = "A turned or stretched layer cannot be healed yet.";
    return null;
  }
  return layer as Layer & { kind: "pixel" | "art" | "fill" };
}

/**
 * Spot healing: what was brushed over the selected picture is made again from what is around
 * it, with the fill tiers, and put on a layer of its own just above the picture (whose own
 * pixels never change). The brush's hardness gives the healed patch its soft edge.
 */
export async function heal(points: { x: number; y: number }[]) {
  const found = ed.active ? find(ed.active) : null;
  const layer = healable();
  const core = ed.core;
  if (!core || !found || !layer || !points.length) return;
  const [a, , tx, , , ty] = layer.transform;
  const hardness = ed.hardness;
  // The brushed path in the picture's own pixels, and a mask of it with room for the brush.
  const path = points.map((p) => ({ x: (p.x - tx) / a, y: (p.y - ty) / a }));
  const r = ed.size / 2 / a;
  const x0 = Math.floor(Math.min(...path.map((p) => p.x)) - r - 2);
  const y0 = Math.floor(Math.min(...path.map((p) => p.y)) - r - 2);
  const w = Math.ceil(Math.max(...path.map((p) => p.x)) + r + 2) - x0;
  const h = Math.ceil(Math.max(...path.map((p) => p.y)) + r + 2) - y0;
  const mask = document.createElement("canvas");
  [mask.width, mask.height] = [w, h];
  const ctx = mask.getContext("2d")!;
  ctx.lineCap = ctx.lineJoin = "round";
  ctx.strokeStyle = ctx.fillStyle = "#fff";
  // A soft brush: passes from wide to narrow, added up (not laid over each other, which would never
  // reach full strength), so the middle is fully healed and the soft part fades out.
  ctx.globalCompositeOperation = "lighter";
  const passes = hardness >= 0.99 ? 1 : 6;
  for (let i = 0; i < passes; i++) {
    const width = 2 * r * (1 - ((1 - hardness) * i) / passes);
    ctx.globalAlpha = 1 / passes;
    ctx.lineWidth = width;
    ctx.beginPath();
    path.forEach((p, k) => (k ? ctx.lineTo(p.x - x0, p.y - y0) : ctx.moveTo(p.x - x0, p.y - y0)));
    if (path.length === 1) ctx.lineTo(path[0]!.x - x0 + 0.01, path[0]!.y - y0);
    ctx.stroke();
  }
  const pixels = ctx.getImageData(0, 0, w, h).data;
  const shape = new Uint8Array(w * h);
  for (let i = 0; i < shape.length; i++) shape[i] = pixels[i * 4 + 3]!;
  ed.busy = true;
  ed.status = "Healing…";
  try {
    const seed = fillSeed++;
    const made = await native.healSpot(await core.assetBytes(layer.asset!), shape, [x0, y0], [w, h], ed.fillTier, seed);
    const id = newId("heal");
    await core.addAsset(id, await native.fillImage(made.ticket), false);
    const s = a * made.scale;
    const patch = { ...base(id, "Healing"), kind: "fill", source: made.provider, params: { seed, healed: [x0, y0, w, h] }, asset: id, transform: [s, 0, tx + made.x * a, 0, s, ty + made.y * a] };
    const edits: Edit[] = [{ type: "setAsset", id, asset: { kind: "image", path: `assets/${id}.png`, width: made.width, height: made.height } }, { type: "addLayer", parent: found.parent, layer: patch, index: found.index + 1 }];
    await core.execute({ type: "batch", edits }, "Spot healing");
    await refresh();
    ed.status = `Healed with ${made.provider} in ${(made.ms / 1000).toFixed(1)} s` + (made.notices.length && ed.fillTier !== "auto" ? ` (${made.notices.join("; ")})` : "");
  } catch (err) {
    ed.status = `That spot could not be healed: ${err instanceof Error ? err.message : err}`;
  } finally {
    ed.busy = false;
  }
}

/**
 * Make the selected picture four times larger with a Real-ESRGAN model: the layer gets the new
 * picture, scaled down so it shows at the same place and size, as one step (the old picture stays
 * in the document for undo). Upscaled art is filled around again, from the upscaled picture.
 */
export async function upscaleSelected() {
  const found = ed.active ? find(ed.active) : null;
  const layer = found?.layer;
  const core = ed.core;
  if (!core || !layer || (layer.kind !== "pixel" && layer.kind !== "art" && layer.kind !== "fill") || !layer.asset) return;
  const asset = layer.asset;
  ed.upscaling = "Starting…";
  const stop = await native.onUpscaleProgress((p) => {
    ed.upscaling = p.phase === "downloading" ? `Downloading the model (${Math.round(p.total / 1e6)} MB), the first time only…` : `Upscaling: ${p.done} of ${p.total} parts`;
  });
  try {
    const made = await native.upscale(await core.assetBytes(asset), ed.upscaleModel);
    const id = newId("upscaled");
    await core.addAsset(id, await native.fillImage(made.ticket), false);
    const [a, b, tx, c, d, ty] = layer.transform;
    const transform = [a / 4, b / 4, tx, c / 4, d / 4, ty];
    const edits: Edit[] = [
      { type: "setAsset", id, asset: { kind: "image", path: `assets/${id}.png`, width: made.width, height: made.height } },
      { type: "setLayerProps", id: layer.id, props: { asset: id, transform } },
    ];
    await core.execute({ type: "batch", edits }, `Upscale ${layer.name}`);
    await refresh();
    ed.status = `Upscaled ${layer.name} to ${made.width} × ${made.height} with ${made.model} in ${(made.ms / 1000).toFixed(1)} s`;
    artWasMoved(layer.id);
  } catch (err) {
    ed.status = `The picture could not be upscaled: ${err instanceof Error ? err.message : err}`;
  } finally {
    stop();
    ed.upscaling = "";
  }
}
