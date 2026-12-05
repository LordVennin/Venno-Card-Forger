/**
 * The canvas and the view: starting the core, taking the frames it hands over, drawing them at
 * the view's zoom and place, and keeping the core told what is on screen.
 */
import type { Rect } from "../lib/core";
import { startCore, type FramePart } from "../lib/remote";
import { dpr, ed, live } from "./editor.svelte";

/** Start the core. Any answer means it is up; nothing is open until a template or a card is. */
export function startEditor() {
  const started = startCore(takeFrame, onDisplay);
  started
    .sampleNames()
    .then(() => {
      ed.core = started;
      if (ed.status === "Loading core…") ed.status = "Ready";
    })
    .catch((err) => (ed.status = `The core failed to load: ${err.message ?? err}`));
}

// The core hands over its frame (the real one, or a smaller copy when zoomed out) and says
// which part changed. That part is copied into a canvas of the frame's own size, kept off
// screen, and the canvas on screen draws that one scaled and moved. Panning and zooming
// are then a redraw of the canvas: the core does nothing.
// One canvas for each size of frame the core has handed over (the real one and its smaller
// copies): going back to one, the core sends only what changed in it since.
const backings = new Map<number, HTMLCanvasElement>();
let backing: HTMLCanvasElement | undefined;
let per = 1;
let painting_due = 0;
/**
 * The parts of the real frame the core has not drawn yet (or not since they changed), in document
 * pixels, as of its last answer. Zoomed in, the view moves on before the core's answer with what
 * came into view gets back: those parts show a smaller copy until then, not an empty square.
 */
let stale: [number, number, number, number][] = [];
/** Whether the smaller copy shows under the undrawn parts (off only for the demo's before-and-after). */
let copyUnder = true;
export const setCopyUnder = (on: boolean) => (copyUnder = on);

/** Take in a part of the picture the core changed, and show it. */
function takeFrame(part: FramePart) {
  let canvasFor = backings.get(part.per);
  if (!canvasFor) backings.set(part.per, (canvasFor = document.createElement("canvas")));
  if (canvasFor.width !== part.width || canvasFor.height !== part.height) {
    canvasFor.width = part.width;
    canvasFor.height = part.height;
  }
  canvasFor.getContext("2d")!.putImageData(new ImageData(new Uint8ClampedArray(part.pixels), part.at.width, part.at.height), part.at.x, part.at.y);
  painting_due ||= requestAnimationFrame(paint);
}

/**
 * The core says which of its frames is on display after every call. It can change with
 * nothing to send: zooming back out to a copy this window already has. The frame shown
 * here has to follow, or the screen keeps drawing the zoomed-in frame, which is only
 * filled in where it has been looked at.
 */
function onDisplay(shown: number, staleNow: [number, number, number, number][]) {
  if (shown === 1 && (staleNow.length || stale.length)) {
    stale = staleNow;
    painting_due ||= requestAnimationFrame(paint);
  }
  const canvasFor = backings.get(shown);
  if (!canvasFor || (backing === canvasFor && per === shown)) return;
  backing = canvasFor;
  per = shown;
  painting_due ||= requestAnimationFrame(paint);
}

/** Draw the frame onto the screen at the view's zoom and place. */
function paint() {
  painting_due = 0;
  const { canvas, view } = ed;
  if (!canvas || !backing || !backing.width) return;
  const ctx = canvas.getContext("2d")!;
  ctx.setTransform(1, 0, 0, 1, 0, 0);
  ctx.clearRect(0, 0, canvas.width, canvas.height);
  // One pixel of the frame is `per` document pixels, and a document pixel is `view.scale` screen pixels.
  const zoom = view.scale * per;
  // Smoothed when the frame is shrunk or only a little enlarged; crisp pixels when zoomed well in.
  ctx.imageSmoothingEnabled = zoom < 3;
  ctx.imageSmoothingQuality = "high";
  ctx.setTransform(zoom, 0, 0, zoom, -view.x * view.scale, -view.y * view.scale);
  if (per === 1 && stale.length && copyUnder) under(ctx);
  ctx.drawImage(backing, 0, 0);
}

/** Under the real frame, where it is not drawn yet and on screen: the sharpest smaller copy this window has. */
function under(ctx: CanvasRenderingContext2D) {
  const { canvas, view } = ed;
  let copy: HTMLCanvasElement | undefined;
  let k = 0;
  for (const [level, c] of backings) if (level > 1 && c.width && (!copy || level < k)) [copy, k] = [c, level];
  if (!copy || !canvas) return;
  // What is on screen, in document pixels.
  const [x0, y0] = [view.x, view.y];
  const [x1, y1] = [view.x + canvas.width / view.scale, view.y + canvas.height / view.scale];
  const clip = new Path2D();
  let any = false;
  for (const [x, y, w, h] of stale) {
    if (x >= x1 || y >= y1 || x + w <= x0 || y + h <= y0) continue;
    clip.rect(x, y, w, h);
    any = true;
  }
  if (!any) return;
  ctx.save();
  ctx.clip(clip);
  ctx.imageSmoothingEnabled = true;
  ctx.drawImage(copy, 0, 0, copy.width * k, copy.height * k);
  ctx.restore();
}

/** Tell the core what is on screen (so it knows what to draw, and at what size) and show it. */
/** The canvas's size when the view was last applied. */
let sized: { width: number; height: number } | null = null;
let resized = false;
/** Off only for the demo's before-and-after of folding a panel. */
let redrawOnResize = true;
export const setRedrawOnResize = (on: boolean) => (redrawOnResize = on);

