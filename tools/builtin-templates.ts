/**
 * Cardsmith's own card templates, made from shapes, gradients and effects only (no pictures, no
 * one else's artwork), so a card can be made with nothing downloaded:
 *
 *   tsx tools/builtin-templates.ts [out-dir]     (default: templates/builtin)
 *
 * Five packages, each a `doc.json` and a `manifest.json` like an imported template's:
 * cardsmith-normal, cardsmith-fullart, cardsmith-extended, cardsmith-classic and
 * cardsmith-classic-extended. The layers are named as Proxyshop's templates name them, so the card
 * engine draws on them with the same classes (see `crates/engine/src/classes.rs`). The geometry
 * follows the usual card layout at Proxyshop's size (3264 × 4440: a 2.5 × 3.5 inch card with
 * bleed), so text sizes and fitting match the imported templates; the look is our own.
 */
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const OUT = process.argv[2] ?? "templates/builtin";
/** Bumped when the designs change, so the app installs the new ones over the old. */
const VERSION = 3;
const W = 3264;
const H = 4440;

// ---- colors ------------------------------------------------------------------------------

type Rgb = [number, number, number];
const hex = (h: string): Rgb => [parseInt(h.slice(1, 3), 16) / 255, parseInt(h.slice(3, 5), 16) / 255, parseInt(h.slice(5, 7), 16) / 255];
const rgba = (c: Rgb, a = 1) => [round(c[0]), round(c[1]), round(c[2]), a];
const round = (v: number) => Math.round(v * 1000) / 1000;
const mixRgb = (a: Rgb, b: Rgb, t: number): Rgb => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];

/** Each color's frame, its deep shade, its pinline, the textbox's tint and the name and type bars'. */
type Swatch = { frame: Rgb; deep: Rgb; pin: Rgb; box: Rgb; bar: Rgb };
const sw = (frame: string, deep: string, pin: string, box: string, bar: string): Swatch => ({ frame: hex(frame), deep: hex(deep), pin: hex(pin), box: hex(box), bar: hex(bar) });
const PALETTE: Record<string, Swatch> = {
  W: sw("#e4dcc3", "#a99a6f", "#cbb882", "#f7f2e4", "#f2ead2"),
  U: sw("#2a68a6", "#123a63", "#4a8bc9", "#dde9f4", "#c6dbef"),
  B: sw("#3b3633", "#151312", "#6a615a", "#dcd7d3", "#bdb5ae"),
  R: sw("#bf472c", "#6f2212", "#de6b4e", "#f5e2da", "#efcbbd"),
  G: sw("#2d7646", "#133f22", "#45a066", "#dfeadd", "#c4dcc4"),
  Gold: sw("#cfa94a", "#82651c", "#e6c46a", "#f6edd3", "#efdeaa"),
  Artifact: sw("#97a5ad", "#55626a", "#bccad1", "#e8ecee", "#d3dde2"),
  Colorless: sw("#c5c1bc", "#86817b", "#dcd8d3", "#f0eeeb", "#e1ded9"),
  Land: sw("#8a684a", "#4b3623", "#ad8963", "#ede3d6", "#dacab4"),
  Vehicle: sw("#6c4e36", "#362515", "#8f6d50", "#e7ddd1", "#ccb7a2"),
};
const MONO = ["W", "U", "B", "R", "G"];
const PAIRS = ["WU", "UB", "BR", "RG", "GW", "WB", "UR", "BG", "RW", "GU"];
const swatchOf = (key: string) => PALETTE[key] ?? PALETTE.Gold!;

// ---- paths -------------------------------------------------------------------------------

