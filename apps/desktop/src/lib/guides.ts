/**
 * Print guides for a card document: where it is cut, and the area inside the cut that text and
 * symbols should stay in. A card is 2.5 × 3.5 inches; Proxyshop's templates are 2.72 × 3.7 inches,
 * the card with bleed around it, at whatever resolution. The document's own dpi is not trusted
 * (templates of the same size say 800 or 1200), so the size is read from its shape.
 */
export type Guides = {
  /** The cut, in document pixels, and the radius of its rounded corners. */
  cut: { x: number; y: number; width: number; height: number; radius: number };
  /** Kept clear of the cut: an eighth of an inch inside it. */
  safe: { x: number; y: number; width: number; height: number };
};

const CARD = [2.5, 3.5];
const BLED = [2.72, 3.7];
/** A card's corners have a radius of about 3 mm. */
const CORNER = 0.118;
const SAFE = 0.125;

/** The guides for a document of this size, or null when it is not shaped like a card (with or without bleed). */
export function guidesFor(width: number, height: number): Guides | null {
  const landscape = width > height;
  const [short, long] = landscape ? [height, width] : [width, height];
  const near = (a: number, b: number) => Math.abs(a - b) / b < 0.015;
  let inch: number;
  let inset: [number, number];
  if (near(short / long, BLED[0]! / BLED[1]!)) {
    inch = long / BLED[1]!;
    inset = [((BLED[0]! - CARD[0]!) / 2) * inch, ((BLED[1]! - CARD[1]!) / 2) * inch];
  } else if (near(short / long, CARD[0]! / CARD[1]!)) {
    inch = long / CARD[1]!;
    inset = [0, 0];
  } else {
    return null;
  }
  const [ix, iy] = landscape ? [inset[1], inset[0]] : inset;
  const cut = { x: ix, y: iy, width: width - 2 * ix, height: height - 2 * iy, radius: CORNER * inch };
  const s = SAFE * inch;
  return { cut, safe: { x: cut.x + s, y: cut.y + s, width: cut.width - 2 * s, height: cut.height - 2 * s } };
}
