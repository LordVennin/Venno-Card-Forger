/**
 * The pointer on the canvas: painting strokes, moving, scaling and turning layers (with
 * snapping), marking out selections, healing, picking colors, panning and zooming.
 */
import type { Brush } from "../lib/core";
import type * as Sel from "../lib/selection";
import { artWasMoved, commitText, editText, finishDrawing, refresh, run, select } from "./document";
import { snapAngle } from "../lib/shapes";
import { capture, dpr, ed, find, live, type Drag, type Hand, type Tool } from "./editor.svelte";
import { heal, healable } from "./pictures";
import { deselect, finishShape, wandAt } from "./selecting";
import { refine, stagePoint, toDoc, viewChanged } from "./view";

/** Take a tool in hand, as the tool column names them. */
export function chooseTool(hand: Hand) {
  if (hand === "brush" || hand === "mixer" || hand === "smudge" || hand === "tone" || hand === "fxarea") paintMode(hand);
  else if (hand === "eraser") paintMode("erase");
  else ed.tool = hand;
}

/** Choose the paint tool's mode: brush, eraser, smudge or mixer brush. */
export function paintMode(mode: "brush" | "erase" | "smudge" | "mixer" | "tone" | "fxarea") {
  ed.tool = "paint";
  ed.fxArea = mode === "fxarea";
  ed.erase = mode === "erase";
  ed.smudging = mode === "smudge";
  ed.mixing = mode === "mixer";
  ed.toning = mode === "tone";
}

export const TONE_NAMES = { blur: "Blur", sharpen: "Sharpen", dodge: "Dodge", burn: "Burn" } as const;

let panning: { x: number; y: number } | null = null;
let strokeCore: number[] = [];
let strokeBlit: number[] = [];
/** Where a selection being drawn started, in document pixels. */
let selecting: { x: number; y: number } | null = null;

function brush(): Brush {
  const n = parseInt(ed.color.slice(1), 16);
  // The effect area: white (shown) or black (hidden) on the layer's effects mask, nothing else.
  if (ed.fxArea) return { size: ed.size, hardness: ed.hardness, opacity: ed.opacity, erase: !ed.fxShow, color: [255, 255, 255], effects: true };
  return { size: ed.size, hardness: ed.hardness, opacity: ed.opacity, erase: ed.erase, restore: ed.erase && ed.restore, color: [(n >> 16) & 255, (n >> 8) & 255, n & 255], smudge: ed.smudging && !ed.erase, strength: ed.toning ? ed.toneStrength : ed.strength, mixer: ed.mixing && !ed.erase, wet: ed.wet, load: ed.paintLoad, mix: ed.mix, ...(ed.toning && !ed.erase ? { tone: ed.toneKind } : {}) };
}

// Pointer positions arrive faster than the screen redraws. They are kept here and the core is
// asked to paint (or to move the dragged layer) once a frame, so slow redraws never pile up.
let waiting: [number, number, number][] = [];
let frame = 0;
let dragPoint: PointerEvent | null = null;

// One batch of stroke points or one drag step is with the core at a time. What arrives
// meanwhile waits here: every stroke point is kept, and only the latest drag position.
let withCore = false;
/**
 * How far a smudge or mixer stroke is falling behind the pointer, from how long its last batches
 * took: past about 24 ms a batch (more points arrive than are painted), its dabs are spaced wider,
 * up to 2.5 times, so the stroke keeps up instead of running on after the hand stops. Eased, and
 * back to 1 for each stroke.
 */
let hurry = 1;

async function onFrame() {
  frame = 0;
  const core = ed.core;
  if (!core || withCore) return;
  withCore = true;
  try {
    if (waiting.length && strokeReady) {
      const points = waiting;
      waiting = [];
      const started = performance.now();
      await core.strokeThrough(points, hurry);
      const took = performance.now() - started;
      strokeCore.push(took);
      hurry = Math.min(2.5, Math.max(1, hurry * 0.6 + (took / 24) * 0.4));
      strokeBlit.push(0);
    }
    if (dragPoint) {
      const e = dragPoint;
      dragPoint = null;
      await dragTo(e);
    }
  } finally {
    withCore = false;
  }
  if ((waiting.length && strokeReady) || dragPoint) frame ||= requestAnimationFrame(onFrame);
}