type Box = [number, number, number, number];
const n = (v: number) => Math.round(v * 10) / 10;
const rect = ([x0, y0, x1, y1]: Box) => `M${n(x0)} ${n(y0)}H${n(x1)}V${n(y1)}H${n(x0)}Z`;
const K = 0.5523;
/** A rectangle with rounded corners (clockwise). */
function round_([x0, y0, x1, y1]: Box, r: number) {
  r = Math.min(r, (x1 - x0) / 2, (y1 - y0) / 2);
  if (r <= 0) return rect([x0, y0, x1, y1]);
  const k = r * (1 - K);
  return `M${n(x0 + r)} ${n(y0)}H${n(x1 - r)}C${n(x1 - k)} ${n(y0)} ${n(x1)} ${n(y0 + k)} ${n(x1)} ${n(y0 + r)}V${n(y1 - r)}C${n(x1)} ${n(y1 - k)} ${n(x1 - k)} ${n(y1)} ${n(x1 - r)} ${n(y1)}H${n(x0 + r)}C${n(x0 + k)} ${n(y1)} ${n(x0)} ${n(y1 - k)} ${n(x0)} ${n(y1 - r)}V${n(y0 + r)}C${n(x0)} ${n(y0 + k)} ${n(x0 + k)} ${n(y0)} ${n(x0 + r)} ${n(y0)}Z`;
}
/** A bar with fully rounded ends, as name and type bars have. */
const pill = (b: Box) => round_(b, (b[3] - b[1]) / 2);
const grow = ([x0, y0, x1, y1]: Box, by: number): Box => [x0 - by, y0 - by, x1 + by, y1 + by];
/** A ring: the area between two outlines (drawn even-odd). */
const ring = (outer: string, inner: string) => ({ d: `${outer}${inner}`, fillRule: "evenodd" });
const circle = (cx: number, cy: number, r: number) => round_([cx - r, cy - r, cx + r, cy + r], r);
/** A slice of a circle from angle a to b (radians, clockwise from up). */
function wedge(cx: number, cy: number, r: number, a: number, b: number) {
  const steps = Math.max(2, Math.ceil(((b - a) / (Math.PI * 2)) * 48));
  let d = `M${n(cx)} ${n(cy)}`;
  for (let i = 0; i <= steps; i++) {
    const t = a + ((b - a) * i) / steps;
    d += `L${n(cx + Math.sin(t) * r)} ${n(cy - Math.cos(t) * r)}`;
  }
  return d + "Z";
}

// ---- layers ------------------------------------------------------------------------------

let next = 0;
const id = (prefix: string) => `${prefix}-${++next}`;
type Layer = Record<string, unknown>;
const base = (kind: string, name: string, visible = true, more: Layer = {}): Layer => ({ kind, id: id(kind[0]!), name, visible, opacity: 1, blend: "normal", clip: false, ...more });
const group = (name: string, children: Layer[], visible = true, more: Layer = {}): Layer => base("group", name, visible, { passThrough: true, children, ...more });
const solid = (c: Rgb, a = 1) => ({ type: "solid", color: rgba(c, a) });
function shape(name: string, path: string | { d: string; fillRule: string }, fill: unknown, more: Layer = {}, visible = true): Layer {
  return base("shape", name, visible, { path: typeof path === "string" ? { d: path } : path, fill, ...more });
}
/** Left to right from one color to another, the change in the middle: a two-color (hybrid) part. */
function split(a: Rgb, b: Rgb, [x0, , x1]: Box, alpha = 1, soft = 0.08) {
  return { type: "gradient", gradient: { stops: [{ offset: 0, color: rgba(a, alpha) }, { offset: 0.5 - soft, color: rgba(a, alpha) }, { offset: 0.5 + soft, color: rgba(b, alpha) }, { offset: 1, color: rgba(b, alpha) }] }, start: { x: x0, y: 0 }, end: { x: x1, y: 0 } };
}
/** One color, or a pair split down the middle, filling across a box. */
function paint(key: string, pick: (s: Swatch) => Rgb, across: Box, alpha = 1) {
  if (key.length === 2 && MONO.includes(key[0]!) && MONO.includes(key[1]!)) return split(pick(swatchOf(key[0]!)), pick(swatchOf(key[1]!)), across, alpha);
  return solid(pick(swatchOf(key)), alpha);
}

// Effects.
const FX = { enabled: true, blend: "normal", opacity: 1 };
const black: Rgb = [0, 0, 0];
const white: Rgb = [1, 1, 1];
const bevel = (size: number, soften = 4, depth = 1, highlight = 0.55, shadow = 0.5) => ({
  type: "bevel", enabled: true, style: "inner", technique: "chiselHard", direction: "up", depth, size, soften, angle: 120, altitude: 32,
  highlight: { color: rgba(white), blend: "screen", opacity: highlight }, shadow: { color: rgba(black), blend: "multiply", opacity: shadow },
});
const dropShadow = (distance: number, size: number, opacity = 0.55) => ({ type: "dropShadow", ...FX, blend: "multiply", opacity, color: rgba(black), angle: 120, distance, spread: 0, size });
const innerShadow = (distance: number, size: number, opacity = 0.45) => ({ type: "innerShadow", ...FX, blend: "multiply", opacity, color: rgba(black), angle: 120, distance, choke: 0, size });
const stroke = (c: Rgb, size: number, position = "inside", opacity = 1) => ({ type: "stroke", ...FX, opacity, color: rgba(c), size, position });
/** Light in the middle, shade toward the edges: depth without a texture. */
const vignette = (opacity: number) => ({ type: "gradientOverlay", ...FX, blend: "softLight", opacity, gradient: { stops: [{ offset: 0, color: [1, 1, 1, 1] }, { offset: 1, color: [0, 0, 0, 1] }] }, style: "radial", angle: 90, scale: 1.3 });
/** A faint top-to-bottom sheen. */
const sheen = (opacity: number) => ({ type: "gradientOverlay", ...FX, blend: "softLight", opacity, gradient: { stops: [{ offset: 0, color: [1, 1, 1, 1] }, { offset: 1, color: [0, 0, 0, 1] }] }, style: "linear", angle: 90, scale: 1 });

