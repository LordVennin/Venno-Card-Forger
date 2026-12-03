<script lang="ts">
  import { hasNative } from "../lib/native";
  import { exportPng, loadFonts, run } from "../state/document";
  import { ed } from "../state/editor.svelte";
  import { paintMode } from "../state/input";
  import { fit } from "../state/view";
  import BrushOptions from "./BrushOptions.svelte";
  import FillChoice from "./FillChoice.svelte";
  import MagicOptions from "./MagicOptions.svelte";
  import SelectionActions from "./SelectionActions.svelte";
  import SelectOptions from "./SelectOptions.svelte";

  // The toolbar: the tools, the options of the one in hand, what can be done with a selection, and zoom and history.
</script>

<header>
  <strong>Cardsmith</strong>
  <label class="file" title="Load font files (TTF, OTF) so text layers can be drawn. Fonts are never stored in documents.">
    Fonts… <input type="file" accept=".ttf,.otf,.ttc" multiple onchange={loadFonts} />
  </label>
  <span class="divider"></span>
  <button class:active={ed.tool === "move"} onclick={() => (ed.tool = "move")} title="Move and scale layers (V)">Move</button>
  <button class:active={ed.tool === "paint" && !ed.erase && !ed.smudging && !ed.mixing} onclick={() => paintMode("brush")} title="Brush (B)">Brush</button>
  <button class:active={ed.tool === "paint" && ed.erase} onclick={() => paintMode("erase")} title="Eraser (E)">Eraser</button>
  <button class:active={ed.tool === "paint" && ed.mixing && !ed.erase} onclick={() => paintMode("mixer")} title="Mixer brush (X): Alt+click the card to load the brush with that part of it, then paint with it, mixed with the colors already there. Works on a layer of its own just above the selected one.">Mixer</button>
  <button class:active={ed.tool === "paint" && ed.smudging && !ed.erase} onclick={() => paintMode("smudge")} title="Smudge (R): drag the colors under the brush along, as with a finger in wet paint. Works on a layer of its own just above the selected one, so the picture underneath is never changed.">Smudge</button>
  {#if ed.tool === "paint" && ed.erase}
    <label title="Bring back what was erased, instead of erasing. Works on any layer that is not a paint layer: those are erased through a mask, so nothing is lost."><input type="checkbox" bind:checked={ed.restore} /> Restore</label>
  {/if}
  <button class:active={ed.tool === "magic"} onclick={() => (ed.tool = "magic")} title="Magic eraser (W): click a color on the selected layer to erase that color where it touches the click. For cutting a character out of its background.">Magic eraser</button>
  {#if ed.tool === "magic"}<MagicOptions />{/if}
  <button class:active={ed.tool === "pick"} onclick={() => (ed.tool = "pick")} title="Take the brush color from the picture (I)">Eyedropper</button>
  {#if hasNative}<button class:active={ed.tool === "heal"} onclick={() => (ed.tool = "heal")} title="Spot healing (J): brush over a mark, a signature or a speck on the selected picture, and it is made again from what is around it, on a layer of its own">Heal</button>{/if}
  <button class:active={ed.tool === "select"} onclick={() => (ed.tool = "select")} title="Select part of the card (M): a rectangle, freehand, or by color. Shift adds to the selection, Alt takes away.">Select</button>
  {#if ed.tool === "select"}<SelectOptions />{/if}
  {#if ed.sel}<SelectionActions />{/if}
  <FillChoice />
  <BrushOptions />
  <span class="spacer"></span>
  {#if hasNative}<button onclick={exportPng} disabled={ed.busy || !ed.doc} title="Save the card as a PNG picture at its full size">Export PNG…</button>{/if}
  <button onclick={fit} title="Fit to window (0)">Fit</button>
  <output class="zoom">{Math.round(ed.view.scale * 100)}%</output>
  <button disabled={!ed.history.canUndo} onclick={() => run("Undo", () => ed.core!.undo())}>Undo</button>
  <button disabled={!ed.history.canRedo} onclick={() => run("Redo", () => ed.core!.redo())}>Redo</button>
</header>

<style>
  header {
    grid-area: header;
    /* Wraps onto more rows rather than running past the window's edge. */
    min-width: 0;
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: center;
    padding: 6px 12px;
    background: #2b2d31;
    border-bottom: 1px solid #111;
    font-size: 13px;
  }
  .spacer { flex: 1; }
  .divider { width: 1px; align-self: stretch; background: #50545c; margin-inline: 4px; }
  label { display: flex; align-items: center; gap: 4px; color: #b5b7bd; }
  label.file { cursor: pointer; }
  label.file input { display: none; }
  output { min-width: 2.6em; color: #e6e6e6; font-variant-numeric: tabular-nums; }
  .zoom { text-align: right; }
  button {
    background: #3a3d43;
    color: inherit;
    border: 1px solid #50545c;
    border-radius: 4px;
    padding: 4px 10px;
    font: inherit;
  }
  button.active { background: #5865f2; border-color: #5865f2; }
  button:disabled { opacity: 0.4; }
</style>