/** See everything that is waiting through to the core: before a stroke or a drag ends. */
async function flush() {
  if (frame) cancelAnimationFrame(frame);
  frame = 0;
  while (withCore) await new Promise((r) => setTimeout(r, 1));
  while ((waiting.length && strokeReady) || dragPoint) await onFrame();
}

function strokePoints(events: PointerEvent[]) {
  for (const e of events) {
    const p = toDoc(e);
    // Mice report no pressure; pens and touch do.
    (holding ?? waiting).push([p.x, p.y, e.pointerType === "mouse" ? 1 : Math.max(e.pressure, 0.05)]);
  }
  if (!holding) frame ||= requestAnimationFrame(onFrame);
}

/** The last stroke being finished (its last points painted, then ended), while that lasts. */
let ending: Promise<void> | null = null;
/** The points of a stroke begun while the last was still finishing, kept until it can begin. */
let holding: [number, number, number][] | null = null;

// ---- moving and scaling ------------------------------------------------------------

/** Add the template's reference boxes to a drag's snap lines, as the core answers for each. */
function snapLines(to: Drag) {
  for (const { layer } of ed.layers) {
    if (layer.id === to.id || !/reference/i.test(layer.name)) continue;
    void ed.core!.layerBox(layer.id).then(
      (b) => {
        if (!b) return;
        to.snapX.push(b.x, b.x + b.width / 2, b.x + b.width);
        to.snapY.push(b.y, b.y + b.height / 2, b.y + b.height);
      },
      () => {},
    );
  }
}

/** How far to nudge a box so one of its edges or its middle lands on a nearby line. */
function snap(at: number, size: number, lines: number[]): number {
  const reach = (6 * dpr()) / ed.view.scale;
  let best = 0;
  let near = reach;
  for (const line of lines) {
    for (const edge of [at, at + size / 2, at + size]) {
      if (Math.abs(line - edge) < near) {
        near = Math.abs(line - edge);
        best = line - edge;
      }
    }
  }
  return best;
}

function beginDrag(e: PointerEvent, id: string, corner?: { x: number; y: number }, turning = false) {
  const found = find(id);
  if (!found || !ed.core) return;
  if (found.layer.locked?.all || found.layer.locked?.position) {
    ed.status = `"${found.layer.name}" is locked in place.`;
    return;
  }
  // The selected layer's box is already known; the card's edges and middle snap at once,
  // and the template's reference boxes as soon as the core has said where they are.
  const b = id === ed.active ? ed.box : null;
  const doc = ed.doc!;
  const drag: Drag = { id, name: found.layer.name, from: toDoc(e), box: b, moved: false, snapX: [0, doc.width / 2, doc.width], snapY: [0, doc.height / 2, doc.height] };
  live.drag = drag;
  live.dragTimes = [];
  snapLines(drag);
  if (turning && b) drag.pivot = { x: b.x + b.width / 2, y: b.y + b.height / 2 };
  else if (corner && b) drag.anchor = { x: b.x + b.width - (corner.x - b.x), y: b.y + b.height - (corner.y - b.y) };
}