export function applyView() {
  const { core, canvas, stage } = ed;
  if (!core || !canvas || !stage) return;
  const width = Math.max(1, Math.round(stage.clientWidth * dpr()));
  const height = Math.max(1, Math.round(stage.clientHeight * dpr()));
  if (canvas.width !== width || canvas.height !== height) {
    // A panel hidden or shown, or the window resized: what was in the middle stays in the middle.
    // (Not the first sizing: before it the canvas has the browser's own size, not a real one.)
    if (sized && !ed.nothingOpen) {
      const { scale, x, y } = ed.view;
      ed.view = { ...ed.view, x: x + (sized.width - width) / 2 / scale, y: y + (sized.height - height) / 2 / scale };
    }
    canvas.width = width;
    canvas.height = height;
    // Resizing a canvas wipes it, and this runs after layout, just before the screen is drawn:
    // drawn again now, not at the next frame, the card does not blink out for a frame.
    resized = redrawOnResize;
  }
  sized = { width, height };
  // Not waited for: what it changes arrives as a frame, and the picture already here is redrawn at once.
  void core.setView({ ...ed.view, width, height });
  if (resized) {
    resized = false;
    if (painting_due) cancelAnimationFrame(painting_due);
    paint();
  } else {
    painting_due ||= requestAnimationFrame(paint);
  }
  warmSoon();
  prepareSoon();
}

/** After a drag that ended zoomed in: bring the real pixels in a slice a frame, so letting go does not stall. */
export async function refine() {
  if (!ed.core) return;
  const done = await ed.core.refine(160_000);
  if (!done) requestAnimationFrame(refine);
}

// With the brush or eraser in hand and a layer selected, what a stroke on it will need is made
// ready a little at a time while nothing else is going on, so the first touch of each area does not pause.
let preparing = 0;
export function prepareSoon() {
  const turn = ++preparing;
  if (ed.tool !== "paint" || !ed.active || !ed.core) return;
  const id = ed.active;
  setTimeout(async () => {
    while (turn === preparing && !live.painting && !live.drag && !ed.busy && ed.core && ed.tool === "paint" && ed.active === id) {
      if (await ed.core.prepareStroke(id, 2).catch(() => true)) break;
    }
  }, 250);
}

// When nothing has happened for a moment, the smaller copy a drag would use is made ready.
let warming: ReturnType<typeof setTimeout> | undefined;
function warmSoon() {
  clearTimeout(warming);
  warming = setTimeout(() => !ed.busy && !live.drag && !live.painting && void ed.core?.warm(), 700);
}

// Panning and zooming arrive faster than the screen redraws: the view is set once a frame.
let view_due = 0;
export function viewChanged() {
  view_due ||= requestAnimationFrame(() => {
    view_due = 0;
    applyView();
  });
}

export function fit() {
  const { doc, stage } = ed;
  if (!doc || !stage) return;
  const [w, h] = [stage.clientWidth * dpr(), stage.clientHeight * dpr()];
  const scale = Math.min(w / doc.width, h / doc.height) * 0.94;
  ed.view = { scale, x: -(w / scale - doc.width) / 2, y: -(h / scale - doc.height) / 2 };
  applyView();
}

/** Zoom by a factor about the middle of the canvas (the zoom buttons and keys). */
export function zoomBy(factor: number) {
  const { stage, view } = ed;
  if (!stage || !ed.core) return;
  const [cx, cy] = [(stage.clientWidth * dpr()) / 2, (stage.clientHeight * dpr()) / 2];
  const [x, y] = [view.x + cx / view.scale, view.y + cy / view.scale];
  const scale = Math.min(16, Math.max(0.02, view.scale * factor));
  ed.view = { scale, x: x - cx / scale, y: y - cy / scale };
  viewChanged();
}

/** One document pixel to one pixel of the screen, about the middle of the canvas. */
export const actualSize = () => zoomBy(1 / ed.view.scale);

/** A pointer or wheel event on the canvas, in document pixels. */
export const toDoc = (e: PointerEvent | WheelEvent | MouseEvent) => ({ x: ed.view.x + (e.offsetX * dpr()) / ed.view.scale, y: ed.view.y + (e.offsetY * dpr()) / ed.view.scale });

/** A pointer event on something over the canvas, with its place measured from the stage like the canvas's own. */
export function stagePoint(e: PointerEvent): PointerEvent {
  const r = ed.stage!.getBoundingClientRect();
  return { offsetX: e.clientX - r.left, offsetY: e.clientY - r.top, shiftKey: e.shiftKey, ctrlKey: e.ctrlKey } as PointerEvent;
}

/** A document box as a place on screen, in CSS pixels. */
export const onScreen = (b: Rect) => ({ left: ((b.x - ed.view.x) * ed.view.scale) / dpr(), top: ((b.y - ed.view.y) * ed.view.scale) / dpr(), width: (b.width * ed.view.scale) / dpr(), height: (b.height * ed.view.scale) / dpr() });

/** A document point as a place on screen, in CSS pixels, for drawing paths over the canvas. */
export const pointOnScreen = (p: { x: number; y: number }) => `${((p.x - ed.view.x) * ed.view.scale) / dpr()},${((p.y - ed.view.y) * ed.view.scale) / dpr()}`;
