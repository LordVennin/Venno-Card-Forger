/**
 * Layer effects as the Properties tab edits them: what a new effect of each kind starts as, the
 * settings each kind has, looks (sets of effects saved under a name, a few built in), and the
 * effects copied from one layer to paste onto another.
 */
import type { Effect, EffectType } from "@cardsmith/doc";

/** Each kind's name, in the order the Add menu lists them (Photoshop's order). */
export const EFFECT_KINDS: [EffectType, string][] = [
  ["bevel", "Bevel"],
  ["stroke", "Stroke"],
  ["innerShadow", "Inner shadow"],
  ["innerGlow", "Inner glow"],
  ["colorOverlay", "Color overlay"],
  ["gradientOverlay", "Gradient overlay"],
  ["outerGlow", "Outer glow"],
  ["dropShadow", "Drop shadow"],
];
export const EFFECT_NAMES: Record<string, string> = Object.fromEntries(EFFECT_KINDS);

/** A new effect of a kind, with settings that suit a card (sizes in card pixels, which are small on screen). */
export function newEffect(type: EffectType): Effect {
  const paint = { enabled: true, blend: "normal" as const, opacity: 1 };
  switch (type) {
    case "colorOverlay":
      return { type, ...paint, color: [0.8, 0.1, 0.1, 1] };
    case "gradientOverlay":
      return { type, ...paint, gradient: { stops: [{ offset: 0, color: [0, 0, 0, 1] }, { offset: 1, color: [1, 1, 1, 1] }] }, style: "linear", angle: 90, scale: 1 };
    case "stroke":
      return { type, ...paint, color: [0, 0, 0, 1], size: 6, position: "outside" };
    case "dropShadow":
      return { type, ...paint, blend: "multiply", opacity: 0.75, color: [0, 0, 0, 1], angle: 120, distance: 10, spread: 0, size: 12 };
    case "innerShadow":
      return { type, ...paint, blend: "multiply", opacity: 0.75, color: [0, 0, 0, 1], angle: 120, distance: 8, choke: 0, size: 10 };
    case "outerGlow":
      return { type, ...paint, blend: "screen", opacity: 0.75, color: [1, 1, 0.75, 1], spread: 0, size: 16 };
    case "innerGlow":
      return { type, ...paint, blend: "screen", opacity: 0.75, color: [1, 1, 0.75, 1], choke: 0, size: 16 };
    case "bevel":
      return {
        type, enabled: true, style: "inner", technique: "chiselHard", direction: "up", depth: 1, size: 8, soften: 0, angle: 120, altitude: 30,
        highlight: { color: [1, 1, 1, 1], blend: "screen", opacity: 0.75 },
        shadow: { color: [0, 0, 0, 1], blend: "multiply", opacity: 0.75 },
      };
  }
}

/** One setting of an effect, found by its path in the effect (`highlight.color`). */
export type Field =
  | { key: string; label: string; kind: "slider"; min: number; max: number; step?: number; unit?: string; percent?: boolean; title?: string }
  | { key: string; label: string; kind: "color" }
  | { key: string; label: string; kind: "blend" }
  | { key: string; label: string; kind: "choice"; options: [string, string][]; empty?: string }
  | { key: string; label: string; kind: "check" }
  | { key: string; label: string; kind: "gradient" };

const opacity: Field = { key: "opacity", label: "Opacity", kind: "slider", min: 0, max: 1, step: 0.01, percent: true };
const blend: Field = { key: "blend", label: "Blend", kind: "blend" };
const color: Field = { key: "color", label: "Color", kind: "color" };
const angle: Field = { key: "angle", label: "Angle", kind: "slider", min: -180, max: 180, unit: "°", title: "Where the light comes from, counter-clockwise from the right" };
const size = (max = 100): Field => ({ key: "size", label: "Size", kind: "slider", min: 0, max, unit: "px" });
const share = (key: string, label: string, title: string): Field => ({ key, label, kind: "slider", min: 0, max: 1, step: 0.01, percent: true, title });

