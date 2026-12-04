import { describe, expect, it } from "vitest";
import { dragBox, ellipsePath, rectPath, snapAngle } from "./shapes";

describe("shape paths", () => {
  it("draw rectangles, rounded ones and ellipses", () => {
    expect(rectPath(10, 20, 30, 40)).toBe("M10 20H40V60H10Z");
    const round = rectPath(0, 0, 100, 50, 10);
    expect(round.startsWith("M10 0H90C")).toBe(true);
    expect(round.match(/C/g)).toHaveLength(4);
    // A radius larger than half the box is held to half its shorter side.
    expect(rectPath(0, 0, 100, 50, 80).startsWith("M25 0H75")).toBe(true);
    const e = ellipsePath(0, 0, 100, 50);
    expect(e.startsWith("M50 0C")).toBe(true);
    expect(e.endsWith("50 0Z")).toBe(true);
  });

  it("mark out a box from a drag, squared on request", () => {
    expect(dragBox({ x: 50, y: 50 }, { x: 10, y: 80 })).toEqual({ x: 10, y: 50, width: 40, height: 30 });
    expect(dragBox({ x: 50, y: 50 }, { x: 10, y: 80 }, true)).toEqual({ x: 10, y: 50, width: 40, height: 40 });
  });

  it("hold a gradient's direction to eighths of a turn", () => {
    const p = snapAngle({ x: 0, y: 0 }, { x: 10, y: 1 });
    expect(p.x).toBeCloseTo(Math.hypot(10, 1));
    expect(p.y).toBeCloseTo(0);
  });
});