// Text layers, at the sizes and places card text has (so fitting works as on the imported templates).
type TextOpts = { name: string; origin?: [number, number]; box?: Box; font: string; size: number; color?: Rgb; align?: string; visible?: boolean; runs?: Layer[]; leading?: number; tracking?: number; effects?: unknown[] };
function text(o: TextOpts): Layer {
  const [x, y, x1, y1] = o.box ?? [o.origin![0], o.origin![1] - o.size, o.origin![0] + o.size * 6, o.origin![1]];
  return base("text", o.name, o.visible ?? true, {
    box: { x, y, w: x1 - x, h: y1 - y },
    ...(o.origin ? { origin: { x: o.origin[0], y: o.origin[1] } } : {}),
    content: { runs: o.runs ?? [{ text: o.name }] },
    style: { font: o.font, size: o.size, color: rgba(o.color ?? black), align: o.align ?? "left", ...(o.leading ? { leading: o.leading } : {}), ...(o.tracking ? { tracking: o.tracking } : {}) },
    fit: "none",
    ...(o.effects ? { effects: o.effects } : {}),
  });
}
const BELEREN = "BelerenProxy-Bold";
const PLANTIN = "PlantinMTPro-Regular";
const GOTHAM = "Gotham-Medium";

/** A hidden box the engine reads a place from. */
const ref = (name: string, b: Box) => shape(name, rect(b), solid([0.5, 0.5, 0.5]), {}, false);

/** The thin line between rules and flavor text: a group the engine moves as a whole. */
const divider = (x0: number, x1: number, y: number, c: Rgb) =>
  group("Divider", [shape("Line", { d: `${round_([x0, y - 3, x1, y + 3], 3)}`, fillRule: "nonzero" }, { type: "gradient", gradient: { stops: [{ offset: 0, color: rgba(c, 0) }, { offset: 0.2, color: rgba(c, 0.8) }, { offset: 0.8, color: rgba(c, 0.8) }, { offset: 1, color: rgba(c, 0) }] }, start: { x: x0, y }, end: { x: x1, y } })], false);

/** The credit lines on the black border at the foot of a modern card (collector, set, artist). */
/** Where a printer cuts the card, shown as Proxyshop's templates do: the bleed outside it in dark grey, hidden until turned on. Measured from their Border Crop layer. */
function borderCrop(): Layer {
  return shape("Border Crop", ring(rect([0, 0, W, H]), round_([145, 144, W - 145, H - 144], 143)), solid([66 / 255, 66 / 255, 66 / 255]), {}, false);
}

function modernLegal(): Layer {
  const style = { font: GOTHAM, size: 68, color: white, tracking: 40 };
  return group("Legal", [
    group("Collector", [
      text({ name: "Bottom", origin: [326, 4178], ...style, runs: [{ text: "SET" }, { text: " • ", tracking: 0 }, { text: "EN" }, { text: " ", font: "Proxyglyph", size: 74, tracking: 200 }, { text: "a", font: "Proxyglyph", size: 83, tracking: 200 }, { text: "Artist", font: "BelerenSmallCaps-Bold", size: 77, tracking: 0, bold: true }] }),
      text({ name: "Top", origin: [327, 4102], ...style, tracking: 125, runs: [{ text: "001/999 M" }] }),
    ], false),
    text({ name: "Set", origin: [329, 4176], ...style, runs: [{ text: " • EN" }] }),
    text({ name: "Artist", origin: [329, 4101], font: "Proxyglyph", size: 83, color: white, tracking: 200, runs: [{ text: "a" }, { text: "Artist", font: "BelerenSmallCaps-Bold", size: 77, tracking: 0, bold: true }] }),
  ]);
}

// ---- the modern frame (normal, full art, extended) -----------------------------------------------

