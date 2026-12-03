import { describe, expect, it } from "vitest";
import type { Selection } from "./core";
import { at, combine, feather, inPicture, invert, trim } from "./selection";

const square = (x: number, y: number, side: number, value = 255): Selection => ({ x, y, w: side, h: side, mask: new Uint8Array(side * side).fill(value) });

describe("selections", () => {
  it("are cut to what they hold", () => {
    const s: Selection = { x: 10, y: 10, w: 4, h: 4, mask: new Uint8Array(16) };
    s.mask[5] = 200; // (11, 11)
    expect(trim(s)).toEqual({ x: 11, y: 11, w: 1, h: 1, mask: new Uint8Array([200]) });
    expect(trim({ ...s, mask: new Uint8Array(16) })).toBeNull();
  });

  it("add up, take away and replace one another", () => {
    const a = square(0, 0, 10);
    const b = square(5, 5, 10);
    const both = combine(a, b, "add")!;
    expect([both.x, both.y, both.w, both.h]).toEqual([0, 0, 15, 15]);
    expect([at(both, 2, 2), at(both, 12, 12), at(both, 12, 2)]).toEqual([255, 255, 0]);
    const less = combine(a, b, "subtract")!;
    expect([at(less, 2, 2), at(less, 7, 7)]).toEqual([255, 0]);
    expect([less.w, less.h]).toEqual([10, 10]);
    expect(combine(a, b, "replace")).toEqual(b);
    // Taking all of it away leaves nothing; taking away from nothing is nothing.
    expect(combine(a, square(-5, -5, 30), "subtract")).toBeNull();
    expect(combine(null, b, "subtract")).toBeNull();
    expect(combine(null, b, "add")).toEqual(b);
  });

  it("invert within the document, keeping soft edges soft", () => {
    const inverted = invert(square(2, 2, 2, 100), 6, 6)!;
    expect([inverted.x, inverted.y, inverted.w, inverted.h]).toEqual([0, 0, 6, 6]);
    expect([at(inverted, 0, 0), at(inverted, 2, 2)]).toEqual([255, 155]);
    expect(invert(square(0, 0, 6), 6, 6)).toBeNull();
  });

  it("feather into a soft edge that stays inside the document", () => {
    const soft = feather(square(20, 20, 20), 6, 100, 100);
    // Well inside: still fully selected; at the old edge: about half; outside the reach: nothing.
    expect(at(soft, 30, 30)).toBe(255);
    expect(at(soft, 20, 30)).toBeGreaterThan(90);
    expect(at(soft, 20, 30)).toBeLessThan(170);
    expect(at(soft, 2, 30)).toBe(0);
    expect(soft.x).toBeGreaterThanOrEqual(0);
    // Grows outward, smoothly.
    expect(at(soft, 18, 30)).toBeGreaterThan(0);
    expect(at(soft, 18, 30)).toBeLessThan(at(soft, 20, 30));
    const edge = feather(square(0, 0, 10), 6, 10, 10);
    expect([edge.x, edge.y, edge.w, edge.h]).toEqual([0, 0, 10, 10]);
  });

  it("are carried into a picture's own pixels through its placement", () => {
    // A picture shown twice its size with its top-left at (100, 50): document (110..130, 60..80) is its (5..15, 5..15).
    const s = square(110, 60, 20);
    const p = inPicture(s, 2, 100, 50);
    expect(p.at).toEqual([5, 5]);
    expect(p.size).toEqual([10, 10]);
    expect(p.mask.every((m) => m === 255)).toBe(true);
  });
});
