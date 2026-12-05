/**
 * The brush size after one turn of the wheel: larger or smaller by a share of itself, so big brushes
 * change quickly and small ones finely, and always by at least a pixel (a share of a small brush
 * rounds back to the same size, and could never grow again). From 1 to 1000.
 */
export function wheelSize(size: number, delta: number): number {
  const scaled = Math.round(size * Math.exp(-delta * 0.0025));
  const step = scaled === size ? size - Math.sign(delta) : scaled;
  return Math.min(1000, Math.max(1, step));
}