type Modern = {
  id: string;
  name: string;
  /** Which of the engine's records draws on it. */
  file: string;
  /** Inside the black border: what the colored frame covers. */
  frame: Box;
  /** Where the art is framed, and where it shows through the frame. */
  art: Box;
  /** Glass: the frame is see-through over the art (full art). */
  glass: boolean;
  /** The art runs out to the card's sides (extended): the border and frame leave it be. */
  wideArt: boolean;
};

const NAME_BAR: Box = [292, 352, 2972, 574];
const TYPE_BAR: Box = [292, 2506, 2972, 2730];
const TEXTBOX: Box = [330, 2752, 2934, 3994];
const PT_BOX: Box = [2462, 3846, 2946, 4108];
const ART_WINDOW: Box = [357, 609, 2907, 2462];

function modern(t: Modern): { doc: Layer; manifest: Layer } {
  next = 0;
  const frameShape = round_(t.frame, 46);
  // What the art shows through: a window in the frame, or (glass, extended) more of it.
  // (The band of extended art is cut only as wide as the frame: beyond it, the border is cut instead.)
  const hole = t.wideArt ? rect([t.frame[0], t.art[1], t.frame[2], t.art[3]]) : t.glass ? "" : round_(ART_WINDOW, 10);
  const bgPath = hole ? ring(frameShape, hole) : frameShape;

  // Background: the frame's color over the whole card, the art window cut out.
  const backgrounds = ["Vehicle", "Gold", "Land", "Colorless", "Artifact", ...MONO, ...PAIRS].map((key) =>
    t.glass
      ? // Full art: only a colored line round the inside of the border.
        shape(key, ring(frameShape, round_(grow(t.frame, -26), 30)), paint(key, (s) => s.pin, t.frame), { effects: [bevel(10, 2)] }, false)
      : shape(key, bgPath, paint(key, (s) => s.frame, t.frame), { effects: [vignette(0.55), innerShadow(0, 40, 0.5)] }, false),
  );

  // Pinlines and textbox: a line round the art window, and the textbox with its own line.
  const textboxAlpha = t.glass ? 0.86 : 1;
  const pinlines = (land: boolean) =>
    [...(land ? ["Land"] : ["Artifact", "Colorless"]), "Gold", ...MONO, ...PAIRS].map((key) => {
      const s = (pick: (s: Swatch) => Rgb) => paint(key, pick, TEXTBOX, textboxAlpha);
      const boxTint = land && key !== "Land" ? paint(key, (sw) => mixRgb(sw.box, PALETTE.Land!.box, 0.55), TEXTBOX, textboxAlpha) : s((sw) => sw.box);
      const parts: Layer[] = [];
      if (!t.glass && !t.wideArt) parts.push(shape("Art Line", ring(round_(grow(ART_WINDOW, 18), 20), round_(ART_WINDOW, 10)), paint(key, (sw) => sw.pin, t.frame), { effects: [bevel(8, 2, 1, 0.6, 0.6), dropShadow(4, 10, 0.4)] }));
      parts.push(shape("Textbox", round_(TEXTBOX, 16), boxTint, { effects: [innerShadow(6, 26, 0.35), sheen(0.25)] }));
      parts.push(shape("Textbox Line", ring(round_(grow(TEXTBOX, 16), 26), round_(TEXTBOX, 16)), paint(key, (sw) => sw.pin, TEXTBOX), { effects: [bevel(8, 2, 1, 0.6, 0.6), dropShadow(4, 10, 0.4)] }));
      return group(key, parts, false);
    });

  // Name and type bars.
  const barFill = (key: string) => solid(swatchOf(key).bar, t.glass ? 0.9 : 1);
  const twins = ["Artifact", "Colorless", "Gold", "Land", ...MONO].map((key) =>
    group(key, [
      shape("Card Name", pill(NAME_BAR), barFill(key), { effects: [bevel(14, 6), stroke(swatchOf(key).deep, 6, "outside"), dropShadow(10, 18)] }),
      shape("Typeline", pill(TYPE_BAR), barFill(key), { effects: [bevel(14, 6), stroke(swatchOf(key).deep, 6, "outside"), dropShadow(10, 18)] }),
    ], false),
  );
  const ptBoxes = ["Artifact", "Colorless", "Gold", "Land", "Vehicle", ...MONO].map((key) =>
    shape(key, round_(PT_BOX, 60), key === "Vehicle" ? solid(PALETTE.Vehicle!.frame) : barFill(key), { effects: [bevel(14, 6), stroke(swatchOf(key).deep, 6, "outside"), dropShadow(10, 18)] }, false),
  );

  // The legendary crown: an arch over the name bar, in the pinlines' color.
  const crownPath = (() => {
    const [x0, , x1] = NAME_BAR;
    const top = t.frame[1] - 40;
    const base = NAME_BAR[1] + 40;
    const mid = (x0 + x1) / 2;
    return `M${x0 + 120} ${base}C${x0 + 160} ${top + 90} ${x0 + 420} ${top + 70} ${mid - 520} ${top + 40}C${mid - 260} ${top + 10} ${mid - 120} ${top - 30} ${mid} ${top - 60}C${mid + 120} ${top - 30} ${mid + 260} ${top + 10} ${mid + 520} ${top + 40}C${x1 - 420} ${top + 70} ${x1 - 160} ${top + 90} ${x1 - 120} ${base}Z`;
  })();
  const crowns = ["Artifact", "Colorless", "Gold", "Land", ...MONO, ...PAIRS].map((key) =>
    shape(key, crownPath, paint(key, (s) => s.pin, NAME_BAR), { effects: [bevel(16, 6), stroke(swatchOf(key.length === 2 && MONO.includes(key[0]!) ? key[0]! : key).deep, 6, "outside"), dropShadow(8, 16)] }, false),
  );

  // The color indicator: a disc left of the type line, in slices.
  // Every combination of three or more, in WUBRG order, besides the single colors and the pairs.
  const many: string[] = [];
  for (let mask = 1; mask < 32; mask++) {
    const k = MONO.filter((_, i) => mask & (1 << i)).join("");
    if (k.length >= 3) many.push(k);
  }
  const indicators = [...MONO, ...PAIRS, ...many].map((key) => {
    const colors = [...key];
    const [cx, cy, r] = [405, 2618, 50];
    const slices = colors.map((c, i) => shape(c, wedge(cx, cy, r, (i / colors.length) * Math.PI * 2, ((i + 1) / colors.length) * Math.PI * 2), solid(swatchOf(c).frame)));
    return group(key, [...slices, shape("Ring", ring(circle(cx, cy, r + 6), circle(cx, cy, r)), solid(black))], false);
  });

  // The black border, with the art kept clear of it where it runs out to the sides (the frame and
  // the art band as one outline, as even-odd would cancel where they overlap).
  const borderShape = t.wideArt ? { d: `${rect([0, 0, W, H])}${unionFrameArt(t.frame, t.art)}`, fillRule: "evenodd" } : ring(rect([0, 0, W, H]), frameShape);

  const textGroup = group("Text and Icons", [
    ref("Textbox Reference", [349, 2752, 2915, 3993]),
    ref("PT Reference", [2467, 3845, 2939, 4107]),
    ref("Expansion Reference", [2728, 2523, 2898, 2699]),
    divider(500, 2764, 3300, swatchOf("B").deep),
    text({ name: "Rules Text - Creature", box: [389, 2794, 2875, 3950], font: PLANTIN, size: 150, leading: 1, visible: false, runs: [{ text: "Rules text" }] }),
    text({ name: "Rules Text - Noncreature", box: [389, 2794, 2875, 3950], font: PLANTIN, size: 150, leading: 1, visible: false, runs: [{ text: "Rules text" }] }),
    text({ name: "Typeline Shift", origin: [514, 2650], font: BELEREN, size: 132, visible: false, runs: [{ text: "Type" }] }),
    text({ name: "Typeline", origin: [385, 2650], font: BELEREN, size: 132, runs: [{ text: "Creature — Type" }] }),
    text({ name: "Power / Toughness", origin: [2704, 4030], font: BELEREN, size: 159, align: "center", visible: false, runs: [{ text: "0/0" }] }),
    text({ name: "Mana Cost", origin: [2913, 506], font: PLANTIN, size: 179, align: "right", runs: [{ text: "" }] }),
    text({ name: "Card Name", origin: [386, 510], font: BELEREN, size: 156, runs: [{ text: "Card Name" }] }),
  ]);

  const children: Layer[] = [
    // Where the art goes, until there is some.
    shape("Layer 1", rect(t.glass ? t.frame : t.wideArt ? [0, t.art[1], W, t.art[3]] : ART_WINDOW), { type: "gradient", gradient: { stops: [{ offset: 0, color: [0.32, 0.34, 0.37, 1] }, { offset: 1, color: [0.18, 0.19, 0.21, 1] }] }, start: { x: 0, y: t.art[1] }, end: { x: 0, y: t.art[3] } }),
    ref("Full Art Frame", t.frame),
    ref("Art Frame", t.art),
    group("Background", backgrounds),
    group("Land Pinlines & Textbox", pinlines(true)),
    group("Pinlines & Textbox", pinlines(false)),
    group("Border", [shape("Normal Border", borderShape, solid([0.05, 0.05, 0.055]))]),
    group("Legendary Crown", crowns),
    group("Name & Title Boxes", twins),
    group("PT Box", ptBoxes),
    group("Color Indicator", indicators),
    textGroup,
    modernLegal(),
    borderCrop(),
  ];
  const doc = { version: 1, width: W, height: H, dpi: 1200, assets: {}, root: group("Root", children) };
  return { doc, manifest: manifestFor(t, doc) };
}

