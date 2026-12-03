<script lang="ts">
  import type { Doc, Layer } from "@cardsmith/doc";
  import type { Brush, CoreState, Edit, Rect, Selection } from "./lib/core";
  import * as Sel from "./lib/selection";
  import { startCore, type FramePart, type RemoteCore } from "./lib/remote";
  import { hasNative, native } from "./lib/native";
  import { untrack } from "svelte";
  import CardPanel from "./CardPanel.svelte";
  import ColorPicker from "./ColorPicker.svelte";

  // The Rust core (WebAssembly) owns the document, its history and the pixels.
  // This component sends input and edits, and copies the part of the view the
  // core says has changed onto the canvas. The card panel builds cards into
  // the same document.

  let stage = $state<HTMLElement>();
  let canvas = $state<HTMLCanvasElement>();
  // The core runs in a worker of its own, so nothing it does can freeze this window. Every call
  // to it answers with a promise, and the part of the picture a call changed arrives with the answer.
  let core = $state.raw<RemoteCore>();
  let doc = $state.raw<Doc>();
  let history = $state.raw<CoreState>({ canUndo: false, canRedo: false, labels: [], redoLabels: [], warnings: [] });
  let active = $state<string>();
  let status = $state("Loading core…");
  let busy = $state(false);

  // The tool in hand: moving layers about, or painting.
  let tool = $state<"move" | "paint" | "pick" | "select" | "magic" | "heal">("move");
  // The eraser can also bring back what it took (on layers erased through a mask).
  let restore = $state(false);
  // The magic eraser: how alike a color must be to go, and whether only the part touching the click goes.
  let tolerance = $state(32);
  let contiguous = $state(true);
  // A rectangle marked out with the selection tool, in document pixels.
  let selection = $state.raw<Rect | null>(null);
  let selecting: { x: number; y: number } | null = null;
  // Drawn freehand instead: the points of the outline, in document pixels. The rectangle is then its bounds.
  /**
   * The selection: how much of each document pixel is selected (the rectangle or lasso above is only
   * the shape being drawn). How it was drawn, and how the next one joins it (Shift adds, Ctrl or Alt takes away).
   */
  let sel = $state.raw<Selection | null>(null);
  let selectMode = $state<"rect" | "lasso" | "wand">("rect");
  let selectHow: Sel.Combine = "replace";
  let wandTolerance = $state(32);
  let wandContiguous = $state(true);
  let featherBy = $state(8);
  /** No template or card is open: the core holds only its blank 1 × 1 starting document. */
  const nothingOpen = $derived(!doc || (doc.width <= 1 && doc.height <= 1 && doc.root.children.length === 0));
  /** The selection's box, for placing its overlay. */
  const selBox = $derived(sel ? Sel.bounds(sel) : null);
  let outline = $state.raw<{ x: number; y: number }[] | null>(null);
  let fillTier = $state("auto");
  let fillSeed = 1;
  // The selected layer's box, in document pixels, for the outline and handles.
  let box = $state.raw<Rect | null>(null);
  // A text layer being typed into on the canvas.
  let typing = $state<{ id: string; text: string; box: Rect; size: number } | null>(null);
  // A card field the card panel should put the cursor in (after a double-click on its text on the canvas).
  let focusField = $state<string | null>(null);
  let imageInput = $state<HTMLInputElement>();
  // The loaded fonts' names, read when the document is re-read, not every time the panel is drawn.
  let fonts = $state.raw<string[]>([]);
  // The card panel, which fetches a template's images as layers come to need them.
  let panel = $state<{ loadImages(): Promise<void>; artMoved(): void }>();

  // Brush settings. Size is in document pixels.
  let erase = $state(false);
  /** The paint tool smudges instead of painting, at this strength. */
  let smudging = $state(false);
  let strength = $state(0.5);
  /** The paint tool is the mixer brush: its settings, and the patch of the card loaded into it (none: it paints its color). */
  let mixing = $state(false);
  let wet = $state(0.5);
  let paintLoad = $state(0.5);
  let mix = $state(0.5);
  let mixerPatch = $state<{ side: number; rgba: Uint8Array } | null>(null);
  /** The next click on the card loads the mixer brush instead of painting. */
  let loadingMixer = $state(false);
  /** Choose the paint tool's mode: brush, eraser, smudge or mixer brush. */
  function paintMode(mode: "brush" | "erase" | "smudge" | "mixer") {
    tool = "paint";
    erase = mode === "erase";
    smudging = mode === "smudge";
    mixing = mode === "mixer";
  }
  let size = $state(64);
  let hardness = $state(0.8);
  let opacity = $state(1);
  let color = $state("#c81e1e");

  // What part of the document is on screen: `scale` screen pixels per document pixel.
  let view = $state({ scale: 1, x: 0, y: 0 });
  let cursor = $state<{ x: number; y: number } | null>(null);
  const dpr = () => window.devicePixelRatio || 1;

  // Frame-time readout for the acceptance test: time in the core and time to reach the screen, per pointer move.
  let timings = $state.raw<{ core: number[]; blit: number[] }>({ core: [], blit: [] });
  let lastStroke = $state("");
  const stats = (values: number[]) => {
    if (!values.length) return "–";
    const sorted = [...values].sort((a, b) => a - b);
    const at = (q: number) => sorted[Math.min(sorted.length - 1, Math.floor(sorted.length * q))]!.toFixed(1);
    return `median ${at(0.5)} · 95th ${at(0.95)} · worst ${sorted[sorted.length - 1]!.toFixed(1)} ms`;
  };

  {
    const started = startCore(takeFrame, onDisplay);
    // Any answer means the core is up. Nothing is open until a template or a card is.
    started
      .sampleNames()
      .then(() => {
        core = started;
      })
      .catch((err) => (status = `The core failed to load: ${err.message ?? err}`));
  }

  // ---- drawing ------------------------------------------------------------------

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
  function onDisplay(shown: number) {
    const canvasFor = backings.get(shown);
    if (!canvasFor || (backing === canvasFor && per === shown)) return;
    backing = canvasFor;
    per = shown;
    painting_due ||= requestAnimationFrame(paint);
  }

  /** Draw the frame onto the screen at the view's zoom and place. */
  function paint() {
    painting_due = 0;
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
    ctx.drawImage(backing, 0, 0);
  }

  /** Tell the core what is on screen (so it knows what to draw, and at what size) and show it. */
  function applyView() {
    if (!core || !canvas || !stage) return;
    const width = Math.max(1, Math.round(stage.clientWidth * dpr()));
    const height = Math.max(1, Math.round(stage.clientHeight * dpr()));
    if (canvas.width !== width || canvas.height !== height) {
      canvas.width = width;
      canvas.height = height;
    }
    // Not waited for: what it changes arrives as a frame, and the picture already here is redrawn at once.
    void core.setView({ ...view, width, height });
    painting_due ||= requestAnimationFrame(paint);
    warmSoon();
    prepareSoon();
  }

  /** After a drag that ended zoomed in: bring the real pixels in a slice a frame, so letting go does not stall. */
  async function refine() {
    if (!core) return;
    const done = await core.refine(160_000);
    if (!done) requestAnimationFrame(refine);
  }

  // With the brush or eraser in hand and a layer selected, what a stroke on it will need is made
  // ready a little at a time while nothing else is going on, so the first touch of each area does not pause.
  let preparing = 0;
  function prepareSoon() {
    const turn = ++preparing;
    if (tool !== "paint" || !active || !core) return;
    const id = active;
    setTimeout(async () => {
      while (turn === preparing && !painting && !drag && !busy && core && tool === "paint" && active === id) {
        if (await core.prepareStroke(id, 2).catch(() => true)) break;
      }
    }, 250);
  }
  $effect(() => {
    void [tool, active];
    prepareSoon();
  });

  // When nothing has happened for a moment, the smaller copy a drag would use is made ready.
  let warming: ReturnType<typeof setTimeout> | undefined;
  function warmSoon() {
    clearTimeout(warming);
    warming = setTimeout(() => !busy && !drag && !painting && void core?.warm(), 700);
  }

  // Panning and zooming arrive faster than the screen redraws: the view is set once a frame.
  let view_due = 0;
  function viewChanged() {
    view_due ||= requestAnimationFrame(() => {
      view_due = 0;
      applyView();
    });
  }

  function fit() {
    if (!doc || !stage) return;
    const [w, h] = [stage.clientWidth * dpr(), stage.clientHeight * dpr()];
    const scale = Math.min(w / doc.width, h / doc.height) * 0.94;
    view = { scale, x: -(w / scale - doc.width) / 2, y: -(h / scale - doc.height) / 2 };
    applyView();
  }

  /** Re-read the document and history from the core. */
  async function refresh() {
    if (!core) return;
    const now = await core.snapshot(active ?? null);
    doc = now.doc;
    history = now.state;
    fonts = now.fonts;
    if (active && !find(active)) active = undefined;
    box = active ? now.box : null;
    prepareSoon();
  }

  /** A layer by id, with the group it is in and its place there. */
  function find(id: string, group: Layer & { kind: "group" } = doc!.root as Layer & { kind: "group" }): { layer: Layer; parent: string; index: number } | null {
    for (const [index, layer] of group.children.entries()) {
      if (layer.id === id) return { layer, parent: group.id, index };
      if (layer.kind === "group") {
        const inner = find(id, layer);
        if (inner) return inner;
      }
    }
    return null;
  }

  function select(id: string | undefined) {
    active = id;
    box = null;
    if (id && core) {
      void core.layerBox(id).then((found) => {
        if (active !== id) return;
        box = found;
        if (drag && drag.id === id && !drag.box) drag.box = found;
      }, () => {});
    }
  }

  /** Load the chosen font files into the core. Text that was waiting for them is drawn. */
  async function loadFonts(event: Event) {
    const input = event.currentTarget as HTMLInputElement;
    const files = [...(input.files ?? [])];
    input.value = "";
    const loaded: string[] = [];
    const refused: string[] = [];
    for (const file of files) {
      const bytes = new Uint8Array(await file.arrayBuffer());
      try {
        loaded.push(...(await core!.addFont(bytes)));
      } catch {
        refused.push(file.name);
      }
    }
    await refresh();
    status = `Loaded ${loaded.length} font${loaded.length === 1 ? "" : "s"}` + (refused.length ? `; not usable: ${refused.join(", ")}` : "");
  }

  /** Write the card, drawn at full size, to a PNG file of the user's choosing. */
  async function exportPng() {
    if (!core || !doc || busy) return;
    const name = String((doc.card as { name?: string } | undefined)?.name ?? "card").replace(/[\\/:*?"<>|]/g, "") || "card";
    busy = true;
    try {
      const started = performance.now();
      const path = await native.savePng(`${name}.png`, () => {
        status = "Drawing the card at full size…";
        return core!.exportPng();
      });
      status = path ? `Exported ${doc.width}×${doc.height} to ${path} in ${((performance.now() - started) / 1000).toFixed(1)} s` : "Export cancelled";
    } catch (err) {
      status = `The card could not be exported: ${err instanceof Error ? err.message : err}`;
    } finally {
      busy = false;
    }
  }

  /** The card panel changed the document: show what was redrawn. */
  function cardChanged() {
    return refresh();
  }

  /** The card panel opened a template. */
  async function cardOpened() {
    active = undefined;
    await refresh();
    fit();
  }

  /** Run something that changes the document, then show the result. */
  async function run(label: string, action: () => unknown) {
    const started = performance.now();
    try {
      await action();
    } catch (err) {
      status = `${label} refused: ${err instanceof Error ? err.message : err}`;
      return;
    }
    status = `${label}: ${(performance.now() - started).toFixed(0)} ms`;
    await refresh();
    // A layer just shown may need a picture that has not been loaded yet.
    void panel?.loadImages();
  }

  const toggle = (layer: Layer) =>
    run(layer.visible ? "Hide" : "Show", () => core!.execute({ type: "setLayerProps", id: layer.id, props: { visible: !layer.visible } }, `${layer.visible ? "Hide" : "Show"} ${layer.name}`));

  function newPaintLayer() {
    run("New paint layer", async () => (active = await core!.addPaintLayer("Paint")));
  }

  // ---- pointer input --------------------------------------------------------------

  const toDoc = (e: PointerEvent | WheelEvent) => ({ x: view.x + (e.offsetX * dpr()) / view.scale, y: view.y + (e.offsetY * dpr()) / view.scale });

  /** A pointer event on something over the canvas, with its place measured from the stage like the canvas's own. */
  function stagePoint(e: PointerEvent): PointerEvent {
    const r = stage!.getBoundingClientRect();
    return { offsetX: e.clientX - r.left, offsetY: e.clientY - r.top, shiftKey: e.shiftKey, ctrlKey: e.ctrlKey } as PointerEvent;
  }

  let painting = false;
  let panning: { x: number; y: number } | null = null;
  let strokeCore: number[] = [];
  let strokeBlit: number[] = [];

  function brush(): Brush {
    const n = parseInt(color.slice(1), 16);
    return { size, hardness, opacity, erase, restore: erase && restore, color: [(n >> 16) & 255, (n >> 8) & 255, n & 255], smudge: smudging && !erase, strength, mixer: mixing && !erase, wet, load: paintLoad, mix };
  }

  // Pointer positions arrive faster than the screen redraws. They are kept here and the core is
  // asked to paint (or to move the dragged layer) once a frame, so slow redraws never pile up.
  let waiting: [number, number, number][] = [];
  let frame = 0;
  let dragPoint: PointerEvent | null = null;

  // One batch of stroke points or one drag step is with the core at a time. What arrives
  // meanwhile waits here: every stroke point is kept, and only the latest drag position.
  let withCore = false;

  async function onFrame() {
    frame = 0;
    if (!core || withCore) return;
    withCore = true;
    try {
      if (waiting.length && strokeReady) {
        const points = waiting;
        waiting = [];
        const started = performance.now();
        await core.strokeThrough(points);
        strokeCore.push(performance.now() - started);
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
      waiting.push([p.x, p.y, e.pointerType === "mouse" ? 1 : Math.max(e.pressure, 0.05)]);
    }
    frame ||= requestAnimationFrame(onFrame);
  }

  // ---- moving and scaling ------------------------------------------------------------

  type Drag = {
    id: string;
    name: string;
    /** Where the pointer went down, and the layer's box then, in document pixels. */
    from: { x: number; y: number };
    box: Rect | null;
    /** For a scale: the corner that stays put. */
    anchor?: { x: number; y: number };
    /** For a turn: the point turned about (the middle of the box). */
    pivot?: { x: number; y: number };
    moved: boolean;
    /** Lines to snap to: the card's edges and middle, and the template's reference boxes. */
    snapX: number[];
    snapY: number[];
  };
  let drag: Drag | null = null;
  /** How long each step of the drag under way took with the core, for the app's own check. */
  let dragTimes: number[] = [];

  /** Add the template's reference boxes to a drag's snap lines, as the core answers for each. */
  function snapLines(to: Drag) {
    for (const { layer } of layers) {
      if (layer.id === to.id || !/reference/i.test(layer.name)) continue;
      void core!.layerBox(layer.id).then((b) => {
        if (!b) return;
        to.snapX.push(b.x, b.x + b.width / 2, b.x + b.width);
        to.snapY.push(b.y, b.y + b.height / 2, b.y + b.height);
      }, () => {});
    }
  }

  /** How far to nudge a box so one of its edges or its middle lands on a nearby line. */
  function snap(at: number, size: number, lines: number[]): number {
    const reach = (6 * dpr()) / view.scale;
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
    if (!found || !core) return;
    if (found.layer.locked?.all || found.layer.locked?.position) {
      status = `"${found.layer.name}" is locked in place.`;
      return;
    }
    // The selected layer's box is already known; the card's edges and middle snap at once,
    // and the template's reference boxes as soon as the core has said where they are.
    const b = id === active ? box : null;
    drag = { id, name: found.layer.name, from: toDoc(e), box: b, moved: false, snapX: [0, doc!.width / 2, doc!.width], snapY: [0, doc!.height / 2, doc!.height] };
    snapLines(drag);
    if (turning && b) drag.pivot = { x: b.x + b.width / 2, y: b.y + b.height / 2 };
    else if (corner && b) drag.anchor = { x: b.x + b.width - (corner.x - b.x), y: b.y + b.height - (corner.y - b.y) };
  }

  async function dragTo(e: PointerEvent) {
    if (!drag || !core) return;
    const dragging = drag;
    const p = toDoc(e);
    let [dx, dy] = [p.x - drag.from.x, p.y - drag.from.y];
    if (!drag.moved && Math.hypot(dx, dy) * view.scale < 3 * dpr()) return;
    drag.moved = true;
    let step: [number, number, number, number];
    try {
      if (drag.pivot) {
        // Turning about the middle; Shift keeps to steps of fifteen degrees.
        const angle = (q: { x: number; y: number }) => Math.atan2(q.y - drag!.pivot!.y, q.x - drag!.pivot!.x);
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
      dragTimes.push(performance.now() - started);
      if (drag === dragging) box = moved;
    } catch (err) {
      status = err instanceof Error ? err.message : String(err);
      await core.dragEnd(false);
      if (drag === dragging) drag = null;
      void refine();
    }
  }

  async function endDrag(e?: PointerEvent) {
    if (!drag || !core) return;
    const done = drag;
    drag = null;
    if (done.moved) {
      await core.dragEnd(true, `${done.pivot ? "Turn" : done.anchor ? "Scale" : "Move"} ${done.name}`);
      await refresh();
      void refine();
      if (find(done.id)?.layer.role === "card.art") panel?.artMoved();
    } else if (e && !done.anchor && !done.pivot) {
      // A click without a drag picks what is under the pointer.
      const p = toDoc(e);
      select((await core.hit(p.x, p.y)) ?? undefined);
    }
  }

  async function nudge(dx: number, dy: number) {
    if (!active || !core) return;
    const id = active;
    await run("Nudge", async () => {
      await core!.drag(id, 1, dx, dy);
      await core!.dragEnd(true, "Nudge");
    });
    void refine();
    if (find(id)?.layer.role === "card.art") panel?.artMoved();
  }

  // ---- text on the canvas ---------------------------------------------------------------

  const CARD_FIELDS: Record<string, string> = { "card.name": "name", "card.mana": "mana_cost", "card.type": "type_line", "card.rules": "oracle_text", "card.pt": "pt", "card.collector": "line:card.collector", "card.legal": "line:card.legal", "card.artist": "line:card.artist", "card.set": "line:card.set" };

  /** Start typing into a text layer: a card's own text in the card panel, any other where it sits. */
  async function editText(id: string) {
    const layer = find(id)?.layer;
    if (!layer || layer.kind !== "text" || !core) return;
    select(id);
    const field = layer.role ? CARD_FIELDS[layer.role] : undefined;
    if (field && doc?.card) {
      focusField = field;
      return;
    }
    const b = (await core.layerBox(id)) ?? { x: layer.box.x, y: layer.box.y, width: layer.box.w, height: layer.box.h };
    typing = { id, text: layer.content.runs.map((r) => r.text).join(""), box: { x: Math.min(b.x, layer.box.x), y: Math.min(b.y, layer.box.y), width: Math.max(b.width, layer.box.w), height: Math.max(b.height, layer.box.h) }, size: layer.style.size };
  }

  /** Put the cursor in the box as it appears, with its words selected, ready to be typed over. */
  function takeFocus(node: HTMLTextAreaElement) {
    node.focus();
    node.select();
  }

  function commitText(keep: boolean) {
    const done = typing;
    typing = null;
    const layer = done && find(done.id)?.layer;
    if (!keep || !done || !layer || layer.kind !== "text") return;
    if (done.text === layer.content.runs.map((r) => r.text).join("")) return;
    // The new words take the look of the first run; each line is a paragraph.
    const { text: _, ...look } = layer.content.runs[0] ?? { text: "" };
    run("Edit text", () => core!.execute({ type: "setLayerProps", id: done.id, props: { content: { runs: [{ ...look, text: done.text }] } } }, `Edit ${layer.name}`));
  }

  function doubleClick(e: MouseEvent) {
    if (!core || tool !== "move") return;
    void core.hit(view.x + (e.offsetX * dpr()) / view.scale, view.y + (e.offsetY * dpr()) / view.scale).then((hit) => void (hit && editText(hit)));
  }

  // ---- new layers ---------------------------------------------------------------------

  const newId = (kind: string) => `${kind}-${Date.now().toString(36)}`;
  const base = (id: string, name: string) => ({ id, name, visible: true, opacity: 1, blend: "normal", clip: false });

  /** Put a new layer just above the selected one, or on top. */
  function addLayer(layer: Record<string, unknown>, label: string, extra: Edit[] = []) {
    const above = active ? find(active) : null;
    const edit: Edit = { type: "addLayer", parent: above?.parent ?? doc!.root.id, layer, ...(above ? { index: above.index + 1 } : {}) };
    // Selected once it exists and the list has been read again.
    return run(label, () => core!.execute(extra.length ? { type: "batch", edits: [...extra, edit] } : edit, label)).then(() => select(layer.id as string));
  }

  function newText() {
    if (!core || !doc) return;
    if (!fonts.length) {
      status = "Load fonts first (Fonts… in the card panel or the toolbar): a text layer needs one.";
      return;
    }
    const id = newId("text");
    const size = Math.round(doc.height / 22);
    addLayer(
      { ...base(id, "Text"), kind: "text", box: { x: doc.width * 0.15, y: doc.height * 0.45, w: doc.width * 0.7, h: size * 1.6 }, content: { runs: [{ text: "Text" }] }, style: { font: fonts.find((f) => /beleren|plantin/i.test(f)) ?? fonts[0], size, color: [0, 0, 0, 1], align: "center" }, fit: "none" },
      "New text layer",
    ).then(() => editText(id));
    tool = "move";
  }

  function newShape() {
    if (!doc) return;
    const [w, h] = [doc.width * 0.3, doc.height * 0.12];
    const [x, y] = [(doc.width - w) / 2, (doc.height - h) / 2];
    addLayer({ ...base(newId("shape"), "Rectangle"), kind: "shape", path: { d: `M${x} ${y}L${x + w} ${y}L${x + w} ${y + h}L${x} ${y + h}Z` }, fill: { type: "solid", color: [0.5, 0.5, 0.5, 1] } }, "New rectangle");
    tool = "move";
  }

  async function newImage(event: Event) {
    const input = event.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    input.value = "";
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
      tool = "move";
    } catch (err) {
      status = `That picture could not be added: ${err instanceof Error ? err.message : err}`;
    }
  }

  // ---- the layers list ---------------------------------------------------------------

  /** Go back or forward through history to a step: `steps` undos if negative, redos if positive. */
  function travel(steps: number) {
    run(steps < 0 ? "Undo" : "Redo", async () => {
      for (let i = 0; i < Math.abs(steps); i++) await (steps < 0 ? core!.undo() : core!.redo());
    });
  }

  // Reordering in the list: a row is picked up by its grip and dropped on another row. Done with
  // plain pointer events, because the desktop window keeps the browser's own drag and drop for itself.
  let dragged = $state<string | null>(null);
  let dropAt = $state<{ id: string; where: "above" | "below" | "inside" } | null>(null);

  // A press on a row becomes a drag once the pointer has moved a little; until then it is a
  // click, which selects. The moves and the release are listened for on the window, so the
  // drag carries on wherever the pointer goes, and the list scrolls when it nears an edge.
  let pressed: { id: string; x: number; y: number } | null = null;
  let listPanel = $state<HTMLElement>();
  let scrolling = 0;

  let opening: string | null = null;
  let openTimer: ReturnType<typeof setTimeout> | undefined;

  function rowDown(e: PointerEvent, id: string) {
    // Not from the tick box or a group's triangle, and not with a button other than the main one.
    if (e.button !== 0 || (e.target as HTMLElement).closest("input, .twisty")) return;
    pressed = { id, x: e.clientX, y: e.clientY };
    window.addEventListener("pointermove", rowMove);
    window.addEventListener("pointerup", rowUp, { once: true });
    window.addEventListener("pointercancel", rowUp, { once: true });
  }

  function rowMove(e: PointerEvent) {
    if (!pressed) return;
    if (!dragged) {
      if (Math.hypot(e.clientX - pressed.x, e.clientY - pressed.y) < 5) return;
      dragged = pressed.id;
      document.getSelection()?.removeAllRanges();
    }
    e.preventDefault();
    dropAt = rowUnder(e);
    // Resting on the lower half of a closed group opens it, so a layer can be dropped deep inside.
    const resting = dropAt?.where === "inside" && !expanded.has(dropAt.id) ? dropAt.id : null;
    if (resting !== opening) {
      clearTimeout(openTimer);
      opening = resting;
      if (resting) openTimer = setTimeout(() => dragged && opening === resting && (expanded = new Set([...expanded, resting])), 600);
    }
    // Near the top or bottom of the panel: scroll, faster the nearer the edge.
    cancelAnimationFrame(scrolling);
    const panel = listPanel?.getBoundingClientRect();
    if (!panel || !listPanel) return;
    const speed = e.clientY < panel.top + 40 ? -(panel.top + 40 - e.clientY) / 3 : e.clientY > panel.bottom - 40 ? (e.clientY - (panel.bottom - 40)) / 3 : 0;
    if (!speed) return;
    const [x, y] = [e.clientX, e.clientY];
    const scroll = () => {
      if (!dragged || !listPanel) return;
      listPanel.scrollTop += Math.max(-24, Math.min(24, speed));
      dropAt = rowUnder({ clientX: x, clientY: y } as PointerEvent);
      scrolling = requestAnimationFrame(scroll);
    };
    scrolling = requestAnimationFrame(scroll);
  }

  function rowUp() {
    window.removeEventListener("pointermove", rowMove);
    window.removeEventListener("pointerup", rowUp);
    window.removeEventListener("pointercancel", rowUp);
    cancelAnimationFrame(scrolling);
    clearTimeout(openTimer);
    opening = null;
    pressed = null;
    if (dragged) {
      // The click that ends a drag is not a click on the row.
      suppressClick = true;
      setTimeout(() => (suppressClick = false), 0);
      dropLayer();
    }
  }
  let suppressClick = false;

  function rowUnder(e: PointerEvent): { id: string; where: "above" | "below" | "inside" } | null {
    const row = (document.elementFromPoint(e.clientX, e.clientY) as HTMLElement | null)?.closest<HTMLElement>("li[data-layer]");
    if (!row || row.dataset.layer === dragged) return null;
    const r = row.getBoundingClientRect();
    const lower = e.clientY > r.top + r.height / 2;
    // The lower half of a group's row means "into the group".
    return { id: row.dataset.layer!, where: lower ? (row.dataset.kind === "group" ? "inside" : "below") : "above" };
  }

  /** Put the dragged layer above or below another in that one's group, or into a group at its top. */
  function dropLayer() {
    const [from, target] = [dragged && find(dragged), dropAt && find(dropAt.id)];
    const [id, where] = [dragged, dropAt?.where];
    dragged = null;
    dropAt = null;
    if (!from || !target || !id || !where) return;
    // A group cannot go inside itself.
    if (from.layer.kind === "group" && (target.layer.id === id || find(target.layer.id, from.layer as Layer & { kind: "group" }))) {
      status = "A group cannot be moved into itself.";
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
    run("Reorder", () => core!.execute({ type: "moveLayer", id, parent, index }, `Reorder ${from.layer.name}`));
    select(id);
  }

  /** Move the selected layer one place up or down among the layers of its group. */
  function step(by: 1 | -1) {
    const found = active ? find(active) : null;
    if (!found) return;
    const siblings = found.parent === doc!.root.id ? doc!.root.children.length : ((find(found.parent)?.layer as Layer & { kind: "group" }).children.length ?? 0);
    const index = found.index + by;
    if (index < 0 || index >= siblings) {
      status = by > 0 ? "It is already the top layer of its group." : "It is already the bottom layer of its group.";
      return;
    }
    run("Reorder", () => core!.execute({ type: "moveLayer", id: found.layer.id, parent: found.parent, index }, `Move ${found.layer.name} ${by > 0 ? "up" : "down"}`));
  }

  /** Switch one of the selected layer's effects on or off, or change one of its numbers. */
  function setEffect(index: number, change: Record<string, unknown>) {
    if (!selected?.effects) return;
    const effects = selected.effects.map((effect, i) => (i === index ? { ...effect, ...change } : effect));
    setProp({ effects }, "Layer effect");
  }
  const EFFECT_NAMES: Record<string, string> = { colorOverlay: "Color overlay", gradientOverlay: "Gradient overlay", stroke: "Stroke", dropShadow: "Drop shadow", innerShadow: "Inner shadow", outerGlow: "Outer glow", bevel: "Bevel" };

  /**
   * Paint over the selected rectangle of the selected layer's picture, made up from what is
   * around it. The patch goes on a layer of its own just above, so the picture itself is untouched.
   */
  /**
   * Paint over what is selected of the selected picture, made up from what is around it (the
   * spot-healing engine, so any shape and a soft edge work). The result is a layer of its own.
   */
  async function fillSelected() {
    const found = active ? find(active) : null;
    if (!core || !sel || !found) return;
    const layer = found.layer;
    if (layer.kind !== "pixel" && layer.kind !== "art" && layer.kind !== "fill") {
      status = "Select an image layer (a picture, the art or a fill) to fill part of.";
      return;
    }
    const [a, b, tx, c, d, ty] = layer.transform;
    if (!layer.asset || b !== 0 || c !== 0 || Math.abs(a - d) > 1e-9 || a <= 0) {
      status = "A turned or stretched layer cannot be filled this way yet.";
      return;
    }
    const shape = Sel.inPicture(sel, a, tx, ty);
    busy = true;
    status = "Filling the selection…";
    try {
      const seed = fillSeed++;
      const made = await native.healSpot(await core.assetBytes(layer.asset), shape.mask, shape.at, shape.size, fillTier, seed);
      const id = newId("fill");
      await core.addAsset(id, await native.fillImage(made.ticket), false);
      const s = a * made.scale;
      const fill = { ...base(id, "Fill"), kind: "fill", source: made.provider, params: { seed, selection: [...shape.at, ...shape.size] }, asset: id, transform: [s, 0, tx + made.x * a, 0, s, ty + made.y * a] };
      const edits: Edit[] = [{ type: "setAsset", id, asset: { kind: "image", path: `assets/${id}.png`, width: made.width, height: made.height } }, { type: "addLayer", parent: found.parent, layer: fill, index: found.index + 1 }];
      await core.execute({ type: "batch", edits }, "Fill the selection");
      await refresh();
      status = `Filled the selection with ${made.provider} in ${(made.ms / 1000).toFixed(1)} s` + (made.notices.length && fillTier !== "auto" ? ` (${made.notices.join("; ")})` : "");
    } catch (err) {
      status = `The selection could not be filled: ${err instanceof Error ? err.message : err}`;
    } finally {
      busy = false;
    }
  }

  // ---- spot healing ----------------------------------------------------------------

  /** A heal being brushed: the pointer's path in document pixels, shown over the card until it is let go. */
  let healing = $state<{ points: { x: number; y: number }[] } | null>(null);

  /** The selected layer, if it is a picture that can be healed; says why not otherwise. */
  function healable(): (Layer & { kind: "pixel" | "art" | "fill" }) | null {
    const layer = active ? find(active)?.layer : null;
    if (!layer || (layer.kind !== "pixel" && layer.kind !== "art" && layer.kind !== "fill") || !layer.asset) {
      status = "Select an image layer (the art, a picture or a fill) to heal.";
      return null;
    }
    const [a, b, , c, d] = layer.transform;
    if (b !== 0 || c !== 0 || Math.abs(a - d) > 1e-9 || a <= 0) {
      status = "A turned or stretched layer cannot be healed yet.";
      return null;
    }
    return layer as Layer & { kind: "pixel" | "art" | "fill" };
  }

  /**
   * Spot healing: what was brushed over the selected picture is made again from what is around
   * it, with the fill tiers, and put on a layer of its own just above the picture (whose own
   * pixels never change). The brush's hardness gives the healed patch its soft edge.
   */
  async function heal(points: { x: number; y: number }[]) {
    const found = active ? find(active) : null;
    const layer = healable();
    if (!core || !found || !layer || !points.length) return;
    const [a, , tx, , , ty] = layer.transform;
    // The brushed path in the picture's own pixels, and a mask of it with room for the brush.
    const path = points.map((p) => ({ x: (p.x - tx) / a, y: (p.y - ty) / a }));
    const r = size / 2 / a;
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
    busy = true;
    status = "Healing…";
    try {
      const seed = fillSeed++;
      const made = await native.healSpot(await core.assetBytes(layer.asset!), shape, [x0, y0], [w, h], fillTier, seed);
      const id = newId("heal");
      await core.addAsset(id, await native.fillImage(made.ticket), false);
      const s = a * made.scale;
      const patch = { ...base(id, "Healing"), kind: "fill", source: made.provider, params: { seed, healed: [x0, y0, w, h] }, asset: id, transform: [s, 0, tx + made.x * a, 0, s, ty + made.y * a] };
      const edits: Edit[] = [{ type: "setAsset", id, asset: { kind: "image", path: `assets/${id}.png`, width: made.width, height: made.height } }, { type: "addLayer", parent: found.parent, layer: patch, index: found.index + 1 }];
      await core.execute({ type: "batch", edits }, "Spot healing");
      await refresh();
      status = `Healed with ${made.provider} in ${(made.ms / 1000).toFixed(1)} s` + (made.notices.length && fillTier !== "auto" ? ` (${made.notices.join("; ")})` : "");
    } catch (err) {
      status = `That spot could not be healed: ${err instanceof Error ? err.message : err}`;
    } finally {
      busy = false;
    }
  }

  // ---- upscaling ----------------------------------------------------------------------

  let upscaleModel = $state("fast");
  /** What an upscale under way is doing, for the panel; empty when none is. */
  let upscaling = $state("");

  /**
   * Make the selected picture four times larger with a Real-ESRGAN model: the layer gets the new
   * picture, scaled down so it shows at the same place and size, as one step (the old picture stays
   * in the document for undo). Upscaled art is filled around again, from the upscaled picture.
   */
  async function upscaleSelected() {
    const found = active ? find(active) : null;
    const layer = found?.layer;
    if (!core || !layer || (layer.kind !== "pixel" && layer.kind !== "art" && layer.kind !== "fill") || !layer.asset) return;
    const asset = layer.asset;
    upscaling = "Starting…";
    const stop = await native.onUpscaleProgress((p) => {
      upscaling = p.phase === "downloading" ? `Downloading the model (${Math.round(p.total / 1e6)} MB), the first time only…` : `Upscaling: ${p.done} of ${p.total} parts`;
    });
    try {
      const made = await native.upscale(await core.assetBytes(asset), upscaleModel);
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
      status = `Upscaled ${layer.name} to ${made.width} × ${made.height} with ${made.model} in ${(made.ms / 1000).toFixed(1)} s`;
      if (layer.role === "card.art") panel?.artMoved();
    } catch (err) {
      status = `The picture could not be upscaled: ${err instanceof Error ? err.message : err}`;
    } finally {
      stop();
      upscaling = "";
    }
  }

  /** The rectangle or lasso just drawn, as a selection (its edge smooth), joined to the one there is. */
  function finishShape() {
    if (!selection || !doc) return;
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
    sel = Sel.combine(sel, { x: x0, y: y0, w, h, mask }, selectHow);
    selection = null;
    outline = null;
  }

  /** The magic wand: what of the selected layer is the color clicked, joined to the selection there is. */
  async function wandAt(p: { x: number; y: number }, how: Sel.Combine) {
    if (!core || !active) {
      status = "Select the layer to pick a color from first.";
      return;
    }
    try {
      const found = await core.selectColor(active, p.x, p.y, wandTolerance, wandContiguous);
      sel = Sel.combine(sel, found, how);
      status = sel ? `Selected ${sel.w} × ${sel.h} px` : "Nothing is selected";
    } catch (err) {
      status = err instanceof Error ? err.message : String(err);
    }
  }

  function deselect() {
    sel = null;
    selection = null;
    outline = null;
  }

  function invertSelection() {
    if (!doc) return;
    sel = Sel.invert(sel, doc.width, doc.height);
  }

  function featherSelection() {
    if (!sel || !doc || featherBy <= 0) return;
    sel = Sel.feather(sel, featherBy, doc.width, doc.height);
  }

  /** Erase the selected layer inside the selection, or everything of it outside: how a figure is cut out. */
  function eraseSelection(outside: boolean) {
    if (!sel || !active) {
      status = "Select a layer and mark out an area first.";
      return;
    }
    const chosen = sel;
    run(outside ? "Erase outside" : "Erase inside", () => core!.eraseSelection(active!, chosen, outside));
  }

  /** Copy what of the selected layer is selected onto a layer of its own just above it (Photoshop's Layer via Copy). */
  async function copySelection() {
    const found = active ? find(active) : null;
    if (!sel || !found || !core) {
      status = "Select a layer and mark out an area first.";
      return;
    }
    const chosen = sel;
    let made = "";
    await run("Copy to a new layer", async () => void (made = await core!.copySelection(found.layer.id, chosen, `${found.layer.name} (cut out)`)));
    if (made) select(made);
  }

  // The selection drawn over the card: tinted inside, its edge marked.
  function drawSelection(node: HTMLCanvasElement, s: Selection) {
    const draw = (s: Selection) => {
      [node.width, node.height] = [s.w, s.h];
      const image = new ImageData(s.w, s.h);
      const m = s.mask;
      for (let y = 0; y < s.h; y++) {
        for (let x = 0; x < s.w; x++) {
          const i = y * s.w + x;
          const v = m[i]!;
          if (!v) continue;
          const on = v >= 128;
          const edge = on && (x === 0 || y === 0 || x === s.w - 1 || y === s.h - 1 || m[i - 1]! < 128 || m[i + 1]! < 128 || m[i - s.w]! < 128 || m[i + s.w]! < 128);
          const o = i * 4;
          if (edge) image.data.set([255, 255, 255, 255], o);
          else image.data.set([70, 140, 255, Math.round(v * 0.3)], o);
        }
      }
      node.getContext("2d")!.putImageData(image, 0, 0);
    };
    draw(s);
    return { update: draw };
  }

  /** Load the mixer brush with the part of the card under the pointer, the brush's size across. */
  async function loadMixerAt(e: PointerEvent) {
    loadingMixer = false;
    const p = toDoc(e);
    try {
      mixerPatch = await core!.loadMixer(p.x, p.y, size);
      status = "The mixer brush is loaded with that part of the card";
    } catch (err) {
      status = err instanceof Error ? err.message : String(err);
    }
  }

  /** Draw a loaded patch into its little canvas in the toolbar. */
  function drawPatch(node: HTMLCanvasElement, patch: { side: number; rgba: Uint8Array }) {
    const draw = (p: { side: number; rgba: Uint8Array }) => {
      node.width = node.height = p.side;
      node.getContext("2d")?.putImageData(new ImageData(new Uint8ClampedArray(p.rgba), p.side, p.side), 0, 0);
    };
    draw(patch);
    return { update: draw };
  }

  /** The tool to go back to after picking a color from the color picker's Pick button. */
  let pickReturn: typeof tool | null = null;
  function pickOnce() {
    if (tool !== "pick") pickReturn = tool;
    tool = "pick";
    status = "Click the card to take its color";
  }

  /** Take the brush color from what is on screen under the pointer. */
  function pickColor(e: PointerEvent) {
    if (!core || !canvas) return;
    const [x, y] = [Math.floor(e.offsetX * dpr()), Math.floor(e.offsetY * dpr())];
    if (x < 0 || y < 0 || x >= canvas.width || y >= canvas.height) return;
    const pixel = canvas.getContext("2d")!.getImageData(x, y, 1, 1).data;
    if (pixel[3] === 0) return;
    color = "#" + [pixel[0], pixel[1], pixel[2]].map((v) => v!.toString(16).padStart(2, "0")).join("");
    status = `Brush color ${color}`;
    if (pickReturn) {
      tool = pickReturn;
      pickReturn = null;
    }
  }

  // The menu a right-click on a layer's row opens.
  let menu = $state<{ x: number; y: number; id: string } | null>(null);
  const menuLayer = $derived(menu && doc ? (find(menu.id)?.layer ?? null) : null);
  /** Do one of the menu's actions on its layer, which the right-click selected. */
  function fromMenu(action: () => unknown) {
    menu = null;
    action();
  }

  function duplicateSelected() {
    if (!active) return;
    const id = active;
    run("Duplicate", async () => {
      const copy = await core!.duplicate(id);
      active = copy;
    });
  }

  function removeSelected() {
    const found = active ? find(active) : null;
    if (!found) return;
    run("Delete layer", () => core!.execute({ type: "removeLayer", id: found.layer.id }, `Delete ${found.layer.name}`));
  }

  /** Change a property of the selected layer. */
  function setProp(props: Record<string, unknown>, label: string) {
    if (!active) return;
    run(label, () => core!.execute({ type: "setLayerProps", id: active!, props }, label));
  }

  const selected = $derived(active && doc ? (find(active)?.layer ?? null) : null);
  const hex = (c: number[]) => "#" + c.slice(0, 3).map((v) => Math.round(v * 255).toString(16).padStart(2, "0")).join("");
  const rgb = (h: string, a = 1) => [parseInt(h.slice(1, 3), 16) / 255, parseInt(h.slice(3, 5), 16) / 255, parseInt(h.slice(5, 7), 16) / 255, a];
  /** A document box as a place on screen, in CSS pixels. */
  const onScreen = (b: Rect) => ({ left: ((b.x - view.x) * view.scale) / dpr(), top: ((b.y - view.y) * view.scale) / dpr(), width: (b.width * view.scale) / dpr(), height: (b.height * view.scale) / dpr() });

  /** Keep a pointer's moves coming here; a pointer already gone (or a made-up one) cannot be held, and the drag goes on without. */
  function capture(el: Element, pointer: number) {
    try {
      el.setPointerCapture(pointer);
    } catch {}
  }

  function pointerDown(e: PointerEvent) {
    // No text selection and no picture-dragging from the canvas. A field being typed in still
    // gives up the keyboard, as it would on a plain click.
    e.preventDefault();
    // A selection that takes in the canvas would be dragged out as a picture: let it go.
    window.getSelection()?.removeAllRanges();
    if (document.activeElement instanceof HTMLElement && document.activeElement !== document.body) document.activeElement.blur();
    if (!core || busy) return;
    // The mixer brush is loaded from the card by Ctrl+click (or Alt+click, as in Photoshop, where the
    // desktop lets Alt through: many Linux desktops take Alt+click to move the window), or a click after Load.
    if (tool === "paint" && mixing && !erase && e.button === 0 && (e.ctrlKey || e.altKey || loadingMixer)) {
      loadMixerAt(e);
      return;
    }
    capture(canvas!, e.pointerId);
    // Space+drag pans, as in Photoshop, and so do the middle and right buttons. Alt+drag too, except where
    // Alt means something else, and where the desktop lets it through.
    if (e.button === 1 || e.button === 2 || spaceHeld || (e.altKey && tool !== "select")) {
      panning = { x: e.clientX, y: e.clientY };
      return;
    }
    if (e.button !== 0) return;
    if (tool === "pick") {
      pickColor(e);
      return;
    }
    if (tool === "heal") {
      if (healable()) healing = { points: [toDoc(e)] };
      return;
    }
    if (tool === "select") {
      const how: Sel.Combine = e.shiftKey ? "add" : e.ctrlKey || e.altKey ? "subtract" : "replace";
      if (selectMode === "wand") {
        void wandAt(toDoc(e), how);
        return;
      }
      selecting = toDoc(e);
      selectHow = how;
      selection = null;
      outline = selectMode === "lasso" ? [selecting] : null;
      return;
    }
    if (tool === "move") {
      if (typing) commitText(true);
      // Drag moves the selected layer wherever the pointer is; with none selected, or with Ctrl, what is under it.
      const p = toDoc(e);
      down = true;
      if (e.ctrlKey || !active) {
        // What is under the pointer has to be asked for; the drag starts when the answer is in, if the button is still down.
        void core.hit(p.x, p.y).then((under) => {
          if (under) select(under);
          if (active && down) beginDrag(e, active);
        });
      } else {
        beginDrag(e, active);
      }
      return;
    }
    if (tool === "magic") {
      if (!active) {
        status = "Select the layer to cut from first.";
        return;
      }
      const p = toDoc(e);
      const id = active;
      void run("Magic eraser", async () => {
        const gone = await core!.magicErase(id, p.x, p.y, tolerance, contiguous);
        if (!gone) throw new Error("nothing was that color there");
      });
      return;
    }
    if (!active) {
      status = "Select a layer first: the eraser works on any layer, the brush on a paint layer.";
      return;
    }
    // The stroke is begun with the core, which takes a moment; the points that arrive meanwhile
    // are kept and painted as soon as it has.
    painting = true;
    strokeReady = false;
    strokeCore = [];
    strokeBlit = [];
    strokePoints([e]);
    starting = beginStroke(active);
  }

  let down = false;
  let strokeReady = false;
  let starting: Promise<void> | null = null;

  async function beginStroke(layer: string) {
    const started = performance.now();
    try {
      // Color goes on a paint layer. With any other layer selected, the brush gets a new one of its own on top;
      // a smudge gets one just above the selected layer, so it smudges that and what is beneath, not the frame over it.
      if (!erase && !layer.startsWith("paint-")) {
        layer = smudging || mixing ? await core!.addPaintLayerAbove(mixing ? "Mixer" : "Smudge", layer) : await core!.addPaintLayer("Paint");
        active = layer;
        await refresh();
      }
      await core!.strokeBegin(layer, brush());
      strokeReady = true;
      lastStroke = `stroke start ${(performance.now() - started).toFixed(1)} ms`;
      frame ||= requestAnimationFrame(onFrame);
    } catch (err) {
      status = err instanceof Error ? err.message : String(err);
      painting = false;
      waiting = [];
    }
  }

  function pointerMove(e: PointerEvent) {
    cursor = { x: e.offsetX, y: e.offsetY };
    if (healing) {
      healing.points = [...healing.points, toDoc(e)];
      return;
    }
    if (panning) {
      view = { ...view, x: view.x - ((e.clientX - panning.x) * dpr()) / view.scale, y: view.y - ((e.clientY - panning.y) * dpr()) / view.scale };
      panning = { x: e.clientX, y: e.clientY };
      viewChanged();
    } else if (selecting && outline) {
      // A lasso: the pointer's path, a point every few screen pixels.
      const p = toDoc(e);
      const last = outline[outline.length - 1]!;
      if (Math.hypot(p.x - last.x, p.y - last.y) * view.scale > 3 * dpr()) outline = [...outline, { x: Math.round(p.x), y: Math.round(p.y) }];
      const xs = outline.map((q) => q.x);
      const ys = outline.map((q) => q.y);
      const [x, y] = [Math.max(0, Math.min(...xs)), Math.max(0, Math.min(...ys))];
      const [x1, y1] = [Math.min(doc!.width, Math.max(...xs)), Math.min(doc!.height, Math.max(...ys))];
      selection = outline.length > 2 && x1 - x > 1 && y1 - y > 1 ? { x, y, width: x1 - x, height: y1 - y } : null;
    } else if (selecting) {
      const p = toDoc(e);
      const [x, y] = [Math.max(0, Math.min(selecting.x, p.x)), Math.max(0, Math.min(selecting.y, p.y))];
      const [x1, y1] = [Math.min(doc!.width, Math.max(selecting.x, p.x)), Math.min(doc!.height, Math.max(selecting.y, p.y))];
      selection = x1 - x > 1 && y1 - y > 1 ? { x: Math.round(x), y: Math.round(y), width: Math.round(x1 - x), height: Math.round(y1 - y) } : null;
    } else if (drag) {
      // Only the latest position matters; it is acted on once a frame.
      dragPoint = e;
      frame ||= requestAnimationFrame(onFrame);
    } else if (painting) {
      // Browsers batch fast pointer movement; take every point so strokes stay smooth.
      const events = e.getCoalescedEvents?.() ?? [];
      strokePoints(events.length ? events : [e]);
    }
  }

  async function pointerUp(e?: PointerEvent) {
    if (healing) {
      const done = healing;
      healing = null;
      void heal(done.points);
      return;
    }
    panning = null;
    if (selecting) {
      if (selection) finishShape();
      // A click without a drag lets go of the selection.
      else if (selectHow === "replace") deselect();
    }
    selecting = null;
    down = false;
    // A stroke that is still being begun is let finish beginning, so its points have somewhere to go.
    await starting;
    starting = null;
    await flush();
    await endDrag(e);
    if (!painting || !core) return;
    painting = false;
    strokeReady = false;
    await core.strokeEnd(erase ? (restore ? "Restore" : "Eraser") : smudging ? "Smudge" : mixing ? "Mixer brush" : "Brush");
    timings = { core: strokeCore, blit: strokeBlit };
    await refresh();
  }

  function wheel(e: WheelEvent) {
    e.preventDefault();
    if (!core) return;
    // Zoom about the pointer: the document point under it stays put.
    const before = toDoc(e);
    const scale = Math.min(16, Math.max(0.02, view.scale * Math.exp(-e.deltaY * 0.0015)));
    view = { scale, x: before.x - (e.offsetX * dpr()) / scale, y: before.y - (e.offsetY * dpr()) / scale };
    viewChanged();
  }

  /** Space is held: a drag on the canvas pans, whatever the tool. */
  let spaceHeld = $state(false);

  function keyUp(e: KeyboardEvent) {
    if (e.key === " ") spaceHeld = false;
  }

  function key(e: KeyboardEvent) {
    if (e.target instanceof HTMLInputElement && e.target.type !== "range" && e.target.type !== "checkbox") return;
    if (e.target instanceof HTMLTextAreaElement || e.target instanceof HTMLSelectElement) return;
    if (e.key === " ") {
      // Not a click on whatever button has the focus.
      e.preventDefault();
      spaceHeld = true;
      return;
    }
    const mod = e.ctrlKey || e.metaKey;
    if (mod && e.key.toLowerCase() === "z") {
      e.preventDefault();
      if (e.shiftKey) run("Redo", () => core!.redo());
      else run("Undo", () => core!.undo());
    } else if (mod && e.key.toLowerCase() === "y") {
      e.preventDefault();
      run("Redo", () => core!.redo());
    } else if (mod && (e.key === "]" || e.key === "[")) {
      e.preventDefault();
      step(e.key === "]" ? 1 : -1);
    } else if (mod && e.key.toLowerCase() === "j") {
      e.preventDefault();
      // With a selection, Photoshop's Layer via Copy; without, the whole layer.
      if (sel) void copySelection();
      else duplicateSelected();
    } else if (e.key === "Escape" && drag) {
      drag = null;
      dragPoint = null;
      void core!.dragEnd(false).then(() => refresh()).then(() => refine());
    } else if (mod && e.key.toLowerCase() === "d" && sel) {
      e.preventDefault();
      deselect();
    } else if (mod && e.shiftKey && e.key.toLowerCase() === "i") {
      e.preventDefault();
      invertSelection();
    } else if ((e.key === "Delete" || e.key === "Backspace") && active && sel) {
      e.preventDefault();
      eraseSelection(false);
    } else if ((e.key === "Delete" || e.key === "Backspace") && active && tool === "move") {
      e.preventDefault();
      removeSelected();
    } else if (e.key.startsWith("Arrow") && active && tool === "move") {
      e.preventDefault();
      const step = e.shiftKey ? 10 : 1;
      nudge(e.key === "ArrowLeft" ? -step : e.key === "ArrowRight" ? step : 0, e.key === "ArrowUp" ? -step : e.key === "ArrowDown" ? step : 0);
    } else if (e.key.toLowerCase() === "v") tool = "move";
    else if (e.key.toLowerCase() === "i") tool = "pick";
    else if (e.key.toLowerCase() === "m") tool = "select";
    else if (e.key.toLowerCase() === "w") tool = "magic";
    else if (e.key === "Escape" && (sel || selection)) deselect();
    else if (e.key.toLowerCase() === "t" && !mod) newText();
    else if (e.key === "[") size = Math.max(1, Math.round(size / 1.25));
    else if (e.key === "]") size = Math.min(1000, Math.round(size * 1.25) + 1);
    else if (e.key.toLowerCase() === "e") paintMode("erase");
    else if (e.key.toLowerCase() === "b") paintMode("brush");
    else if (e.key.toLowerCase() === "r") paintMode("smudge");
    else if (e.key.toLowerCase() === "x") paintMode("mixer");
    else if (e.key.toLowerCase() === "j" && hasNative) tool = "heal";
    else if (e.key === "0") fit();
  }

  // Groups are folded, as Photoshop shows a template, and open where they are needed: by their
  // triangle, when one of their layers is selected, and when a dragged row rests on them.
  let expanded = $state<Set<string>>(new Set());

  /** Open or close a group's row; with `all`, every group inside it too. */
  function fold(group: Layer, all = false) {
    const next = new Set(expanded);
    const opening = !next.has(group.id);
    const each = (layer: Layer) => {
      if (layer.kind !== "group") return;
      if (opening) next.add(layer.id);
      else next.delete(layer.id);
      if (all) layer.children.forEach(each);
    };
    each(group);
    expanded = next;
  }

  /** The ids of the groups a layer is inside, outermost first. */
  function groupsAround(id: string): string[] {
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
    return doc && walk(doc.root.children) ? path : [];
  }

  // A layer selected anywhere (a click on the card, a search) has its groups opened, so its row shows.
  $effect(() => {
    if (!active || !doc) return;
    const around = groupsAround(active);
    untrack(() => {
      if (around.some((id) => !expanded.has(id))) expanded = new Set([...expanded, ...around]);
    });
  });

  // Top layer first, like every layer panel, with children under their group when it is open.
  const layers = $derived.by(() => {
    const list: { layer: Layer; depth: number }[] = [];
    const add = (children: Layer[], depth: number) => {
      for (let i = children.length - 1; i >= 0; i--) {
        const layer = children[i]!;
        list.push({ layer, depth });
        if (layer.kind === "group" && expanded.has(layer.id)) add(layer.children, depth + 1);
      }
    };
    if (doc) add(doc.root.children, 0);
    return list;
  });

  // Keep the view in step with the window.
  $effect(() => {
    if (!stage) return;
    const observer = new ResizeObserver(() => applyView());
    observer.observe(stage);
    return () => observer.disconnect();
  });

  const cursorSize = $derived((size * view.scale) / dpr());
</script>

<!-- The webview would drag the canvas or a picture out as an image file, as a browser does; nothing here wants that (lists reorder with pointer events). -->
<svelte:window onkeydown={key} onkeyup={keyUp} onpointerdown={(e) => menu && !(e.target as HTMLElement).closest(".menu") && (menu = null)} onblur={() => ((menu = null), (spaceHeld = false))} ondragstart={(e) => e.preventDefault()} />

<main class:with-card={hasNative}>
  <header>
    <strong>Cardsmith</strong>
    <label class="file" title="Load font files (TTF, OTF) so text layers can be drawn. Fonts are never stored in documents.">
      Fonts… <input type="file" accept=".ttf,.otf,.ttc" multiple onchange={loadFonts} />
    </label>
    <span class="divider"></span>
    <button class:active={tool === "move"} onclick={() => (tool = "move")} title="Move and scale layers (V)">Move</button>
    <button class:active={tool === "paint" && !erase && !smudging && !mixing} onclick={() => paintMode("brush")} title="Brush (B)">Brush</button>
    <button class:active={tool === "paint" && erase} onclick={() => paintMode("erase")} title="Eraser (E)">Eraser</button>
    <button class:active={tool === "paint" && mixing && !erase} onclick={() => paintMode("mixer")} title="Mixer brush (X): Ctrl+click the card to load the brush with that part of it, then paint with it, mixed with the colors already there. Works on a layer of its own just above the selected one.">Mixer</button>
    <button class:active={tool === "paint" && smudging && !erase} onclick={() => paintMode("smudge")} title="Smudge (R): drag the colors under the brush along, as with a finger in wet paint. Works on a layer of its own just above the selected one, so the picture underneath is never changed.">Smudge</button>
    {#if tool === "paint" && erase}
      <label title="Bring back what was erased, instead of erasing. Works on any layer that is not a paint layer: those are erased through a mask, so nothing is lost."><input type="checkbox" bind:checked={restore} /> Restore</label>
    {/if}
    <button class:active={tool === "magic"} onclick={() => (tool = "magic")} title="Magic eraser (W): click a color on the selected layer to erase that color where it touches the click. For cutting a character out of its background.">Magic eraser</button>
    {#if tool === "magic"}
      <label title="How alike a color must be to be erased: low takes only the color clicked, high takes more">Tolerance <input type="range" min="0" max="128" bind:value={tolerance} /> <output>{tolerance}</output></label>
      <label title="Off: erase that color everywhere on the layer, not only where it touches the click"><input type="checkbox" bind:checked={contiguous} /> Touching only</label>
    {/if}
    <button class:active={tool === "pick"} onclick={() => (tool = "pick")} title="Take the brush color from the picture (I)">Eyedropper</button>
    {#if hasNative}<button class:active={tool === "heal"} onclick={() => (tool = "heal")} title="Spot healing (J): brush over a mark, a signature or a speck on the selected picture, and it is made again from what is around it, on a layer of its own">Heal</button>{/if}
    <button class:active={tool === "select"} onclick={() => (tool = "select")} title="Select part of the card (M): a rectangle, freehand, or by color. Shift adds to the selection, Ctrl takes away.">Select</button>
    {#if tool === "select"}
      <select bind:value={selectMode} title="How to select">
        <option value="rect">Rectangle</option>
        <option value="lasso">Lasso</option>
        <option value="wand">Magic wand</option>
      </select>
      {#if selectMode === "wand"}
        <label title="How different a color may be and still be selected">Tolerance <input type="range" min="0" max="128" bind:value={wandTolerance} /> <output>{wandTolerance}</output></label>
        <label title="Only the part touching the click; off: that color everywhere on the layer"><input type="checkbox" bind:checked={wandContiguous} /> Contiguous</label>
      {/if}
    {/if}
    {#if sel}
      <span class="divider"></span>
      <button onclick={() => eraseSelection(false)} disabled={busy || !active} title="Erase the selected layer inside the selection (Delete). Nothing is lost: the eraser's Restore brings it back.">Erase inside</button>
      <button onclick={() => eraseSelection(true)} disabled={busy || !active} title="Erase everything of the selected layer outside the selection: select a figure, then this cuts it out.">Erase outside</button>
      <button onclick={copySelection} disabled={busy || !active} title="Copy what of the selected layer is selected onto a layer of its own just above it (Ctrl+J)">Copy to layer</button>
      <button onclick={invertSelection} title="Select everything else instead (Ctrl+Shift+I)">Invert</button>
      <label title="Soften the selection's edge by this many pixels"><button onclick={featherSelection}>Feather</button><input class="number" type="number" min="1" max="200" bind:value={featherBy} />px</label>
      <button onclick={deselect} title="Let go of the selection (Ctrl+D, Esc)">Deselect</button>
    {/if}
    {#if hasNative && tool === "heal" && !sel}
      <select bind:value={fillTier} title="How to heal">
        <option value="auto">Automatic</option>
        <option value="sd">Stable Diffusion</option>
        <option value="lama">LaMa model</option>
        <option value="patchmatch">PatchMatch</option>
      </select>
    {/if}
    {#if hasNative && sel}
      <button onclick={fillSelected} disabled={busy || !active} title="Paint over the selection on the selected image layer, made up from what is around it. The result is its own layer.">Fill selection</button>
      <select bind:value={fillTier} title="How to make the fill">
        <option value="auto">Automatic</option>
        <option value="sd">Stable Diffusion</option>
        <option value="lama">LaMa model</option>
        <option value="patchmatch">PatchMatch</option>
      </select>
    {/if}
    <label title="Brush size in document pixels ([ and ])">Size <input type="range" min="1" max="800" bind:value={size} /> <output>{size}</output></label>
    <label>Hardness <input type="range" min="0" max="1" step="0.05" bind:value={hardness} /> <output>{Math.round(hardness * 100)}%</output></label>
    {#if tool === "paint" && mixing && !erase}
      <span class="mixer-load" title={mixerPatch ? "The brush is loaded with this part of the card" : "The brush paints its color; Ctrl+click the card or Load to load it with part of the card"}>
        {#if mixerPatch}<canvas class="patch" width={mixerPatch.side} height={mixerPatch.side} use:drawPatch={mixerPatch}></canvas>{:else}<ColorPicker value={color} title="Mixer brush color" oninput={(c) => (color = c)} onpick={pickOnce} />{/if}
      </span>
      <button class:active={loadingMixer} onclick={() => ((loadingMixer = !loadingMixer), (status = loadingMixer ? "Click the card to load the brush with that part of it (Ctrl+click does this any time)" : ""))} title="Load the brush with part of the card: click where (or Alt+click the card)">Load</button>
      <button disabled={!mixerPatch} onclick={() => (core?.clearMixer(), (mixerPatch = null))} title="Empty the brush: it paints its color again">Clean</button>
      <label title="How much of the color it picks up it keeps carrying: higher makes longer streaks">Wet <input type="range" min="0" max="1" step="0.01" bind:value={wet} /> <output>{Math.round(wet * 100)}%</output></label>
      <label title="How much paint the brush holds: lower runs dry sooner">Load <input type="range" min="0" max="1" step="0.01" bind:value={paintLoad} /> <output>{Math.round(paintLoad * 100)}%</output></label>
      <label title="How much of what it lays down is the color picked up, rather than its own paint">Mix <input type="range" min="0" max="1" step="0.01" bind:value={mix} /> <output>{Math.round(mix * 100)}%</output></label>
      <label title="How strongly each dab lays paint down">Flow <input type="range" min="0.05" max="1" step="0.05" bind:value={opacity} /> <output>{Math.round(opacity * 100)}%</output></label>
    {:else if tool === "paint" && smudging && !erase}
      <label title="How far the colors are dragged: higher carries them further along the stroke">Strength <input type="range" min="0.05" max="0.98" step="0.01" bind:value={strength} /> <output>{Math.round(strength * 100)}%</output></label>
    {:else}
      <label>Opacity <input type="range" min="0.05" max="1" step="0.05" bind:value={opacity} /> <output>{Math.round(opacity * 100)}%</output></label>
      <ColorPicker value={color} title="Brush color" disabled={erase} oninput={(c) => (color = c)} onpick={pickOnce} />
    {/if}
    <span class="spacer"></span>
    {#if hasNative}<button onclick={exportPng} disabled={busy || !doc} title="Save the card as a PNG picture at its full size">Export PNG…</button>{/if}
    <button onclick={fit} title="Fit to window (0)">Fit</button>
    <output class="zoom">{Math.round(view.scale * 100)}%</output>
    <button disabled={!history.canUndo} onclick={() => run("Undo", () => core!.undo())}>Undo</button>
    <button disabled={!history.canRedo} onclick={() => run("Redo", () => core!.redo())}>Redo</button>
  </header>

  {#if hasNative && core}
    <CardPanel bind:this={panel} {core} bind:busy bind:focusField say={(text) => (status = text)} changed={cardChanged} opened={cardOpened} demoFill={async ([x, y, width, height]) => {
      select(layers.find((l) => l.layer.role === "card.art")?.layer.id);
      sel = { x, y, w: width, h: height, mask: new Uint8Array(width * height).fill(255) };
      fillTier = "patchmatch";
      await fillSelected();
    }} demoSelect={async (point, actions) => {
      // The magic wand on the art at a point (fractions of the art), then the selection's actions in turn.
      const art = (function walk(list: Layer[]): Layer | undefined { for (const l of list) { if (l.role === "card.art") return l; if (l.kind === "group") { const inner = walk(l.children); if (inner) return inner; } } })(doc!.root.children);
      if (!art || art.kind !== "art" || !art.asset) return;
      select(art.id);
      tool = "select";
      selectMode = "wand";
      const [a, , tx, , , ty] = art.transform;
      const asset = doc!.assets[art.asset]!;
      await wandAt({ x: tx + point[0] * (asset.width ?? 1) * a, y: ty + point[1] * (asset.height ?? 1) * a }, "replace");
      for (const action of actions) {
        if (action === "feather") featherSelection();
        else if (action === "invert") invertSelection();
        else if (action === "copy") await copySelection();
        else if (action === "erase-outside") eraseSelection(true);
        else if (action === "hide-art") await core!.execute({ type: "setLayerProps", id: art.id, props: { visible: false } }, "Hide the art");
        await new Promise((r) => setTimeout(r, 300));
      }
    }} demoHeal={async (path, brush) => {
      // The art selected, a path brushed over it with the healing brush, as a hand would.
      const art = layers.find((l) => l.layer.role === "card.art")?.layer ?? (function walk(list: Layer[]): Layer | undefined { for (const l of list) { if (l.role === "card.art") return l; if (l.kind === "group") { const inner = walk(l.children); if (inner) return inner; } } })(doc!.root.children);
      if (!art || art.kind !== "art" || !art.asset) return;
      select(art.id);
      tool = "heal";
      size = brush;
      const [a, , tx, , , ty] = art.transform;
      const asset = doc!.assets[art.asset]!;
      await heal(path.map(([u, v]) => ({ x: tx + u * (asset.width ?? 1) * a, y: ty + v * (asset.height ?? 1) * a })));
    }} demoDrag={async () => {
      // Select the art, move it by dragging on the canvas, then make it smaller by its bottom-right handle; time both as the window sees them.
      const art = (function walk(list: any[]): any { for (const l of list) { if (l.role === "card.art") return l; const inner = l.children && walk(l.children); if (inner) return inner; } })(doc!.root.children);
      // After the build and its fill, with the art's outline known.
      for (let i = 0; i < 600 && busy; i++) await new Promise((r) => setTimeout(r, 100));
      select(art.id);
      for (let i = 0; i < 100 && !box; i++) await new Promise((r) => setTimeout(r, 100));
      const frames = (n: number) => new Promise((r) => { let k = 0; const tick = () => (++k >= n ? r(null) : requestAnimationFrame(tick)); requestAnimationFrame(tick); });
      const report = async (what: string, target: () => Element, from: { x: number; y: number }, to: { x: number; y: number }) => {
        dragTimes = [];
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
        while (drag) await frames(1);
        await frames(30); // so "settled" includes this wait of about half a second
        const sorted = [...dragTimes].sort((a, b) => a - b);
        return `${what}: 30 moves over ${moving.toFixed(0)} ms, ${dragTimes.length} core steps, median ${sorted[Math.floor(sorted.length / 2)]?.toFixed(0)} ms, worst ${sorted[sorted.length - 1]?.toFixed(0)} ms; release to settled ${(performance.now() - ending).toFixed(0)} ms`;
      };
      const c = canvas!.getBoundingClientRect();
      const middle = { x: c.left + c.width / 2, y: c.top + c.height * 0.35 };
      const moved = await report("move", () => canvas!, middle, { x: middle.x + 40, y: middle.y + 30 });
      await new Promise((r) => setTimeout(r, 500));
      const handle = () => document.querySelectorAll(".outline .handle")[3]!;
      const h = handle().getBoundingClientRect();
      const corner = { x: h.left + h.width / 2, y: h.top + h.height / 2 };
      const scaled = await report("resize", handle, corner, { x: corner.x - 120, y: corner.y - 90 });
      return `${moved} | ${scaled}`;
    }} demoReorder={async () => {
      // Drag the fourth row up onto the top half of the first, then the first row down below the third.
      const rows = () => [...document.querySelectorAll<HTMLElement>("aside ul li[data-layer]")];
      const names = () => rows().slice(0, 5).map((r) => r.querySelector(".name")!.textContent!.trim().split(/\s+/)[0]).join(", ");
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
    }} />
  {/if}

  <section class="stage" bind:this={stage}>
    {#if nothingOpen}
      <div class="empty">
        {#if !core}
          <p>Starting…</p>
        {:else if hasNative}
          <p><strong>Nothing is open yet.</strong></p>
          <p>Choose a template on the left and find a card to start one, open a saved card with <em>Open…</em>, or bring in Proxyshop templates with <em>Import PSDs…</em> or <em>Download templates…</em></p>
        {:else}
          <p>Templates and cards are opened in the desktop app.</p>
        {/if}
      </div>
    {/if}
    <canvas
      bind:this={canvas}
      onpointerdown={pointerDown}
      onpointermove={pointerMove}
      onpointerup={pointerUp}
      onpointercancel={() => void pointerUp()}
      ondblclick={doubleClick}
      class:moving={tool === "move"}
      class:panning={spaceHeld}
      class:picking={tool === "pick"}
      onpointerleave={() => (cursor = null)}
      onwheel={wheel}
      oncontextmenu={(e) => e.preventDefault()}
    ></canvas>
    {#if tool === "move" && box && !typing}
      {@const at = onScreen(box)}
      <div class="outline" style:left="{at.left}px" style:top="{at.top}px" style:width="{at.width}px" style:height="{at.height}px">
        {#each [{ hx: 0, hy: 0 }, { hx: 1, hy: 0 }, { hx: 0, hy: 1 }, { hx: 1, hy: 1 }] as { hx, hy }}
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <div
            class="handle"
            style:left="{hx * 100}%"
            style:top="{hy * 100}%"
            style:cursor={hx === hy ? "nwse-resize" : "nesw-resize"}
            onpointerdown={(e) => {
              e.stopPropagation();
              capture(e.currentTarget as HTMLElement, e.pointerId);
              beginDrag(stagePoint(e), active!, { x: box!.x + hx * box!.width, y: box!.y + hy * box!.height });
            }}
            onpointermove={(e) => drag && ((dragPoint = stagePoint(e)), (frame ||= requestAnimationFrame(onFrame)))}
            onpointerup={() => void flush().then(() => endDrag())}
          ></div>
        {/each}
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <div
          class="handle turn"
          title="Drag to turn (Shift: steps of 15°)"
          onpointerdown={(e) => {
            e.stopPropagation();
            capture(e.currentTarget as HTMLElement, e.pointerId);
            beginDrag(stagePoint(e), active!, undefined, true);
          }}
          onpointermove={(e) => drag && ((dragPoint = stagePoint(e)), (frame ||= requestAnimationFrame(onFrame)))}
          onpointerup={() => void flush().then(() => endDrag())}
        ></div>
      </div>
    {/if}
    {#if sel && selBox}
      {@const at = onScreen(selBox)}
      <canvas class="selection" style:left="{at.left}px" style:top="{at.top}px" style:width="{at.width}px" style:height="{at.height}px" use:drawSelection={sel}></canvas>
    {/if}
    {#if selection && outline && outline.length > 2}
      <svg class="lasso"><polygon points={outline.map((p) => `${((p.x - view.x) * view.scale) / dpr()},${((p.y - view.y) * view.scale) / dpr()}`).join(" ")} /></svg>
    {:else if selection}
      {@const at = onScreen(selection)}
      <div class="marquee" style:left="{at.left}px" style:top="{at.top}px" style:width="{at.width}px" style:height="{at.height}px"></div>
    {/if}
    {#if typing}
      {@const at = onScreen(typing.box)}
      <textarea
        class="typing"
        use:takeFocus
        style:left="{at.left}px"
        style:top="{at.top}px"
        style:width="{Math.max(at.width, 160)}px"
        style:height="{Math.max(at.height, 40)}px"
        style:font-size="{Math.max(12, (typing.size * view.scale) / dpr())}px"
        bind:value={typing.text}
        onblur={() => commitText(true)}
        onkeydown={(e) => {
          e.stopPropagation();
          if (e.key === "Escape") commitText(false);
          else if (e.key === "Enter" && (e.ctrlKey || e.metaKey)) commitText(true);
        }}
      ></textarea>
    {/if}
    {#if healing && healing.points.length}
      <svg class="heal-path" aria-hidden="true">
        <polyline points={healing.points.map((p) => `${((p.x - view.x) * view.scale) / dpr()},${((p.y - view.y) * view.scale) / dpr()}`).join(" ")} stroke-width={Math.max(2, (size * view.scale) / dpr())} />
      </svg>
    {/if}
    {#if cursor && (tool === "paint" || tool === "heal")}
      <div class="brush" style:left="{cursor.x}px" style:top="{cursor.y}px" style:width="{cursorSize}px" style:height="{cursorSize}px"></div>
    {/if}
  </section>

  <aside bind:this={listPanel} class:reordering={dragged !== null}>
    <h2>Layers</h2>
    <div class="new">
      <button class="small" onclick={newText} disabled={busy} title="New text layer (T)">+ Text</button>
      <button class="small" onclick={newShape} disabled={busy} title="New rectangle">+ Shape</button>
      <button class="small" onclick={() => imageInput?.click()} disabled={busy} title="New layer from a picture file">+ Image</button>
      <button class="small" onclick={newPaintLayer} disabled={busy} title="New empty layer to paint on">+ Paint</button>
      <input bind:this={imageInput} type="file" accept=".png,.jpg,.jpeg,.webp" hidden onchange={newImage} />
    </div>
    {#if selected}
      <div class="props">
        <label>Opacity <input type="range" min="0" max="1" step="0.01" value={selected.opacity} onchange={(e) => setProp({ opacity: Number(e.currentTarget.value) }, "Opacity")} /> <output>{Math.round(selected.opacity * 100)}%</output></label>
        <label
          >Blend
          <select value={selected.blend} onchange={(e) => setProp({ blend: e.currentTarget.value }, "Blend mode")}>
            {#each ["normal", "multiply", "screen", "overlay", "softLight", "linearLight", "luminosity"] as mode}<option value={mode}>{mode}</option>{/each}
          </select>
        </label>
        {#if selected.kind === "text"}
          {@const text = selected}
          <label
            >Font
            <select value={text.style.font} onchange={(e) => setProp({ style: { ...text.style, font: e.currentTarget.value } }, "Font")}>
              {#each fonts as font}<option value={font}>{font}</option>{/each}
            </select>
          </label>
          <label>
            Size <input class="number" type="number" min="1" value={Math.round(text.style.size)} onchange={(e) => setProp({ style: { ...text.style, size: Math.max(1, Number(e.currentTarget.value)) } }, "Text size")} />
            <ColorPicker value={hex(text.style.color)} title="Text color" onchange={(c) => setProp({ style: { ...text.style, color: rgb(c, text.style.color[3]) } }, "Text color")} />
            <select value={text.style.align} onchange={(e) => setProp({ style: { ...text.style, align: e.currentTarget.value } }, "Alignment")}>
              {#each ["left", "center", "right"] as align}<option value={align}>{align}</option>{/each}
            </select>
          </label>
          <button class="small" onclick={() => editText(text.id)}>Edit the text…</button>
        {/if}
        {#if selected.kind === "shape" && selected.fill.type === "solid"}
          {@const shape = selected}
          <label>Color <ColorPicker value={hex(shape.fill.type === "solid" ? shape.fill.color : [0, 0, 0, 1])} title="Shape color" onchange={(c) => setProp({ fill: { type: "solid", color: rgb(c) } }, "Shape color")} /></label>
        {/if}
        <label>Name <input class="text" value={selected.name} onchange={(e) => setProp({ name: e.currentTarget.value || selected!.name }, "Rename")} /></label>
        {#if hasNative && (selected.kind === "pixel" || selected.kind === "art" || selected.kind === "fill") && selected.asset}
          {@const picture = doc?.assets[selected.asset]}
          {@const shown = Math.hypot(selected.transform[0], selected.transform[3])}
          <div class="upscale">
            <span class="note" title="The picture's own size, and how much larger the card shows it">
              {picture?.width ?? "?"} × {picture?.height ?? "?"} px{#if shown > 1.05}, shown at {shown.toFixed(1)}×: <strong>upscale for a sharp print</strong>{/if}
            </span>
            {#if upscaling}
              <span class="note">{upscaling}</span>
              <button class="small" onclick={() => native.cancelUpscale()}>Stop</button>
            {:else}
              <select bind:value={upscaleModel} title="Fast: a few seconds, good for most art. Best: sharper detail, a minute or more on the processor.">
                <option value="fast">Fast</option>
                <option value="best">Best</option>
              </select>
              <button class="small" onclick={upscaleSelected} disabled={busy} title="Make the picture four times larger with a Real-ESRGAN model, so it prints sharp. It keeps its place and size on the card; the model is downloaded the first time (5 MB fast, 62 MB best).">Upscale ×4</button>
            {/if}
          </div>
        {/if}
        <div class="checks">
          <label title="Show this layer only where the layer beneath it has ink"><input type="checkbox" checked={selected.clip} onchange={(e) => setProp({ clip: e.currentTarget.checked }, "Clip to the layer below")} /> Clip</label>
          <label title="Keep it from being moved"><input type="checkbox" checked={!!selected.locked?.position} onchange={(e) => setProp({ locked: { ...selected!.locked, position: e.currentTarget.checked } }, "Lock position")} /> Lock</label>
          {#if selected.mask}
            <label title="The layer's pixel mask"><input type="checkbox" checked={selected.mask.enabled !== false} onchange={(e) => setProp({ mask: { ...selected!.mask, enabled: e.currentTarget.checked } }, "Mask")} /> Mask</label>
          {/if}
          {#if selected.vectorMask}
            <label title="The layer's vector mask"><input type="checkbox" checked={selected.vectorMask.enabled !== false} onchange={(e) => setProp({ vectorMask: { ...selected!.vectorMask, enabled: e.currentTarget.checked } }, "Vector mask")} /> Vector mask</label>
          {/if}
        </div>
        {#if selected.effects?.length}
          <label class="fx-head"><input type="checkbox" checked={selected.effectsEnabled !== false} onchange={(e) => setProp({ effectsEnabled: e.currentTarget.checked }, "Layer effects")} /> Effects</label>
          {#each selected.effects as effect, i}
            <div class="fx">
              <label><input type="checkbox" checked={effect.enabled} onchange={(e) => setEffect(i, { enabled: e.currentTarget.checked })} /> {EFFECT_NAMES[effect.type] ?? effect.type}</label>
              {#if "opacity" in effect}
                <label title="Opacity">%<input class="number" type="number" min="0" max="100" value={Math.round(effect.opacity * 100)} onchange={(e) => setEffect(i, { opacity: Math.min(100, Math.max(0, Number(e.currentTarget.value))) / 100 })} /></label>
              {/if}
              {#if "distance" in effect}
                <label title="Distance in pixels">↘<input class="number" type="number" min="0" value={effect.distance} onchange={(e) => setEffect(i, { distance: Math.max(0, Number(e.currentTarget.value)) })} /></label>
              {/if}
              {#if "size" in effect}
                <label title="Size in pixels">⌀<input class="number" type="number" min="0" value={effect.size} onchange={(e) => setEffect(i, { size: Math.max(0, Number(e.currentTarget.value)) })} /></label>
              {/if}
              {#if "color" in effect}
                <ColorPicker value={hex(effect.color)} title="Effect color" onchange={(c) => setEffect(i, { color: rgb(c, effect.color[3]) })} />
              {/if}
            </div>
          {/each}
        {/if}
        <div class="new">
          <button class="small" onclick={() => step(1)} title="One place up in its group (Ctrl+])">Up</button>
          <button class="small" onclick={() => step(-1)} title="One place down in its group (Ctrl+[)">Down</button>
          <button class="small" onclick={duplicateSelected} title="Make a copy of this layer just above it (Ctrl+J)">Duplicate</button>
          <button class="small" onclick={removeSelected} title="Delete this layer (Del)">Delete</button>
        </div>
      </div>
    {/if}
    <ul>
      {#each layers as { layer, depth } (layer.id)}
        <li
          style:padding-left="{depth * 14}px"
          class:hidden={!layer.visible}
          class:selected={layer.id === active}
          data-layer={layer.id}
          data-kind={layer.kind}
          class:lifted={dragged === layer.id}
          class:drop-above={dropAt?.id === layer.id && dropAt.where === "above"}
          class:drop-below={dropAt?.id === layer.id && dropAt.where === "below"}
          class:drop-inside={dropAt?.id === layer.id && dropAt.where === "inside"}
          onpointerdown={(e) => rowDown(e, layer.id)}
          oncontextmenu={(e) => {
            e.preventDefault();
            select(layer.id);
            menu = { x: e.clientX, y: e.clientY, id: layer.id };
          }}
        >
          <span class="grip" title="Drag a row to another place in the list: onto the top half of a row to go above it, the bottom half to go below (or into a group; rest there to open it)">⠿</span>
          {#if layer.kind === "group"}
            <button class="twisty" onclick={(e) => fold(layer, e.ctrlKey || e.altKey)} title={expanded.has(layer.id) ? "Close the group (Ctrl: and every group in it)" : "Open the group (Ctrl: and every group in it)"} aria-expanded={expanded.has(layer.id)}>{expanded.has(layer.id) ? "▾" : "▸"}</button>
          {:else}
            <span class="twisty-space"></span>
          {/if}
          <input type="checkbox" checked={layer.visible} onchange={() => toggle(layer)} title="Visible" />
          <button class="name" onclick={() => !suppressClick && select(layer.id)} ondblclick={() => editText(layer.id)} title={layer.kind === "text" ? "Double-click to edit the text" : "Select this layer"}>
            {layer.name}
            <small>{layer.kind === "group" ? `group · ${layer.children.length}` : layer.kind}{layer.clip ? " · clipped" : ""}</small>
          </button>
        </li>
      {/each}
    </ul>
    {#if history.labels.length || history.redoLabels.length}
      <h2>History</h2>
      <ol class="history">
        {#each history.labels as label, i}
          <li class:now={i === history.labels.length - 1}><button class="name" onclick={() => travel(i + 1 - history.labels.length)} title="Go back to just after this step">{label}</button></li>
        {/each}
        {#each history.redoLabels as label, i}
          <li class="undone"><button class="name" onclick={() => travel(i + 1)} title="Do this step again">{label}</button></li>
        {/each}
      </ol>
    {/if}
  </aside>

  {#if menu && menuLayer}
    <div class="menu" style:left="{Math.min(menu.x, window.innerWidth - 190)}px" style:top="{Math.min(menu.y, window.innerHeight - 190)}px" role="menu">
      <button role="menuitem" onclick={() => fromMenu(duplicateSelected)}>Duplicate layer <kbd>Ctrl+J</kbd></button>
      <button role="menuitem" onclick={() => fromMenu(() => toggle(menuLayer))}>{menuLayer.visible ? "Hide" : "Show"}</button>
      <button role="menuitem" onclick={() => fromMenu(() => step(1))}>Move up <kbd>Ctrl+]</kbd></button>
      <button role="menuitem" onclick={() => fromMenu(() => step(-1))}>Move down <kbd>Ctrl+[</kbd></button>
      {#if menuLayer.kind === "text"}<button role="menuitem" onclick={() => fromMenu(() => editText(menuLayer.id))}>Edit the text…</button>{/if}
      <button role="menuitem" class="danger" onclick={() => fromMenu(removeSelected)}>Delete layer <kbd>Del</kbd></button>
    </div>
  {/if}

  <footer>
    <span>{status}</span>
    {#if timings.core.length}
      <span class="perf">
        Last stroke, per pointer move ({timings.core.length}): core {stats(timings.core)} · to screen {stats(timings.blit)} · {lastStroke}
      </span>
    {/if}
    {#each history.warnings as warning}<span class="warning">{warning}</span>{/each}
    <span class="hint">V: move (drag moves the selected layer, click picks one, Ctrl-drag takes what is under the pointer) · double-click text to edit · T: new text · arrows: nudge · Wheel: zoom · Space-drag: pan · B/E: brush/eraser · Ctrl+Z: undo</span>
  </footer>
</main>

<style>
  main {
    display: grid;
    grid-template: "header header" auto "stage aside" 1fr "footer footer" auto / 1fr 270px;
    height: 100vh;
  }
  main.with-card {
    grid-template: "header header header" auto "card stage aside" 1fr "footer footer footer" auto / 300px 1fr 270px;
  }
  header {
    grid-area: header;
    /* Wraps onto more rows rather than running past the window's edge. */
    min-width: 0;
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: center;
    padding: 6px 12px;
    background: #2b2d31;
    border-bottom: 1px solid #111;
    font-size: 13px;
  }
  .spacer { flex: 1; }
  .divider { width: 1px; align-self: stretch; background: #50545c; margin-inline: 4px; }
  label { display: flex; align-items: center; gap: 4px; color: #b5b7bd; }
  input[type="range"] { width: 70px; }
  label.file { cursor: pointer; }
  label.file input { display: none; }
  output { min-width: 2.6em; color: #e6e6e6; font-variant-numeric: tabular-nums; }
  .zoom { text-align: right; }
  button {
    background: #3a3d43;
    color: inherit;
    border: 1px solid #50545c;
    border-radius: 4px;
    padding: 4px 10px;
    font: inherit;
  }
  button.active { background: #5865f2; border-color: #5865f2; }
  button:disabled { opacity: 0.4; }
  .stage {
    grid-area: stage;
    position: relative;
    overflow: hidden;
    /* Checkerboard, so transparency and the area around the document are visible. */
    background: repeating-conic-gradient(#3a3a3a 0% 25%, #2e2e2e 0% 50%) 0 0 / 20px 20px;
  }
  canvas { position: absolute; inset: 0; width: 100%; height: 100%; touch-action: none; cursor: crosshair; user-select: none; -webkit-user-select: none; -webkit-user-drag: none; }
  :global(img) { -webkit-user-drag: none; }
  canvas.moving { cursor: default; }
  .outline { position: absolute; border: 1px solid #5b9dff; outline: 1px solid rgba(0, 0, 0, 0.5); pointer-events: none; box-sizing: border-box; }
  .handle { position: absolute; width: 10px; height: 10px; margin: -5px 0 0 -5px; background: #fff; border: 1px solid #1f5fd0; pointer-events: auto; touch-action: none; user-select: none; -webkit-user-select: none; -webkit-user-drag: none; }
  .lasso { position: absolute; inset: 0; width: 100%; height: 100%; pointer-events: none; }
  .lasso polygon { fill: rgba(91, 157, 255, 0.12); stroke: #fff; stroke-width: 1; stroke-dasharray: 4 3; paint-order: stroke; filter: drop-shadow(0 0 1px #000); }
  .empty { position: absolute; inset: 0; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 4px; padding: 24px; text-align: center; color: #9a9ca3; pointer-events: none; z-index: 1; }
  .empty p { margin: 0; max-width: 420px; line-height: 1.5; }
  .empty strong { color: #dbdee1; }
  .selection { position: absolute; pointer-events: none; image-rendering: pixelated; z-index: 1; }
  .marquee { position: absolute; border: 1px dashed #fff; outline: 1px dashed #000; pointer-events: none; box-sizing: border-box; }
  header select { background: #3a3d43; color: inherit; border: 1px solid #50545c; border-radius: 4px; padding: 3px 6px; font: inherit; }
  .handle.turn { left: 50%; top: -22px; border-radius: 50%; cursor: grab; }
  .mixer-load { display: inline-flex; align-items: center; }
  .patch { width: 24px; height: 24px; border: 1px solid #6b6f78; border-radius: 4px; image-rendering: auto; }
  .upscale { display: flex; flex-wrap: wrap; gap: 6px; align-items: center; }
  .upscale .note { font-size: 12px; color: #9a9ca3; flex-basis: 100%; }
  .heal-path { position: absolute; inset: 0; width: 100%; height: 100%; pointer-events: none; z-index: 2; }
  .heal-path polyline { fill: none; stroke: rgba(255, 70, 70, 0.45); stroke-linecap: round; stroke-linejoin: round; }
  .typing { position: absolute; background: rgba(255, 255, 255, 0.92); color: #111; border: 1px solid #5b9dff; padding: 2px 4px; resize: both; font-family: inherit; z-index: 2; }
  .menu { position: fixed; z-index: 10; min-width: 170px; display: flex; flex-direction: column; padding: 4px; background: #2b2d31; border: 1px solid #50545c; border-radius: 6px; box-shadow: 0 6px 18px rgba(0, 0, 0, 0.5); font-size: 13px; }
  .menu button { display: flex; justify-content: space-between; gap: 16px; background: none; border: none; border-radius: 4px; padding: 5px 8px; text-align: left; }
  .menu button:hover { background: #3d4270; }
  .menu button.danger:hover { background: #7a2e2e; }
  .menu kbd { color: #8a8d94; font: inherit; font-size: 11px; }
  .grip { cursor: grab; color: #6d7078; padding: 0 2px; user-select: none; }
  .twisty { background: none; border: none; color: #b5b7bd; padding: 0; width: 14px; flex: none; cursor: pointer; font-size: 11px; line-height: 1; }
  .twisty-space { width: 14px; flex: none; }
  aside ul li { touch-action: none; user-select: none; -webkit-user-select: none; }
  aside.reordering, aside.reordering * { cursor: grabbing !important; }
  li.lifted { opacity: 0.45; }
  li.drop-above { box-shadow: 0 -2px 0 #5b9dff; }
  li.drop-below { box-shadow: 0 2px 0 #5b9dff; }
  li.drop-inside { outline: 2px solid #5b9dff; outline-offset: -2px; }
  .checks { display: flex; flex-wrap: wrap; gap: 2px 10px; }
  .fx { display: flex; flex-wrap: wrap; align-items: center; gap: 2px 6px; padding-left: 8px; }
  .fx .number { width: 3.4em; }
  .props .text { background: #2b2d31; color: inherit; border: 1px solid #50545c; border-radius: 4px; padding: 2px 4px; font: inherit; min-width: 0; flex: 1; }
  .history { max-height: 220px; overflow: auto; }
  .history li.now { background: #3d4270; }
  .history li.undone .name { color: #666; font-style: italic; }
  ol.history li .name { color: #c8c9cd; }
  canvas.picking { cursor: crosshair; }
  canvas.panning { cursor: grab; }
  .new { display: flex; flex-wrap: wrap; gap: 4px; margin-bottom: 8px; }
  .props { display: flex; flex-direction: column; gap: 5px; padding: 6px; margin-bottom: 8px; background: #1e1f22; border-radius: 4px; font-size: 12px; }
  .props select, .props input[type="number"] { background: #2b2d31; color: inherit; border: 1px solid #50545c; border-radius: 4px; padding: 2px 4px; font: inherit; min-width: 0; flex: 1; }
  .props .number { width: 4em; flex: none; }
  .brush {
    position: absolute;
    border: 1px solid #fff;
    outline: 1px solid #000;
    border-radius: 50%;
    transform: translate(-50%, -50%);
    pointer-events: none;
  }
  aside {
    grid-area: aside;
    overflow: auto;
    background: #26282c;
    border-left: 1px solid #111;
    padding: 8px 10px;
  }
  h2 {
    display: flex;
    justify-content: space-between;
    align-items: center;
    font-size: 12px;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    color: #9a9ca3;
    margin: 4px 0 8px;
  }
  .small { font-size: 11px; padding: 2px 8px; text-transform: none; letter-spacing: 0; }
  ul, ol { list-style: none; margin: 0 0 12px; padding: 0; font-size: 13px; }
  li { display: flex; align-items: center; gap: 4px; padding-block: 1px; border-radius: 4px; }
  li.selected { background: #3d4270; }
  li.hidden .name, ol li { color: #777; }
  .name { flex: 1; text-align: left; background: none; border: none; padding: 2px 4px; }
  small { color: #777; margin-left: 4px; }
  footer {
    grid-area: footer;
    display: flex;
    flex-wrap: wrap;
    gap: 4px 16px;
    padding: 4px 12px;
    font-size: 12px;
    color: #9a9ca3;
    background: #2b2d31;
    border-top: 1px solid #111;
    font-variant-numeric: tabular-nums;
  }
  .perf { color: #7ee0a1; }
  .warning { color: #f0b232; }
  .hint { margin-left: auto; color: #6d7078; }
</style>
