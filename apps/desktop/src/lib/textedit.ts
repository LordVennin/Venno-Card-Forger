/**
 * Typing into a text layer where it sits on the canvas: changes to its styled runs, and the
 * caret and selection worked out from where the core says each character is (`Core.textCarets`).
 * Places in the text are counted in code points over all the runs as one text, paragraphs joined
 * by "\n", as the core counts them; the browser's text boxes count UTF-16 units (`points`,
 * `units` convert).
 */
import type { RichText } from "@cardsmith/doc";
import type { Carets } from "./core";

/** A UTF-16 offset into `text` as a count of code points. */
export const points = (text: string, unitsIn: number) => [...text.slice(0, unitsIn)].length;
/** A count of code points into `text` as a UTF-16 offset. */
export const units = (text: string, pointsIn: number) => [...text].slice(0, pointsIn).join("").length;

/** What changed from one text to the next: the code points from `start` to `end` became `insert`. Null if nothing did. */
export function changeOf(was: string, now: string): { start: number; end: number; insert: string } | null {
  if (was === now) return null;
  const [a, b] = [[...was], [...now]];
  let start = 0;
  while (start < a.length && start < b.length && a[start] === b[start]) start++;
  let tail = 0;
  while (tail < a.length - start && tail < b.length - start && a[a.length - 1 - tail] === b[b.length - 1 - tail]) tail++;
  return { start, end: a.length - tail, insert: b.slice(start, b.length - tail).join("") };
}

/**
 * The runs with the code points from `start` to `end` replaced by `insert`. What is inserted
 * takes the look of the first character it replaces, or of the character before it when nothing
 * is replaced (at the very start, the first run's). Runs left empty go, but one always stays.
 * Paragraph settings follow their paragraphs: a new one copies the paragraph it was split from.
 */
export function spliceRuns(content: RichText, start: number, end: number, insert: string): RichText {
  const runs = content.runs.length ? content.runs : [{ text: "" }];
  const chars = runs.map((r) => [...r.text]);
  // The run (and place in it) that holds code point `at`; `before` prefers the run that ends there.
  const locate = (at: number, before: boolean) => {
    let seen = 0;
    for (let i = 0; i < chars.length; i++) {
      const n = chars[i]!.length;
      if (at < seen + n || (before && at === seen + n && at > seen) || i === chars.length - 1) return { run: i, at: Math.min(at - seen, n) };
      seen += n;
    }
    return { run: 0, at: 0 };
  };
  // Where the new text goes: a replaced selection's first character, or the one just before.
  const home = start < end ? locate(start, false) : locate(start, true);
  let removed = "";
  const out = chars.map((c, i) => {
    let seen = 0;
    for (let k = 0; k < i; k++) seen += chars[k]!.length;
    const [from, to] = [Math.max(0, start - seen), Math.min(c.length, end - seen)];
    if (from >= to) return c.slice();
    removed += c.slice(from, to).join("");
    return [...c.slice(0, from), ...c.slice(to)];
  });
  out[home.run]!.splice(Math.min(home.at, out[home.run]!.length), 0, ...insert);
  let next = runs.map((r, i) => ({ ...r, text: out[i]!.join("") })).filter((r, i) => r.text !== "" || i === home.run);
  if (next.length > 1) next = next.filter((r) => r.text !== "");
  const result: RichText = { ...content, runs: next };
  if (content.paragraphs) {
    const whole = runs.map((r) => r.text).join("");
    const paragraph = [...whole].slice(0, start).filter((c) => c === "\n").length;
    const gone = [...removed].filter((c) => c === "\n").length;
    const added = [...insert].filter((c) => c === "\n").length;
    const list = content.paragraphs;
    const copies = list[paragraph] ? Array.from({ length: added }, () => ({ ...list[paragraph]! })) : [];
    result.paragraphs = [...list.slice(0, paragraph + 1), ...copies, ...list.slice(paragraph + 1 + gone)];
  }
  return result;
}

/** A document point in the upright text's own space (undoing its turn). */
function upright(carets: Carets, x: number, y: number): [number, number] {
  if (!carets.turn) return [x, y];
  const [degrees, ax, ay] = carets.turn;
  const r = (degrees * Math.PI) / 180;
  const [dx, dy] = [x - ax, y - ay];
  return [ax + dx * Math.cos(r) + dy * Math.sin(r), ay - dx * Math.sin(r) + dy * Math.cos(r)];
}