/** The frame and the art band as one outline, for a border with both cut out of it. */
function unionFrameArt(frame: Box, art: Box) {
  // Trace round: the frame's top edge, out along the art band at each side, and the frame's foot.
  const [fx0, fy0, fx1, fy1] = frame;
  const [, ay0, , ay1] = art;
  return `M${fx0} ${fy0}H${fx1}V${ay0}H${W}V${ay1}H${fx1}V${fy1}H${fx0}V${ay1}H0V${ay0}H${fx0}Z`;
}

// ---- the classic frame (and its extended art) -------------------------------------------------

/**
 * The classic frame with a band taken out of it for wide art: its top part and its foot, each with
 * its outer corners rounded. With `joined`, the outline of the frame and the band together instead
 * (what the border goes around).
 */
function classicAroundBand([x0, y0, x1, y1]: Box, [, b0, , b1]: Box, r: number, joined = false) {
  const k = r * (1 - K);
  const topLeft = `V${n(y0 + r)}C${n(x0)} ${n(y0 + k)} ${n(x0 + k)} ${n(y0)} ${n(x0 + r)} ${n(y0)}`;
  const topRight = `H${n(x1 - r)}C${n(x1 - k)} ${n(y0)} ${n(x1)} ${n(y0 + k)} ${n(x1)} ${n(y0 + r)}`;
  const footRight = `V${n(y1 - r)}C${n(x1)} ${n(y1 - k)} ${n(x1 - k)} ${n(y1)} ${n(x1 - r)} ${n(y1)}`;
  const footLeft = `H${n(x0 + r)}C${n(x0 + k)} ${n(y1)} ${n(x0)} ${n(y1 - k)} ${n(x0)} ${n(y1 - r)}`;
  if (joined) return `M${n(x0)} ${n(b0)}${topLeft}${topRight}V${n(b0)}H${W}V${n(b1)}H${n(x1)}${footRight}${footLeft}V${n(b1)}H0V${n(b0)}Z`;
  return `M${n(x0)} ${n(b0)}${topLeft}${topRight}V${n(b0)}Z` + `M${n(x1)} ${n(b1)}${footRight}${footLeft}V${n(b1)}Z`;
}

