/**
 * The editor's shared state: the open document as the core last described it, the selected
 * layer, the tool in hand and its settings, the view, and the selection. Components read and
 * set it through `ed`; the modules beside this one hold what is done with it.
 *
 * The Rust core (WebAssembly, in a worker) owns the document, its history and the pixels.
 * Nothing here changes the document itself: every change goes to the core, and the result is
 * read back with `refresh` (in `document.ts`).
 */
import type { Doc, Layer, RichText } from "@cardsmith/doc";
import type { Carets, CoreState, Rect, Selection } from "../lib/core";
import type { RemoteCore } from "../lib/remote";
import * as Sel from "../lib/selection";

export type Tool = "move" | "paint" | "pick" | "select" | "magic" | "heal" | "shape" | "gradient";
/** The tool in hand as the tool column shows it: the paint tool is one of four. */
export type Hand = "move" | "select" | "brush" | "mixer" | "smudge" | "tone" | "fxarea" | "eraser" | "magic" | "heal" | "pick" | "shape" | "gradient";

/**
 * A text layer being typed into on the canvas. `kind` says what the typing changes: the layer's
 * own words (`layer`: tried as typed, one step when kept); a card's name, type line or P/T (`field`:
 * the same, written into the card when kept); a card's rules, flavor or cost (`source`: written into
 * the card and the card built again at each change, symbols and all, `map` placing the typed text
 * on the drawn one); or a credit line (`line`: the same, one character for one). `text` is what is
 * typed, `was` what it was; `anchor` and `focus` are places in it.
 */
export type Typing = {
  id: string;
  name: string;
  kind: "layer" | "field" | "source" | "line";
  /** For `field` and `source`, the card's field ("name", "oracle_text", …); for `line`, the line's role. */
  field?: string;
  content: RichText;
  text: string;
  was: string;
  map?: number[];
  carets: Carets | null;
  anchor: number;
  focus: number;
  changed: boolean;
};

