/** Paths for the shape tool, in SVG path syntax, in document pixels. */

/** How far a cubic Bézier's handles reach to draw a quarter circle. */
const K = 0.5522847498;
const n = (v: number) => Math.round(v * 100) / 100;

/** A rectangle, with its corners rounded by `radius` (no more than half its shorter side). */
export function rectPath(x: number, y: number, w: number, h: number, radius = 0): string {
  const r = Math.max(0, Math.min(radius, w / 2, h / 2));
  if (r <= 0) return `M${n(x)} ${n(y)}H${n(x + w)}V${n(y + h)}H${n(x)}Z`;
  const k = r * (1 - K);
  const [x1, y1] = [x + w, y + h];
  return [
    `M${n(x + r)} ${n(y)}H${n(x1 - r)}`,
    `C${n(x1 - k)} ${n(y)} ${n(x1)} ${n(y + k)} ${n(x1)} ${n(y + r)}V${n(y1 - r)}`,
    `C${n(x1)} ${n(y1 - k)} ${n(x1 - k)} ${n(y1)} ${n(x1 - r)} ${n(y1)}H${n(x + r)}`,
    `C${n(x + k)} ${n(y1)} ${n(x)} ${n(y1 - k)} ${n(x)} ${n(y1 - r)}V${n(y + r)}`,
    `C${n(x)} ${n(y + k)} ${n(x + k)} ${n(y)} ${n(x + r)} ${n(y)}Z`,
  ].join("");
}

/** An ellipse filling a box, as four Bézier quarters. */
export function ellipsePath(x: number, y: number, w: number, h: number): string {
  const [rx, ry] = [w / 2, h / 2];
  const [cx, cy] = [x + rx, y + ry];
  const [kx, ky] = [rx * K, ry * K];
  return [
    `M${n(cx)} ${n(y)}`,
    `C${n(cx + kx)} ${n(y)} ${n(x + w)} ${n(cy - ky)} ${n(x + w)} ${n(cy)}`,
    `C${n(x + w)} ${n(cy + ky)} ${n(cx + kx)} ${n(y + h)} ${n(cx)} ${n(y + h)}`,
    `C${n(cx - kx)} ${n(y + h)} ${n(x)} ${n(cy + ky)} ${n(x)} ${n(cy)}`,
    `C${n(x)} ${n(cy - ky)} ${n(cx - kx)} ${n(y)} ${n(cx)} ${n(y)}Z`,
  ].join("");
}

/**
 * The box a drag from `a` to `b` marks out. With `square`, its sides are equal (the longer one
 * wins), keeping the corner where the drag began.
 */
export function dragBox(a: { x: number; y: number }, b: { x: number; y: number }, square = false) {
  let [w, h] = [b.x - a.x, b.y - a.y];
  if (square) {
    const side = Math.max(Math.abs(w), Math.abs(h));
    [w, h] = [Math.sign(w || 1) * side, Math.sign(h || 1) * side];
  }
  return { x: Math.min(a.x, a.x + w), y: Math.min(a.y, a.y + h), width: Math.abs(w), height: Math.abs(h) };
}

/** A drag's end held to the nearest eighth of a turn about its start (for Shift on the gradient tool). */
export function snapAngle(a: { x: number; y: number }, b: { x: number; y: number }) {
  const length = Math.hypot(b.x - a.x, b.y - a.y);
  const angle = Math.round(Math.atan2(b.y - a.y, b.x - a.x) / (Math.PI / 4)) * (Math.PI / 4);
  return { x: a.x + Math.cos(angle) * length, y: a.y + Math.sin(angle) * length };
}