type Classic = { id: string; name: string; file: string; art: Box; wideArt: boolean };
const CLASSIC_FRAME: Box = [190, 196, 3074, 4244];

function classicFrame(t: Classic): { doc: Layer; manifest: Layer } {
  next = 0;
  const textbox: Box = [439, 2653, 2827, 3820];
  const landTextbox: Box = [464, 2665, 2802, 3808];
  // With wide art, the art runs in a band across the whole card, through the frame and the border to
  // both edges; the frame is what is left above and below it.
  const band: Box = [0, t.art[1], W, t.art[3]];
  const frameShape = t.wideArt ? classicAroundBand(CLASSIC_FRAME, band, 60) : round_(CLASSIC_FRAME, 60);
  const artHole = t.wideArt ? "" : rect(t.art);

  /** One color's whole frame: the stone, the art window's bevel, the textbox. */
  const frame = (key: string, land: boolean): Layer => {
    const sw = swatchOf(key.length === 2 ? key[0]! : key);
    const box = land ? landTextbox : textbox;
    const across = CLASSIC_FRAME;
    const stone = paint(key, (s) => s.frame, across);
    const boxFill = land ? paint(key, (s) => mixRgb(s.box, PALETTE.Land!.box, 0.5), box) : paint(key, (s) => s.box, box);
    return group(key, [
      shape("Frame", ring(frameShape, `${artHole}${rect(box)}`), stone, { effects: [vignette(0.6), innerShadow(0, 60, 0.55), bevel(18, 8, 1, 0.35, 0.45)] }),
      t.wideArt
        ? shape("Art Bevel", `${rect([CLASSIC_FRAME[0], band[1] - 22, CLASSIC_FRAME[2], band[1]])}${rect([CLASSIC_FRAME[0], band[3], CLASSIC_FRAME[2], band[3] + 22])}`, paint(key, (s) => s.deep, across), { effects: [bevel(20, 4, 1.4, 0.45, 0.6)] })
        : shape("Art Bevel", ring(rect(grow(t.art, 22)), artHole), paint(key, (s) => s.deep, across), { effects: [bevel(20, 4, 1.4, 0.45, 0.6)] }),
      shape("Textbox", rect(box), boxFill, { effects: [innerShadow(8, 30, 0.45), sheen(0.2)] }),
      shape("Textbox Bevel", ring(rect(grow(box, 18)), rect(box)), solid(sw.deep), { effects: [bevel(16, 3, 1.4, 0.35, 0.6)] }),
    ], false);
  };

  // White words with a thin dark outline and a shadow read on light stone as on dark.
  const shadowed = [stroke([0.08, 0.07, 0.06], 5, "outside", 0.9), dropShadow(6, 6, 0.85)];
  const textGroup = group("Text and Icons", [
    ref("Textbox Reference Land", landTextbox),
    ref("Textbox Reference", textbox),
    ref("Expansion Reference Land", [2664, 2459, 2830, 2614]),
    ref("Expansion Reference", [2664, 2451, 2830, 2606]),
    divider(640, 2626, 3300, swatchOf("B").deep),
    text({ name: "Power / Toughness", origin: [2753, 4039], font: "PlantinMTPro-Bold", size: 187, color: white, align: "center", visible: false, runs: [{ text: "0/0" }], effects: shadowed }),
    text({ name: "Rules Text", box: [488, 2675, 2777, 3800], font: PLANTIN, size: 150, leading: 1, visible: false, runs: [{ text: "Rules text" }] }),
    text({ name: "Card Name", origin: [456, 461], font: "Magic:theGathering", size: 180, color: white, runs: [{ text: "Card Name" }], effects: shadowed }),
    text({ name: "Typeline Shift", origin: [575, 2581], font: PLANTIN, size: 144, color: white, visible: false, runs: [{ text: "Type" }], effects: shadowed }),
    text({ name: "Typeline", origin: [447, 2581], font: PLANTIN, size: 144, color: white, runs: [{ text: "Creature — Type" }], effects: shadowed }),
    text({ name: "Mana Cost", origin: [2903, 460], font: PLANTIN, size: 180, align: "right", runs: [{ text: "" }] }),
  ]);
  const legal = group("Legal", [
    ref("Collector Reference", [431, 3856, 2835, 4134]),
    text({ name: "Collector", origin: [1632, 4062], font: GOTHAM, size: 67, color: white, align: "center", tracking: 80, visible: false, runs: [{ text: "NUM • SET" }], effects: shadowed }),
    text({ name: "Set", origin: [1635, 4062], font: GOTHAM, size: 67, color: white, align: "center", tracking: 80, runs: [{ text: "SET • EN" }], effects: shadowed }),
    text({ name: "Artist", origin: [1632, 3979], font: PLANTIN, size: 117, color: white, align: "center", runs: [{ text: "Illus. Artist" }], effects: shadowed }),
  ]);
  const children: Layer[] = [
    shape("Layer 1", rect(t.wideArt ? band : t.art), { type: "gradient", gradient: { stops: [{ offset: 0, color: [0.32, 0.34, 0.37, 1] }, { offset: 1, color: [0.18, 0.19, 0.21, 1] }] }, start: { x: 0, y: t.art[1] }, end: { x: 0, y: t.art[3] } }),
    ref("Full Art Frame", [423, 518, 2840, 3867]),
    ref("Art Frame", t.art),
    group("Land", ["Gold", "Land", ...MONO, ...PAIRS].map((k) => frame(k, true))),
    group("Nonland", ["Colorless", "Gold", "Artifact", "Vehicle", ...PAIRS, ...MONO].map((k) => frame(k, false))),
    group("Border", [shape("Normal", t.wideArt ? ring(rect([0, 0, W, H]), classicAroundBand(CLASSIC_FRAME, band, 60, true)) : ring(rect([0, 0, W, H]), frameShape), solid([0.04, 0.04, 0.045]))]),
    textGroup,
    legal,
    borderCrop(),
  ];
  const doc = { version: 1, width: W, height: H, dpi: 1200, assets: {}, root: group("Root", children) };
  return { doc, manifest: manifestFor(t, doc) };
}