/** A layer being moved, scaled or turned on the canvas. */
export type Drag = {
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

class Editor {
  /** The area the canvas fills, and the canvas the core's frame is drawn on. */
  stage = $state<HTMLElement>();
  canvas = $state<HTMLCanvasElement>();
  // The core runs in a worker of its own, so nothing it does can freeze this window. Every call
  // to it answers with a promise, and the part of the picture a call changed arrives with the answer.
  core = $state.raw<RemoteCore>();
  doc = $state.raw<Doc>();
  history = $state.raw<CoreState>({ canUndo: false, canRedo: false, labels: [], redoLabels: [], warnings: [] });
  active = $state<string>();
  status = $state("Loading core…");
  busy = $state(false);

  // The tool in hand: moving layers about, or painting.
  tool = $state<Tool>("move");
  // The eraser can also bring back what it took (on layers erased through a mask).
  restore = $state(false);
  // The magic eraser: how alike a color must be to go, and whether only the part touching the click goes.
  tolerance = $state(32);
  contiguous = $state(true);
  /** A rectangle marked out with the selection tool, in document pixels. */
  selection = $state.raw<Rect | null>(null);
  /** Drawn freehand instead: the points of the outline, in document pixels. The rectangle is then its bounds. */
  outline = $state.raw<{ x: number; y: number }[] | null>(null);
  /**
   * The selection: how much of each document pixel is selected (the rectangle or lasso above is only
   * the shape being drawn).
   */
  sel = $state.raw<Selection | null>(null);
  selectMode = $state<"rect" | "lasso" | "wand">("rect");
  wandTolerance = $state(32);
  wandContiguous = $state(true);
  featherBy = $state(8);
  fillTier = $state("auto");
  /** How spot healing fills: PatchMatch by default, a tenth of a second where the LaMa model takes seconds. */
  healTier = $state("patchmatch");
  /** The shape tool draws rectangles or ellipses, rounded by `corner` document pixels. */
  shapeKind = $state<"rect" | "ellipse">("rect");
  corner = $state(0);
  /** The gradient tool: linear or radial, from the brush color to clear or to a second color. */
  gradientRadial = $state(false);
  gradientToClear = $state(true);
  gradientColor = $state("#ffffff");
  /** A shape or gradient being dragged out on the canvas, in document pixels. */
  drawing = $state<{ from: { x: number; y: number }; to: { x: number; y: number }; square?: boolean } | null>(null);
  /** The selected layer's box, in document pixels, for the outline and handles. */
  box = $state.raw<Rect | null>(null);
  /** A text layer being typed into on the canvas. */
  /**
   * A text layer being typed into on the canvas: its words and runs as typed so far (shown on the
   * card, not yet a step of history), where each caret goes, and the selection as code points
   * (`anchor` where it began, `focus` where the caret is). `field`: a card's own text, written
   * into the card form when done.
   */
  typing = $state<Typing | null>(null);
  /** A card field the card panel should put the cursor in (after a double-click on its text on the canvas). */
  focusField = $state<string | null>(null);
  /** The loaded fonts' names, read when the document is re-read, not every time the panel is drawn. */
  fonts = $state.raw<string[]>([]);

  // Brush settings. Size is in document pixels.
  erase = $state(false);
  /** The paint tool smudges instead of painting, at this strength. */
  smudging = $state(false);
  strength = $state(0.5);
  /** The paint tool is the mixer brush: its settings, and the patch of the card loaded into it (none: it paints its color). */
  mixing = $state(false);
  /** The paint tool blurs, sharpens, dodges or burns what shows (`toneKind`), at `toneStrength` each dab. */
  toning = $state(false);
  toneKind = $state<"blur" | "sharpen" | "dodge" | "burn">("blur");
  toneStrength = $state(0.3);
  /** The paint tool paints the selected layer's effect area: where its effects show (`fxShow`) or not. */
  fxArea = $state(false);
  fxShow = $state(true);
  wet = $state(0.5);
  paintLoad = $state(0.5);
  mix = $state(0.5);
  mixerPatch = $state<{ side: number; rgba: Uint8Array } | null>(null);
  /** The next click on the card loads the mixer brush instead of painting. */
  loadingMixer = $state(false);
  /** Space is held: a drag on the canvas pans, whatever the tool. */
  spaceHeld = $state(false);
  size = $state(64);
  hardness = $state(0.8);
  opacity = $state(1);
  color = $state("#c81e1e");

  /** What part of the document is on screen: `scale` screen pixels per document pixel. */
  view = $state({ scale: 1, x: 0, y: 0 });
  cursor = $state<{ x: number; y: number } | null>(null);

  /** Frame-time readout for the acceptance test: time in the core and time to reach the screen, per pointer move. */
  timings = $state.raw<{ core: number[]; blit: number[] }>({ core: [], blit: [] });
  /** How long each step of the last drag (a move, scale or turn) took with the core. */
  dragTimings = $state.raw<number[]>([]);
  lastStroke = $state("");

  /** A heal being brushed: the pointer's path in document pixels, shown over the card until it is let go. */
  healing = $state<{ points: { x: number; y: number }[] } | null>(null);
  upscaleModel = $state("fast");
  /** What an upscale under way is doing, for the panel; empty when none is. */
  upscaling = $state("");

  /** The menu a right-click on a layer's row opens. */
  menu = $state<{ x: number; y: number; id: string } | null>(null);
  // Groups are folded, as Photoshop shows a template, and open where they are needed: by their
  // triangle, when one of their layers is selected, and when a dragged row rests on them.
  expanded = $state<Set<string>>(new Set());
  /** Reordering in the layers list: the row picked up, and where it would land. */
  dragged = $state<string | null>(null);
  dropAt = $state<{ id: string; where: "above" | "below" | "inside" } | null>(null);

  /** No template or card is open: the core holds only its blank 1 × 1 starting document. */
  readonly nothingOpen = $derived(!this.doc || (this.doc.width <= 1 && this.doc.height <= 1 && this.doc.root.children.length === 0));
  /** The selection's box, for placing its overlay. */
  readonly selBox = $derived(this.sel ? Sel.bounds(this.sel) : null);
  readonly selected = $derived(this.active && this.doc ? (find(this.active)?.layer ?? null) : null);
  readonly menuLayer = $derived(this.menu && this.doc ? (find(this.menu.id)?.layer ?? null) : null);
  readonly cursorSize = $derived((this.size * this.view.scale) / dpr());
  readonly hand: Hand = $derived(
    this.tool !== "paint" ? this.tool : this.fxArea ? "fxarea" : this.erase ? "eraser" : this.mixing ? "mixer" : this.smudging ? "smudge" : this.toning ? "tone" : "brush",
  );

  /** Top layer first, like every layer panel, with children under their group when it is open. */
  readonly layers = $derived.by(() => {
    const list: { layer: Layer; depth: number }[] = [];
    const add = (children: Layer[], depth: number) => {
      for (let i = children.length - 1; i >= 0; i--) {
        const layer = children[i]!;
        list.push({ layer, depth });
        if (layer.kind === "group" && this.expanded.has(layer.id)) add(layer.children, depth + 1);
      }
    };
    if (this.doc) add(this.doc.root.children, 0);
    return list;
  });
}

export const ed = new Editor();

/**
 * What changes too often, or matters too little to the screen, to be reactive: the drag and
 * stroke under way, read by the modules that pace work with the core.
 */
export const live = {
  drag: null as Drag | null,
  painting: false,
  /** How long each step of the drag under way took with the core, for the app's own check. */
  dragTimes: [] as number[],
  /** How the selection being drawn joins the one there is (Shift adds, Ctrl or Alt takes away). */
  selectHow: "replace" as Sel.Combine,
};

export const dpr = () => window.devicePixelRatio || 1;

/** A layer by id, with the group it is in and its place there. */
export function find(id: string, group: Layer & { kind: "group" } = ed.doc!.root as Layer & { kind: "group" }): { layer: Layer; parent: string; index: number } | null {
  for (const [index, layer] of group.children.entries()) {
    if (layer.id === id) return { layer, parent: group.id, index };
    if (layer.kind === "group") {
      const inner = find(id, layer);
      if (inner) return inner;
    }
  }
  return null;
}

export const hex = (c: number[]) => "#" + c.slice(0, 3).map((v) => Math.round(v * 255).toString(16).padStart(2, "0")).join("");
export const rgb = (h: string, a = 1) => [parseInt(h.slice(1, 3), 16) / 255, parseInt(h.slice(3, 5), 16) / 255, parseInt(h.slice(5, 7), 16) / 255, a];

export const newId = (kind: string) => `${kind}-${Date.now().toString(36)}`;
export const base = (id: string, name: string) => ({ id, name, visible: true, opacity: 1, blend: "normal", clip: false });

/** Keep a pointer's moves coming here; a pointer already gone (or a made-up one) cannot be held, and the drag goes on without. */
export function capture(el: Element, pointer: number) {
  try {
    el.setPointerCapture(pointer);
  } catch {}
}