/** The settings of each kind, in the order they are shown. */
export const FIELDS: Record<EffectType, Field[]> = {
  colorOverlay: [color, blend, opacity],
  gradientOverlay: [
    { key: "gradient", label: "Gradient", kind: "gradient" },
    { key: "style", label: "Style", kind: "choice", options: [["linear", "Linear"], ["radial", "Radial"]] },
    angle,
    { key: "scale", label: "Scale", kind: "slider", min: 0.1, max: 1.5, step: 0.01, percent: true, title: "100%: the gradient spans the layer exactly" },
    { key: "reverse", label: "Reverse", kind: "check" },
    blend,
    opacity,
  ],
  stroke: [color, size(50), { key: "position", label: "Position", kind: "choice", options: [["outside", "Outside"], ["inside", "Inside"], ["center", "Center"]] }, blend, opacity],
  dropShadow: [
    color,
    angle,
    { key: "distance", label: "Distance", kind: "slider", min: 0, max: 100, unit: "px" },
    share("spread", "Spread", "How much of the size is a hard edge instead of a soft one"),
    size(),
    { key: "contour", label: "Falloff", kind: "choice", options: [["linear", "Linear"], ["gaussian", "Gaussian"]], empty: "linear" },
    blend,
    opacity,
  ],
  innerShadow: [color, angle, { key: "distance", label: "Distance", kind: "slider", min: 0, max: 100, unit: "px" }, share("choke", "Choke", "How much of the size is a hard edge instead of a soft one"), size(), blend, opacity],
  outerGlow: [color, share("spread", "Spread", "How much of the size is a hard edge instead of a soft one"), size(), blend, opacity],
  innerGlow: [
    color,
    { key: "source", label: "From", kind: "choice", options: [["edge", "The edge"], ["center", "The middle"]], empty: "edge" },
    share("choke", "Choke", "How much of the size is a hard band instead of a soft one"),
    size(),
    blend,
    opacity,
  ],
  bevel: [
    { key: "style", label: "Style", kind: "choice", options: [["inner", "Inner"], ["outer", "Outer"]] },
    { key: "direction", label: "Direction", kind: "choice", options: [["up", "Up"], ["down", "Down"]] },
    { key: "depth", label: "Depth", kind: "slider", min: 0.01, max: 10, step: 0.01, percent: true },
    size(50),
    { key: "soften", label: "Soften", kind: "slider", min: 0, max: 30, unit: "px" },
    angle,
    { key: "altitude", label: "Altitude", kind: "slider", min: 0, max: 90, unit: "°", title: "How high the light is above the card" },
    { key: "highlight.color", label: "Highlight", kind: "color" },
    { key: "highlight.blend", label: "Blend", kind: "blend" },
    { key: "highlight.opacity", label: "Opacity", kind: "slider", min: 0, max: 1, step: 0.01, percent: true },
    { key: "shadow.color", label: "Shadow", kind: "color" },
    { key: "shadow.blend", label: "Blend", kind: "blend" },
    { key: "shadow.opacity", label: "Opacity", kind: "slider", min: 0, max: 1, step: 0.01, percent: true },
  ],
};

/** A setting's value, by its path. */
export function getField(effect: Effect, key: string): unknown {
  return key.split(".").reduce<unknown>((at, part) => (at as Record<string, unknown> | undefined)?.[part], effect);
}

/** The effect with one setting changed, by its path (nothing else in it is shared with the old one where it changed). */
export function setField(effect: Effect, key: string, value: unknown): Effect {
  const [head, ...rest] = key.split(".");
  const was = effect as unknown as Record<string, unknown>;
  if (!rest.length) return { ...was, [head!]: value } as unknown as Effect;
  return { ...was, [head!]: setField(was[head!] as Effect, rest.join("."), value) } as unknown as Effect;
}

// ---- looks ---------------------------------------------------------------------------

export type Look = { name: string; effects: Effect[]; builtIn?: boolean };

const with_ = <T extends EffectType>(type: T, change: Partial<Extract<Effect, { type: T }>>) => ({ ...newEffect(type), ...change }) as Effect;

/** Looks that come with the app. */
export const BUILT_IN: Look[] = [
  { name: "Text shadow", builtIn: true, effects: [with_("dropShadow", { opacity: 0.85, angle: 135, distance: 4, size: 6 })] },
  { name: "Outline", builtIn: true, effects: [with_("stroke", { size: 5 })] },
  { name: "Soft glow", builtIn: true, effects: [with_("outerGlow", { color: [1, 1, 1, 1], opacity: 0.9, size: 24 })] },
  { name: "Embossed", builtIn: true, effects: [with_("bevel", { size: 6, soften: 2 }), with_("dropShadow", { opacity: 0.5, distance: 3, size: 6 })] },
  { name: "Inset", builtIn: true, effects: [with_("innerShadow", { opacity: 0.6, distance: 4, size: 8 })] },
];

const KEY = "cardsmith.looks";

function stored(): Look[] {
  try {
    const list = JSON.parse(localStorage.getItem(KEY) ?? "[]");
    return Array.isArray(list) ? list.filter((l) => l && typeof l.name === "string" && Array.isArray(l.effects)) : [];
  } catch {
    return [];
  }
}

/** Looks saved by the user (remembered in local storage), and the effects copied from a layer. */
export const fx = $state({ looks: stored(), copied: null as Effect[] | null });

function keep() {
  try {
    localStorage.setItem(KEY, JSON.stringify(fx.looks));
  } catch {
    // Not remembered; it still works until the window closes.
  }
}

/** Save effects as a look under a name (replacing one of the same name). */
export function saveLook(name: string, effects: Effect[]) {
  const clean = name.trim();
  if (!clean || !effects.length) return;
  fx.looks = [...fx.looks.filter((l) => l.name !== clean), { name: clean, effects: JSON.parse(JSON.stringify(effects)) as Effect[] }];
  keep();
}

export function forgetLook(name: string) {
  fx.looks = fx.looks.filter((l) => l.name !== name);
  keep();
}