// ---- manifests -----------------------------------------------------------------------------

type Node = { id: string; name: string; kind: string; children?: Node[] };
/** A layer's id by its path of names from the top. */
function find(doc: { root: Node }, ...names: string[]): string {
  let at: Node | undefined = doc.root;
  for (const name of names) at = at?.children?.find((c) => c.name === name);
  if (!at) throw new Error(`No layer ${names.join(" / ")}`);
  return at.id;
}
const byName = (doc: { root: Node }, groupName: string) => {
  const g = (doc.root.children ?? []).find((c) => c.name === groupName);
  return Object.fromEntries((g?.children ?? []).map((c) => [c.name, c.id]));
};

function manifestFor(t: { id: string; name: string; file: string }, docIn: Layer) {
  const doc = docIn as unknown as { root: Node };
  const classic = t.file === "cardsmith-classic" || t.file === "cardsmith-classic-extended";
  const text = (name: string) => find(doc, "Text and Icons", name);
  const bindings = classic
    ? {
        kind: "raster", layouts: ["normal"],
        artRefs: { normal: find(doc, "Art Frame"), fullArt: find(doc, "Full Art Frame") },
        groups: { text: find(doc, "Text and Icons"), legal: find(doc, "Legal"), border: find(doc, "Border") },
        text: { name: text("Card Name"), mana: text("Mana Cost"), type: text("Typeline"), typeShift: text("Typeline Shift"), pt: text("Power / Toughness"), artist: find(doc, "Legal", "Artist"), set: find(doc, "Legal", "Set"), collector: find(doc, "Legal", "Collector") },
        textRefs: { textbox: text("Textbox Reference"), expansion: text("Expansion Reference") },
        toggles: { border: byName(doc, "Border") }, layers: { divider: text("Divider") }, art: find(doc, "Layer 1"),
      }
    : {
        kind: "raster", layouts: ["normal"],
        artRefs: { normal: find(doc, "Art Frame"), fullArt: find(doc, "Full Art Frame") },
        groups: { text: find(doc, "Text and Icons"), legal: find(doc, "Legal"), border: find(doc, "Border") },
        text: { name: text("Card Name"), mana: text("Mana Cost"), type: text("Typeline"), typeShift: text("Typeline Shift"), pt: text("Power / Toughness"), artist: find(doc, "Legal", "Artist"), set: find(doc, "Legal", "Set"), collector: find(doc, "Legal", "Collector"), rulesCreature: text("Rules Text - Creature"), rulesNoncreature: text("Rules Text - Noncreature") },
        textRefs: { textbox: text("Textbox Reference"), pt: text("PT Reference"), expansion: text("Expansion Reference") },
        toggles: {
          background: byName(doc, "Background"), pinlines: byName(doc, "Pinlines & Textbox"), landPinlines: byName(doc, "Land Pinlines & Textbox"),
          twins: byName(doc, "Name & Title Boxes"), ptBox: byName(doc, "PT Box"), crown: byName(doc, "Legendary Crown"), colorIndicator: byName(doc, "Color Indicator"), border: byName(doc, "Border"),
        },
        layers: { divider: text("Divider") }, art: find(doc, "Layer 1"),
      };
  return { id: t.id, name: t.name, version: VERSION, builtIn: true, source: { file: `${t.file}.psd` }, width: W, height: H, dpi: 1200, warnings: [], bindings };
}