async function dragTo(e: PointerEvent) {
  const drag = live.drag;
  const core = ed.core;
  if (!drag || !core) return;
  const dragging = drag;
  const p = toDoc(e);
  let [dx, dy] = [p.x - drag.from.x, p.y - drag.from.y];
  if (!drag.moved && Math.hypot(dx, dy) * ed.view.scale < 3 * dpr()) return;
  drag.moved = true;
  let step: [number, number, number, number];
  try {
    if (drag.pivot) {
      // Turning about the middle; Shift keeps to steps of fifteen degrees.
      const angle = (q: { x: number; y: number }) => Math.atan2(q.y - drag.pivot!.y, q.x - drag.pivot!.x);
      let turn = angle(p) - angle(drag.from);
      if (e.shiftKey) turn = Math.round(turn / (Math.PI / 12)) * (Math.PI / 12);
      const [sin, cos] = [Math.sin(turn), Math.cos(turn)];
      const { x, y } = drag.pivot;
      step = [1, x - (cos * x - sin * y), y - (sin * x + cos * y), turn];
    } else if (drag.anchor && drag.box) {
      // Scaling keeps the opposite corner where it is and the layer's proportions as they are.
      const was = Math.hypot(drag.from.x - drag.anchor.x, drag.from.y - drag.anchor.y);
      const scale = Math.max(0.01, Math.hypot(p.x - drag.anchor.x, p.y - drag.anchor.y) / Math.max(was, 1));
      step = [scale, drag.anchor.x * (1 - scale), drag.anchor.y * (1 - scale), 0];
    } else {
      // Shift keeps the move to one direction; Ctrl turns snapping off.
      if (e.shiftKey) Math.abs(dx) > Math.abs(dy) ? (dy = 0) : (dx = 0);
      if (drag.box && !e.ctrlKey) {
        dx += snap(drag.box.x + dx, drag.box.width, drag.snapX);
        dy += snap(drag.box.y + dy, drag.box.height, drag.snapY);
      }
      step = [1, Math.round(dx), Math.round(dy), 0];
    }
    const started = performance.now();
    const moved = await core.dragStep(dragging.id, ...step);
    live.dragTimes.push(performance.now() - started);
    if (live.drag === dragging) ed.box = moved;
  } catch (err) {
    ed.status = err instanceof Error ? err.message : String(err);
    await core.dragEnd(false);
    if (live.drag === dragging) live.drag = null;
    void refine();
  }
}

async function endDrag(e?: PointerEvent) {
  const core = ed.core;
  if (!live.drag || !core) return;
  const done = live.drag;
  live.drag = null;
  if (done.moved) {
    ed.dragTimings = [...live.dragTimes];
    await core.dragEnd(true, `${done.pivot ? "Turn" : done.anchor ? "Scale" : "Move"} ${done.name}`);
    await refresh();
    void refine();
    artWasMoved(done.id);
  } else if (e && !done.anchor && !done.pivot) {
    // A click without a drag picks what is under the pointer.
    const p = toDoc(e);
    select((await core.hit(p.x, p.y)) ?? undefined);
  }
}

/** Let go of a drag without keeping it (Escape). */
export function cancelDrag() {
  if (!live.drag) return false;
  live.drag = null;
  dragPoint = null;
  void ed.core!.dragEnd(false).then(() => refresh()).then(() => refine());
  return true;
}

export async function nudge(dx: number, dy: number) {
  if (!ed.active || !ed.core) return;
  const id = ed.active;
  await run("Nudge", async () => {
    await ed.core!.drag(id, 1, dx, dy);
    await ed.core!.dragEnd(true, "Nudge");
  });
  void refine();
  artWasMoved(id);
}

// The move tool's handles over the canvas: a corner scales, the round one turns.

/** A handle pressed: a corner (as fractions of the box) to scale from its opposite, or none to turn. */
export function handleDown(e: PointerEvent, corner: { hx: number; hy: number } | null) {
  e.stopPropagation();
  capture(e.currentTarget as HTMLElement, e.pointerId);
  const box = ed.box!;
  if (corner) beginDrag(stagePoint(e), ed.active!, { x: box.x + corner.hx * box.width, y: box.y + corner.hy * box.height });
  else beginDrag(stagePoint(e), ed.active!, undefined, true);
}

export function handleMove(e: PointerEvent) {
  if (!live.drag) return;
  dragPoint = stagePoint(e);
  frame ||= requestAnimationFrame(onFrame);
}

export function handleUp() {
  void flush().then(() => endDrag());
}

// ---- colors ------------------------------------------------------------------------

