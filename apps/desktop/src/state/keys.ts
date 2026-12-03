/** The keyboard shortcuts, heard on the window. None act while a text box or list has the keyboard. */
import { hasNative } from "../lib/native";
import { duplicateSelected, newText, removeSelected, run, step } from "./document";
import { ed } from "./editor.svelte";
import { cancelDrag, nudge, paintMode } from "./input";
import { copySelection, deselect, eraseSelection, invertSelection } from "./selecting";
import { panels } from "./panels.svelte";
import { fit } from "./view";

export function key(e: KeyboardEvent) {
  // Already answered by a pop-up or a dialog (Escape closing it).
  if (e.defaultPrevented) return;
  if (e.target instanceof HTMLInputElement && e.target.type !== "range" && e.target.type !== "checkbox") return;
  if (e.target instanceof HTMLTextAreaElement || e.target instanceof HTMLSelectElement) return;
  const mod = e.ctrlKey || e.metaKey;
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
  else if (e.key.toLowerCase() === "w") ed.tool = "magic";
  else if (e.key === "Escape" && (sel || ed.selection)) deselect();
  else if (e.key.toLowerCase() === "t" && !mod) newText();
  else if (e.key === "[") ed.size = Math.max(1, Math.round(ed.size / 1.25));
  else if (e.key === "]") ed.size = Math.min(1000, Math.round(ed.size * 1.25) + 1);
  else if (e.key.toLowerCase() === "e") paintMode("erase");
  else if (e.key.toLowerCase() === "b") paintMode("brush");
  else if (e.key.toLowerCase() === "r") paintMode("smudge");
  else if (e.key.toLowerCase() === "x") paintMode("mixer");
  else if (e.key.toLowerCase() === "j" && hasNative) ed.tool = "heal";
  else if (e.key === "0") fit();
  else if (e.key.toLowerCase() === "l" && !mod) panels.toggleLayers();
}