/** The line nearest a height: the one it is on, or the closest. */
function lineNear(carets: Carets, y: number): number {
  let best = 0;
  let distance = Infinity;
  carets.lines.forEach((l, i) => {
    const d = y < l.top ? l.top - y : y > l.bottom ? y - l.bottom : 0;
    if (d < distance) [best, distance] = [i, d];
  });
  return best;
}

/** The caret on a line nearest a place across it. */
function nearestOn(carets: Carets, line: number, x: number): number {
  let best = -1;
  let distance = Infinity;
  carets.line.forEach((l, i) => {
    if (l === line && Math.abs(carets.x[i]! - x) < distance) [best, distance] = [i, Math.abs(carets.x[i]! - x)];
  });
  return Math.max(0, best);
}

/** The caret nearest a document point (where a click puts it). */
export function caretAt(carets: Carets, x: number, y: number): number {
  const [ux, uy] = upright(carets, x, y);
  return nearestOn(carets, lineNear(carets, uy), ux);
}

/** The caret a line up (-1) or down (1), as near across as there is; past the first or last line, its start or end. */
export function lineStep(carets: Carets, at: number, step: -1 | 1): number {
  const line = carets.line[at] ?? 0;
  const to = line + step;
  if (to < 0) return 0;
  if (to >= carets.lines.length) return carets.x.length - 1;
  return nearestOn(carets, to, carets.x[at] ?? 0);
}

/** The first (or, with `end`, last) caret of the line a caret is on. */
export function lineEdge(carets: Carets, at: number, end: boolean): number {
  const line = carets.line[at] ?? 0;
  const on = carets.line.flatMap((l, i) => (l === line ? [i] : []));
  return (end ? on[on.length - 1] : on[0]) ?? at;
}

/** Boxes over a selection, one per line it crosses, in the upright text's document pixels. */
export function selectionBoxes(carets: Carets, from: number, to: number): { x: number; y: number; width: number; height: number }[] {
  const [a, b] = [Math.min(from, to), Math.max(from, to)];
  const boxes = [];
  for (let line = 0; line < carets.lines.length; line++) {
    const xs = carets.x.filter((_, i) => i >= a && i <= b && carets.line[i] === line);
    if (xs.length < 2) continue;
    const [left, right] = [Math.min(...xs), Math.max(...xs)];
    if (right - left <= 0) continue;
    const l = carets.lines[line]!;
    boxes.push({ x: left, y: l.top, width: right - left, height: l.bottom - l.top });
  }
  return boxes;
}

/** The word (or run of spaces, or of other marks) around a place in the text: where a double-click selects. */
export function wordAt(text: string, at: number): [number, number] {
  const chars = [...text];
  const kind = (c: string | undefined) => (c === undefined || c === "\n" ? -1 : /[\p{L}\p{N}_'’]/u.test(c) ? 0 : /\s/.test(c) ? 1 : 2);
  // At the end of a word, the word before is meant.
  let i = at < chars.length && kind(chars[at]) !== 0 && kind(chars[at - 1]) === 0 ? at - 1 : at;
  if (i >= chars.length) i = chars.length - 1;
  const k = kind(chars[i]);
  if (k < 0) return [at, at];
  let [a, b] = [i, i + 1];
  while (a > 0 && kind(chars[a - 1]) === k) a--;
  while (b < chars.length && kind(chars[b]) === k) b++;
  return [a, b];
}

/**
 * A card's field typed on the card: `map` gives, for each place in the typed text, the place in
 * the drawn text it shows at (a symbol typed as `{T}` is drawn as a character or two of the symbol
 * font). These go between the two; with no map, the two are the same.
 */
export const toDrawn = (map: number[] | undefined, at: number) => (map ? (map[Math.max(0, Math.min(map.length - 1, at))] ?? 0) : at);

/**
 * The typed place that shows nearest a drawn one. Of several that show there (inside a symbol's
 * braces, and after them), the last: just after the symbol, where typing would go.
 */
export function toTyped(map: number[] | undefined, drawn: number): number {
  if (!map) return drawn;
  let best = 0;
  for (let i = 0; i < map.length; i++) if (Math.abs(map[i]! - drawn) <= Math.abs(map[best]! - drawn)) best = i;
  return best;
}

/** Which of a text's parts (rules, flavor) a drawn place belongs to: the one whose drawn span holds it, or the nearest. */
export function partAt(parts: { map: number[] }[], drawn: number): number {
  let best = 0;
  let distance = Infinity;
  parts.forEach((p, i) => {
    const [a, b] = [p.map[0] ?? 0, p.map[p.map.length - 1] ?? 0];
    const d = drawn < a ? a - drawn : drawn > b ? drawn - b : 0;
    if (d < distance) [best, distance] = [i, d];
  });
  return best;
}