/** The tool to go back to after picking a color from the color picker's Pick button. */
let pickReturn: Tool | null = null;
export function pickOnce() {
  if (ed.tool !== "pick") pickReturn = ed.tool;
  ed.tool = "pick";
  ed.status = "Click the card to take its color";
}

/** Take the brush color from what is on screen under the pointer. */
function pickColor(e: PointerEvent) {
  const canvas = ed.canvas;
  if (!ed.core || !canvas) return;
  const [x, y] = [Math.floor(e.offsetX * dpr()), Math.floor(e.offsetY * dpr())];
  if (x < 0 || y < 0 || x >= canvas.width || y >= canvas.height) return;
  const pixel = canvas.getContext("2d")!.getImageData(x, y, 1, 1).data;
  if (pixel[3] === 0) return;
  ed.color = "#" + [pixel[0], pixel[1], pixel[2]].map((v) => v!.toString(16).padStart(2, "0")).join("");
  ed.status = `Brush color ${ed.color}`;
  if (pickReturn) {
    ed.tool = pickReturn;
    pickReturn = null;
  }
}

/** Load the mixer brush with the part of the card under the pointer, the brush's size across. */
async function loadMixerAt(e: PointerEvent) {
  ed.loadingMixer = false;
  const p = toDoc(e);
  try {
    ed.mixerPatch = await ed.core!.loadMixer(p.x, p.y, ed.size);
    ed.status = "The mixer brush is loaded with that part of the card";
  } catch (err) {
    ed.status = err instanceof Error ? err.message : String(err);
  }
}

// ---- the canvas's own events ----------------------------------------------------------

let down = false;
let strokeReady = false;
let starting: Promise<void> | null = null;

export function pointerDown(e: PointerEvent) {
  // No text selection and no picture-dragging from the canvas. A field being typed in still
  // gives up the keyboard, as it would on a plain click.
  e.preventDefault();
  // A selection that takes in the canvas would be dragged out as a picture: let it go.
  window.getSelection()?.removeAllRanges();
  if (document.activeElement instanceof HTMLElement && document.activeElement !== document.body) document.activeElement.blur();
  const core = ed.core;
  if (!core || ed.busy) return;
  const tool = ed.tool;
  // The mixer brush is loaded from the card by Ctrl+click (or Alt+click, as in Photoshop, where the
  // desktop lets Alt through: many Linux desktops take Alt+click to move the window), or a click after Load.
  if (tool === "paint" && ed.mixing && !ed.erase && e.button === 0 && (e.ctrlKey || e.altKey || ed.loadingMixer)) {
    loadMixerAt(e);
    return;
  }
  capture(ed.canvas!, e.pointerId);
  // Space+drag pans, as in Photoshop, and so do the middle and right buttons. Alt+drag too, except
  // where Alt means something else, and where the desktop lets it through.
  if (e.button === 1 || e.button === 2 || ed.spaceHeld || (e.altKey && tool !== "select")) {
    panning = { x: e.clientX, y: e.clientY };
    return;
  }
  if (e.button !== 0) return;
  if (tool === "pick") {
    pickColor(e);
    return;
  }
  if (tool === "heal") {
    if (healable()) ed.healing = { points: [toDoc(e)] };
    return;
  }
  if (tool === "select") {
    const how: Sel.Combine = e.shiftKey ? "add" : e.ctrlKey || e.altKey ? "subtract" : "replace";
    if (ed.selectMode === "wand") {
      void wandAt(toDoc(e), how);
      return;
    }
    selecting = toDoc(e);
    live.selectHow = how;
    ed.selection = null;
    ed.outline = ed.selectMode === "lasso" ? [selecting] : null;
    return;
  }
  if (tool === "shape" || tool === "gradient") {
    const p = toDoc(e);
    ed.drawing = { from: p, to: p };
    return;
  }
  if (tool === "move") {
    if (ed.typing) void commitText(true);
    // Drag moves the selected layer wherever the pointer is; with none selected, or with Ctrl, what is under it.
    const p = toDoc(e);
    down = true;
    if (e.ctrlKey || !ed.active) {
      // What is under the pointer has to be asked for; the drag starts when the answer is in, if the button is still down.
      void core.hit(p.x, p.y).then((under) => {
        if (under) select(under);
        if (ed.active && down) beginDrag(e, ed.active);
      });
    } else {
      beginDrag(e, ed.active);
    }
    return;
  }
  if (tool === "magic") {
    if (!ed.active) {
      ed.status = "Select the layer to cut from first.";
      return;
    }
    const p = toDoc(e);
    const id = ed.active;
    void run("Magic eraser", async () => {
      const gone = await core.magicErase(id, p.x, p.y, ed.tolerance, ed.contiguous);
      if (!gone) throw new Error("nothing was that color there");
    });
    return;
  }
  if (!ed.active) {
    ed.status = "Select a layer first: the eraser works on any layer, the brush on a paint layer.";
    return;
  }
  // The stroke is begun with the core, which takes a moment; the points that arrive meanwhile
  // are kept and painted as soon as it has.
  live.painting = true;
  const id = ed.active;
  const begin = () => {
    strokeReady = false;
    strokeCore = [];
    hurry = 1;
    strokeBlit = [];
    return beginStroke(id);
  };
  if (ending) {
    // The last stroke is still being finished (a large brush can take a moment): this one's
    // points are kept aside and painted once it has begun, after that.
    holding = [];
    strokePoints([e]);
    starting = ending.then(() => {
      const kept = holding ?? [];
      holding = null;
      const started = begin();
      waiting.push(...kept);
      return started;
    });
    return;
  }
  strokePoints([e]);
  starting = begin();
}

