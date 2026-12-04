import { describe, expect, it } from "vitest";
import { guidesFor } from "./guides";

describe("print guides", () => {
  it("find the cut inside a template's bleed at any resolution", () => {
    const g = guidesFor(3264, 4440)!;
    // 1200 pixels to the inch: 0.11 in (132 px) of bleed at the sides, 0.1 in (120 px) at the ends.
    expect(g.cut.x).toBeCloseTo(132);
    expect(g.cut.y).toBeCloseTo(120);
    expect(g.cut.width).toBeCloseTo(3000);
    expect(g.cut.height).toBeCloseTo(4200);
    expect(g.safe.x).toBeCloseTo(132 + 150);
    expect(guidesFor(2176, 2960)!.cut.width).toBeCloseTo(2000);
  });

  it("turn with a landscape card, use the edges of a card with no bleed, and leave other shapes alone", () => {
    const wide = guidesFor(4440, 3264)!;
    expect([wide.cut.x, wide.cut.y]).toEqual([expect.closeTo(120), expect.closeTo(132)]);
    const trimmed = guidesFor(750, 1050)!;
    expect([trimmed.cut.x, trimmed.cut.width]).toEqual([0, 750]);
    expect(guidesFor(1000, 1000)).toBeNull();
  });
});