// ---- the five ------------------------------------------------------------------------------

const MODERN_FRAME: Box = [250, 256, 3014, 4016];
const templates = [
  modern({ id: "cardsmith-normal", name: "Cardsmith Normal", file: "cardsmith-normal", frame: MODERN_FRAME, art: ART_WINDOW, glass: false, wideArt: false }),
  modern({ id: "cardsmith-fullart", name: "Cardsmith Full Art", file: "cardsmith-fullart", frame: MODERN_FRAME, art: MODERN_FRAME, glass: true, wideArt: false }),
  modern({ id: "cardsmith-extended", name: "Cardsmith Extended", file: "cardsmith-extended", frame: [250, 256, 3014, 4016], art: [144, 513, 3120, 2718], glass: false, wideArt: true }),
  classicFrame({ id: "cardsmith-classic", name: "Cardsmith Classic", file: "cardsmith-classic", art: [472, 537, 2793, 2400], wideArt: false }),
  classicFrame({ id: "cardsmith-classic-extended", name: "Cardsmith Classic Extended", file: "cardsmith-classic-extended", art: [472, 537, 2793, 2400], wideArt: true }),
];
for (const t of templates) {
  const folder = join(OUT, (t.manifest as { id: string }).id);
  mkdirSync(folder, { recursive: true });
  writeFileSync(join(folder, "doc.json"), JSON.stringify(t.doc));
  writeFileSync(join(folder, "manifest.json"), JSON.stringify(t.manifest, null, 1));
  console.log(folder);
}
