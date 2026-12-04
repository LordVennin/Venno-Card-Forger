import { describe, expect, it } from "vitest";
import type { Carets } from "./core";
import { caretAt, changeOf, lineEdge, lineStep, partAt, points, selectionBoxes, spliceRuns, toDrawn, toTyped, units, wordAt } from "./textedit";

const runs = (...texts: [string, Record<string, unknown>?][]) => ({ runs: texts.map(([text, look]) => ({ text, ...look })) });

describe("typing into styled runs", () => {
  it("inserts with the look of the character before, and at the very start with the first run's", () => {
    const content = runs(["Bold", { bold: true }], [" plain"]);
    expect(spliceRuns(content, 4, 4, "er").runs).toEqual([{ text: "Bolder", bold: true }, { text: " plain" }]);
    expect(spliceRuns(content, 0, 0, ">").runs).toEqual([{ text: ">Bold", bold: true }, { text: " plain" }]);
    expect(spliceRuns(content, 10, 10, "!").runs).toEqual([{ text: "Bold", bold: true }, { text: " plain!" }]);
  });

  it("deletes across runs, dropping runs left empty but always keeping one", () => {
    const content = runs(["ab", { bold: true }], ["cd"], ["ef", { italic: true }]);
    expect(spliceRuns(content, 1, 5, "").runs).toEqual([{ text: "a", bold: true }, { text: "f", italic: true }]);
    expect(spliceRuns(content, 2, 4, "").runs).toEqual([{ text: "ab", bold: true }, { text: "ef", italic: true }]);
    expect(spliceRuns(content, 0, 6, "").runs).toEqual([{ text: "", bold: true }]);
    // Replacing a selection takes the look of its first character.
    expect(spliceRuns(content, 2, 4, "XY").runs).toEqual([{ text: "ab", bold: true }, { text: "XY" }, { text: "ef", italic: true }]);
  });

  it("keeps each paragraph's settings with its paragraph", () => {
    const content = { runs: [{ text: "one\ntwo" }], paragraphs: [{ indent: 1 }, { indent: 2 }] };
    // A new paragraph after "one" copies the settings of the paragraph it was split from.
    expect(spliceRuns(content, 3, 3, "\nmid").paragraphs).toEqual([{ indent: 1 }, { indent: 1 }, { indent: 2 }]);
    // Joining two paragraphs keeps the first one's.
    expect(spliceRuns(content, 3, 4, "").paragraphs).toEqual([{ indent: 1 }]);
    expect(spliceRuns({ runs: [{ text: "a" }] }, 1, 1, "\n").paragraphs).toBeUndefined();
  });

  it("counts characters as code points, as the core does", () => {
    const text = "a😀b";
    expect(points(text, 3)).toBe(2); // after the emoji (two UTF-16 units)
    expect(units(text, 2)).toBe(3);
    expect(spliceRuns(runs([text]), 1, 2, "").runs[0]!.text).toBe("ab");
  });

  it("finds what changed between two texts", () => {
    expect(changeOf("hello", "help")).toEqual({ start: 3, end: 5, insert: "p" });
    expect(changeOf("ab", "ab")).toBeNull();
    expect(changeOf("aa", "aaa")).toEqual({ start: 2, end: 2, insert: "a" });
  });
});

/** "ab cd" on two lines: "ab " at baseline 100, "cd" at 200, letters 10 wide from x 0. */
const two: Carets = {
  x: [0, 10, 20, 0, 10, 20],
  line: [0, 0, 0, 1, 1, 1],
  lines: [{ top: 80, bottom: 105, baseline: 100 }, { top: 180, bottom: 205, baseline: 200 }],
  turn: null,
};

describe("carets", () => {
  it("are found under a point, on the nearest line", () => {
    expect(caretAt(two, 12, 95)).toBe(1);
    expect(caretAt(two, 16, 95)).toBe(2);
    expect(caretAt(two, 500, 95)).toBe(2); // past the end of the first line: its last caret
    expect(caretAt(two, 3, 190)).toBe(3);
    expect(caretAt(two, 50, 400)).toBe(5);
    expect(caretAt(two, -5, 0)).toBe(0);
  });

  it("are found the same on turned text", () => {
    // Turned 90° clockwise about (0, 0): a point (x, y) of the upright text shows at (-y, x).
    const turned = { ...two, turn: [90, 0, 0] as [number, number, number] };
    expect(caretAt(turned, -95, 12)).toBe(1);
  });

  it("step up and down to the nearest place across, and go to a line's ends", () => {
    expect(lineStep(two, 1, 1)).toBe(4);
    expect(lineStep(two, 5, -1)).toBe(2);
    expect(lineStep(two, 1, -1)).toBe(0); // above the first line: its start
    expect(lineStep(two, 4, 1)).toBe(5); // below the last: its end
    expect(lineEdge(two, 4, false)).toBe(3);
    expect(lineEdge(two, 1, true)).toBe(2);
  });

  it("make one box per line a selection crosses", () => {
    expect(selectionBoxes(two, 1, 4)).toEqual([
      { x: 10, y: 80, width: 10, height: 25 },
      { x: 0, y: 180, width: 10, height: 25 },
    ]);
    expect(selectionBoxes(two, 2, 2)).toEqual([]);
  });

  it("select a word on a double-click", () => {
    expect(wordAt("one two, three", 5)).toEqual([4, 7]);
    expect(wordAt("one two", 3)).toEqual([0, 3]);
    expect(wordAt("a  b", 2)).toEqual([1, 3]);
  });
});

describe("a card's field typed on the card", () => {
  // "{T}: a" drawn as two symbol characters, then ": a".
  const map = [0, 2, 2, 2, 3, 4, 5];
  it("goes between typed and drawn places", () => {
    expect(toDrawn(map, 0)).toBe(0);
    expect(toDrawn(map, 3)).toBe(2);
    expect(toDrawn(map, 99)).toBe(5);
    expect(toDrawn(undefined, 4)).toBe(4);
    // Just after the symbol is after its closing brace, not inside its braces.
    expect(toTyped(map, 2)).toBe(3);
    expect(toTyped(map, 4)).toBe(5);
    expect(toTyped(undefined, 3)).toBe(3);
  });

  it("tells the rules from the flavor by where the click is", () => {
    const parts = [{ map: [0, 1, 2, 3, 4, 5, 6] }, { map: [7, 8, 9] }];
    expect(partAt(parts, 3)).toBe(0);
    expect(partAt(parts, 8)).toBe(1);
    expect(partAt(parts, 50)).toBe(1);
  });
});