async function beginStroke(layer: string) {
  const started = performance.now();
  const core = ed.core!;
  try {
    // Color goes on a paint layer. With any other layer selected, the brush gets a new one of its own on top;
    // a smudge gets one just above the selected layer, so it smudges that and what is beneath, not the frame over it.
    if (!ed.erase && !ed.fxArea && !layer.startsWith("paint-")) {
      const above = ed.smudging || ed.mixing || ed.toning;
      const name = ed.mixing ? "Mixer" : ed.toning ? TONE_NAMES[ed.toneKind] : "Smudge";
      layer = above ? await core.addPaintLayerAbove(name, layer) : await core.addPaintLayer("Paint");
      ed.active = layer;
      await refresh();
    }
    await core.strokeBegin(layer, brush());
    strokeReady = true;
    ed.lastStroke = `stroke start ${(performance.now() - started).toFixed(1)} ms`;
    frame ||= requestAnimationFrame(onFrame);
  } catch (err) {
    ed.status = err instanceof Error ? err.message : String(err);
    live.painting = false;
    waiting = [];
  }
}

export function pointerMove(e: PointerEvent) {
  ed.cursor = { x: e.offsetX, y: e.offsetY };
  if (ed.healing) {
    ed.healing.points = [...ed.healing.points, toDoc(e)];
    return;
  }
  const { view, doc } = ed;
  if (panning) {
    ed.view = { ...view, x: view.x - ((e.clientX - panning.x) * dpr()) / view.scale, y: view.y - ((e.clientY - panning.y) * dpr()) / view.scale };
    panning = { x: e.clientX, y: e.clientY };
    viewChanged();
  } else if (selecting && ed.outline) {
    // A lasso: the pointer's path, a point every few screen pixels.
    const p = toDoc(e);
    let outline = ed.outline;
    const last = outline[outline.length - 1]!;
    if (Math.hypot(p.x - last.x, p.y - last.y) * view.scale > 3 * dpr()) outline = ed.outline = [...outline, { x: Math.round(p.x), y: Math.round(p.y) }];
    const xs = outline.map((q) => q.x);
    const ys = outline.map((q) => q.y);
    const [x, y] = [Math.max(0, Math.min(...xs)), Math.max(0, Math.min(...ys))];
    const [x1, y1] = [Math.min(doc!.width, Math.max(...xs)), Math.min(doc!.height, Math.max(...ys))];
    ed.selection = outline.length > 2 && x1 - x > 1 && y1 - y > 1 ? { x, y, width: x1 - x, height: y1 - y } : null;
  } else if (selecting) {
    const p = toDoc(e);
    const [x, y] = [Math.max(0, Math.min(selecting.x, p.x)), Math.max(0, Math.min(selecting.y, p.y))];
    const [x1, y1] = [Math.min(doc!.width, Math.max(selecting.x, p.x)), Math.min(doc!.height, Math.max(selecting.y, p.y))];
    ed.selection = x1 - x > 1 && y1 - y > 1 ? { x: Math.round(x), y: Math.round(y), width: Math.round(x1 - x), height: Math.round(y1 - y) } : null;
  } else if (ed.drawing) {
    const p = toDoc(e);
    ed.drawing = { from: ed.drawing.from, to: e.shiftKey && ed.tool === "gradient" ? snapAngle(ed.drawing.from, p) : p, square: e.shiftKey };
  } else if (live.drag) {
    // Only the latest position matters; it is acted on once a frame.
    dragPoint = e;
    frame ||= requestAnimationFrame(onFrame);
  } else if (live.painting) {
    // Browsers batch fast pointer movement; take every point so strokes stay smooth.
    const events = e.getCoalescedEvents?.() ?? [];
    strokePoints(events.length ? events : [e]);
  }
}

