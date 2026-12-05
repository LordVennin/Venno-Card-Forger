import { describe, expect, it } from "vitest";
import { wheelSize } from "./brushsize";

describe("the brush size on the wheel", () => {
  it("grows and shrinks by a share of itself", () => {
    expect(wheelSize(100, -100)).toBe(128);
    expect(wheelSize(100, 100)).toBe(78);
  });
  it("always moves by at least a pixel, so a 1 px brush can grow again", () => {
    expect(wheelSize(1, -100)).toBe(2);
    expect(wheelSize(2, -100)).toBe(3);
    expect(wheelSize(3, 100)).toBe(2);
    expect(wheelSize(1, 100)).toBe(1);
  });
  it("stays between 1 and 1000", () => {
    expect(wheelSize(990, -400)).toBe(1000);
    expect(wheelSize(1000, -100)).toBe(1000);
  });
});
