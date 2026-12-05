/** The keyboard shortcuts, heard on the window. None act while a text box or list has the keyboard. */
import { hasNative } from "../lib/native";
import { card } from "./card.svelte";
import { openDocument, saveDocument } from "./card-panel.svelte";
import { duplicateSelected, exportPng, newText, removeSelected, run, step } from "./document";
import { ed } from "./editor.svelte";
import { cancelDrag, nudge, paintMode } from "./input";
import { copySelection, deselect, eraseSelection, invertSelection, selectAll } from "./selecting";
import { panels } from "./panels.svelte";
import { actualSize, fit, zoomBy } from "./view";

export function key(e: KeyboardEvent) {
  // Already answered by a pop-up or a dialog (Escape closing it).
  if (e.defaultPrevented) return;
  const mod = e.ctrlKey || e.metaKey;
  // Opening, saving and exporting work wherever the keyboard is, even in a box of the card form.
  if (mod && hasNative && !ed.busy) {
    const k = e.key.toLowerCase();
    if (k === "o" && !e.shiftKey) return e.preventDefault(), void openDocument();
    if (k === "s" && !e.shiftKey && !ed.nothingOpen) return e.preventDefault(), void saveDocument();
    if (k === "e" && e.shiftKey && !ed.nothingOpen) return e.preventDefault(), void exportPng();
  }
  if (e.target instanceof HTMLInputElement && e.target.type !== "range" && e.target.type !== "checkbox") return;
  if (e.target instanceof HTMLTextAreaElement || e.target instanceof HTMLSelectElement) return;
  if (e.key === " ") {
    // Held, a drag on the canvas pans (not a click on whatever button has the focus).
    e.preventDefault();
    ed.spaceHeld = true;
    return;
  }
  const { active, sel, tool } = ed;
  if (mod && e.key.toLowerCase() === "z") {
    e.preventDefault();
    if (e.shiftKey) run("Redo", () => ed.core!.redo());
    else run("Undo", () => ed.core!.undo());
  } else if (mod && e.key.toLowerCase() === "y") {
    e.preventDefault();
    run("Redo", () => ed.core!.redo());
  } else if (mod && (e.key === "]" || e.key === "[")) {
    e.preventDefault();
    step(e.key === "]" ? 1 : -1);
  } else if (mod && e.key.toLowerCase() === "j") {
    e.preventDefault();
    // With a selection, Photoshop's Layer via Copy; without, the whole layer.
    if (sel) void copySelection();
    else duplicateSelected();
  } else if (e.key === "Escape" && cancelDrag()) {
    // The drag is let go of, as if it had not happened.
  } else if (mod && e.key.toLowerCase() === "d" && sel) {
    e.preventDefault();
    deselect();
  } else if (mod && e.key.toLowerCase() === "a" && !ed.nothingOpen) {
    e.preventDefault();
    selectAll();
  } else if (mod && (e.key === "=" || e.key === "+")) {
    e.preventDefault();
    zoomBy(1.25);
  } else if (mod && e.key === "-") {
    e.preventDefault();
    zoomBy(0.8);
  } else if (mod && e.key === "1") {
    e.preventDefault();
    actualSize();
  } else if (mod && e.shiftKey && e.key.toLowerCase() === "i") {
    e.preventDefault();
    invertSelection();
  } else if ((e.key === "Delete" || e.key === "Backspace") && active && sel) {
    e.preventDefault();
    eraseSelection(false);
  } else if ((e.key === "Delete" || e.key === "Backspace") && active && tool === "move") {
    e.preventDefault();
    removeSelected();
  } else if (e.key.startsWith("Arrow") && active && tool === "move") {
    e.preventDefault();
    const by = e.shiftKey ? 10 : 1;
    nudge(e.key === "ArrowLeft" ? -by : e.key === "ArrowRight" ? by : 0, e.key === "ArrowUp" ? -by : e.key === "ArrowDown" ? by : 0);
  } else if (e.key.toLowerCase() === "v") ed.tool = "move";
  else if (e.key.toLowerCase() === "i") ed.tool = "pick";
  else if (e.key.toLowerCase() === "m") ed.tool = "select";
  else if (e.key.toLowerCase() === "u" && !mod) ed.tool = "shape";
  else if (e.key.toLowerCase() === "g" && !mod) ed.tool = "gradient";
  else if (e.key.toLowerCase() === "w") ed.tool = "magic";
  else if (e.key === "Escape" && (sel || ed.selection)) deselect();
  else if (e.key.toLowerCase() === "t" && !mod) newText();
  else if (e.key === "[") ed.size = Math.max(1, Math.round(ed.size / 1.25));
  else if (e.key === "]") ed.size = Math.min(1000, Math.round(ed.size * 1.25) + 1);
  else if (e.key.toLowerCase() === "e") paintMode("erase");
  else if (e.key.toLowerCase() === "b") paintMode("brush");
  else if (e.key.toLowerCase() === "r") paintMode("smudge");
  else if (e.key.toLowerCase() === "x") paintMode("mixer");
  else if (e.key.toLowerCase() === "o" && !mod) paintMode("tone");
  else if (e.key.toLowerCase() === "k" && !mod) paintMode("fxarea");
  else if (e.key.toLowerCase() === "j" && hasNative) ed.tool = "heal";
  else if (e.key === "0") fit();
  else if (e.key.toLowerCase() === "l" && !mod) panels.toggleLayers();
  else if (e.key.toLowerCase() === "c" && !mod && hasNative) panels.toggleCard();
  else if (e.key === ";" && mod) panels.toggleGuides();
  else if (e.key.toLowerCase() === "f" && mod) {
    // The card search in the card panel, or with no card open, a new proxy.
    e.preventDefault();
    const search = document.querySelector<HTMLInputElement>("#card-search");
    if (!search) card.showProxy = true;
    search?.focus();
    search?.select();
  } else if (e.key.toLowerCase() === "n" && mod && hasNative) {
    e.preventDefault();
    card.showProxy = true;
  }
}

/** A key let go: Space stops panning. */
export function keyUp(e: KeyboardEvent) {
  if (e.key === " ") ed.spaceHeld = false;
}
