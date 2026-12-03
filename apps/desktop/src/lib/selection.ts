/**
 * Selections as masks: how much of each document pixel is selected (0..255),
 * over the rectangle the selection reaches. A rectangle, a lasso and the magic
 * wand all make one; they combine (add, take away), invert and feather the
 * same way, and every action on a selection takes one.
 */
import type { Selection } from "./core";

/** How a new selection joins the one there is: Shift adds, Ctrl (or Alt) takes away. */
export type Combine = "replace" | "add" | "subtract";

/** How much of a document pixel is selected. */
export function at(s: Selection, x: number, y: number): number {
  return x < s.x || y < s.y || x >= s.x + s.w || y >= s.y + s.h ? 0 : s.mask[(y - s.y) * s.w + (x - s.x)]!;
}

/** The same selection cut to the part that holds something; null when nothing is selected. */
export function trim(s: Selection): Selection | null {
  let [x0, y0, x1, y1] = [s.w, s.h, 0, 0];
  for (let y = 0; y < s.h; y++) {
    for (let x = 0; x < s.w; x++) {
      if (s.mask[y * s.w + x]) [x0, y0, x1, y1] = [Math.min(x0, x), Math.min(y0, y), Math.max(x1, x + 1), Math.max(y1, y + 1)];
    }
  }
  if (x1 <= x0) return null;
  const w = x1 - x0;
  const mask = new Uint8Array(w * (y1 - y0));
  for (let y = y0; y < y1; y++) mask.set(s.mask.subarray(y * s.w + x0, y * s.w + x1), (y - y0) * w);
  return { x: s.x + x0, y: s.y + y0, w, h: y1 - y0, mask };
}

/** A new selection joined to the one there is (none: it simply is the new one). */
export function combine(was: Selection | null, next: Selection | null, how: Combine): Selection | null {
  if (how === "replace" || !was) return how === "subtract" ? null : next && trim(next);
  if (!next) return was;
  if (how === "subtract") {
    const mask = was.mask.slice();
    for (let y = 0; y < was.h; y++) {
      for (let x = 0; x < was.w; x++) {
        const i = y * was.w + x;
        mask[i] = Math.round((mask[i]! * (255 - at(next, was.x + x, was.y + y))) / 255);
      }
    }
    return trim({ ...was, mask });
  }
  const [x0, y0] = [Math.min(was.x, next.x), Math.min(was.y, next.y)];
  const [x1, y1] = [Math.max(was.x + was.w, next.x + next.w), Math.max(was.y + was.h, next.y + next.h)];
  const out: Selection = { x: x0, y: y0, w: x1 - x0, h: y1 - y0, mask: new Uint8Array((x1 - x0) * (y1 - y0)) };
  for (let y = 0; y < out.h; y++) {
    for (let x = 0; x < out.w; x++) out.mask[y * out.w + x] = Math.max(at(was, x0 + x, y0 + y), at(next, x0 + x, y0 + y));
  }
  return out;
}

/** Everything of the document that the selection leaves, selected. */
export function invert(s: Selection | null, width: number, height: number): Selection | null {
  const out: Selection = { x: 0, y: 0, w: width, h: height, mask: new Uint8Array(width * height) };
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) out.mask[y * width + x] = 255 - (s ? at(s, x, y) : 0);
  }
  return trim(out);
}

/**
 * Soften a selection's edge over about `radius` pixels each way (three box blurs, close to a
 * Gaussian one), within the document.
 */
export function feather(s: Selection, radius: number, width: number, height: number): Selection {
  const r = Math.max(1, Math.round(radius / 2));
  const reach = r * 3;
  const [x0, y0] = [Math.max(0, s.x - reach), Math.max(0, s.y - reach)];
  const [x1, y1] = [Math.min(width, s.x + s.w + reach), Math.min(height, s.y + s.h + reach)];
  const [w, h] = [x1 - x0, y1 - y0];
  let a = new Float32Array(w * h);
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) a[y * w + x] = at(s, x0 + x, y0 + y);
  // A box blur along each row or column: a running sum, the edge repeated outward.
  const pass = (src: Float32Array, across: boolean) => {
    const out = new Float32Array(w * h);
    const [lines, length] = across ? [h, w] : [w, h];
    const index = (line: number, k: number) => (across ? line * w + k : k * w + line);
    for (let line = 0; line < lines; line++) {
      const get = (k: number) => src[index(line, Math.min(length - 1, Math.max(0, k)))]!;
      let sum = 0;
      for (let k = -r; k <= r; k++) sum += get(k);
      for (let k = 0; k < length; k++) {
        out[index(line, k)] = sum / (2 * r + 1);
        sum += get(k + r + 1) - get(k - r);
      }
    }
    return out;
  };
  for (let i = 0; i < 3; i++) a = pass(pass(a, true), false);
  const mask = new Uint8Array(w * h);
  for (let i = 0; i < mask.length; i++) mask[i] = Math.round(a[i]!);
  return trim({ x: x0, y: y0, w, h, mask }) ?? s;
}

/** The selection's box, in document pixels. */
export const bounds = (s: Selection) => ({ x: s.x, y: s.y, width: s.w, height: s.h });

/**
 * The selection in a picture's own pixels, for a picture shown at `scale` with its top-left at
 * (tx, ty): each of the picture's pixels as selected as the document pixel at its middle.
 * Returns where in the picture it starts, its size, and the mask.
 */
export function inPicture(s: Selection, scale: number, tx: number, ty: number): { at: [number, number]; size: [number, number]; mask: Uint8Array } {
  const x0 = Math.floor((s.x - tx) / scale);
  const y0 = Math.floor((s.y - ty) / scale);
  const w = Math.ceil((s.x + s.w - tx) / scale) - x0;
  const h = Math.ceil((s.y + s.h - ty) / scale) - y0;
  const mask = new Uint8Array(Math.max(0, w * h));
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) mask[y * w + x] = at(s, Math.floor(tx + (x0 + x + 0.5) * scale), Math.floor(ty + (y0 + y + 0.5) * scale));
  }
  return { at: [x0, y0], size: [w, h], mask };
}