export async function pointerUp(e?: PointerEvent) {
  if (ed.healing) {
    const done = ed.healing;
    ed.healing = null;
    void heal(done.points);
    return;
  }
  panning = null;
  if (ed.drawing) {
    const { from, to, square } = ed.drawing;
    ed.drawing = null;
    void finishDrawing(from, to, !!square);
    return;
  }
  if (selecting) {
    if (ed.selection) finishShape();
    // A click without a drag lets go of the selection.
    else if (live.selectHow === "replace") deselect();
  }
  selecting = null;
  down = false;
  // A stroke that is still being begun is let finish beginning, so its points have somewhere to go.
  const begun = starting;
  starting = null;
  const painting = live.painting;
  live.painting = false;
  const label = ed.erase ? (ed.restore ? "Restore" : "Eraser") : ed.smudging ? "Smudge" : ed.mixing ? "Mixer brush" : ed.toning ? TONE_NAMES[ed.toneKind] : "Brush";
  const finish = (async () => {
    await begun;
    await flush();
    await endDrag(e);
    if (!painting || !ed.core) return;
    strokeReady = false;
    await ed.core.strokeEnd(label);
    ed.timings = { core: strokeCore, blit: strokeBlit };
    await refresh();
  })();
  if (painting) ending = finish;
  await finish;
  if (ending === finish) ending = null;
}

export function wheel(e: WheelEvent) {
  e.preventDefault();
  if (!ed.core) return;
  // Alt+scroll (or Ctrl+Shift+scroll, where the desktop keeps Alt for itself) sizes the brush.
  // Some desktops turn Alt+scroll sideways, so either direction counts.
  if (e.altKey || (e.ctrlKey && e.shiftKey)) {
    const delta = e.deltaY || e.deltaX;
    if (!delta) return;
    ed.size = Math.round(Math.min(1000, Math.max(1, ed.size * Math.exp(-delta * 0.0025))));
    ed.status = `Brush size ${ed.size} px`;
    return;
  }
  // Zoom about the pointer: the document point under it stays put.
  const before = toDoc(e);
  const scale = Math.min(16, Math.max(0.02, ed.view.scale * Math.exp(-e.deltaY * 0.0015)));
  ed.view = { scale, x: before.x - (e.offsetX * dpr()) / scale, y: before.y - (e.offsetY * dpr()) / scale };
  viewChanged();
}

export function doubleClick(e: MouseEvent) {
  if (!ed.core || ed.tool !== "move") return;
  const p = toDoc(e);
  void ed.core.hit(p.x, p.y).then((hit) => void (hit && editText(hit, p)));
}

/** Wait for a drag under way (and its last steps) to finish: for the app's own check. */
export const dragging = () => live.drag !== null;
