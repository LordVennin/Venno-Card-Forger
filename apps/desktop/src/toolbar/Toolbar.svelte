<script lang="ts">
  import { hasNative } from "../lib/native";
  import { exportPng, loadFonts, run } from "../state/document";
  import { ed } from "../state/editor.svelte";
  import { fit } from "../state/view";

  // The bar along the top: fonts, export, zoom and history. (The tools are in the column beside
  // the canvas, and the tool in hand's settings in the options bar under this one.)
</script>

<header>
  <strong>Cardsmith</strong>
  <label class="file" title="Load font files (TTF, OTF) so text layers can be drawn. Fonts are never stored in documents.">
    Fonts… <input type="file" accept=".ttf,.otf,.ttc" multiple onchange={loadFonts} />
  </label>
  <span class="spacer"></span>
  {#if hasNative}<button onclick={exportPng} disabled={ed.busy || !ed.doc} title="Save the card as a PNG picture at its full size">Export PNG…</button>{/if}
  <button onclick={fit} title="Fit to window (0)">Fit</button>
  <output class="zoom">{Math.round(ed.view.scale * 100)}%</output>
  <button disabled={!ed.history.canUndo} onclick={() => run("Undo", () => ed.core!.undo())} title="Undo (Ctrl+Z)">Undo</button>
  <button disabled={!ed.history.canRedo} onclick={() => run("Redo", () => ed.core!.redo())} title="Redo (Ctrl+Shift+Z)">Redo</button>
</header>

<style>
  header {
    grid-area: header;
    min-width: 0;
    display: flex;
    gap: 8px;
    align-items: center;
    padding: 6px 12px;
    background: var(--bg-bar);
    border-bottom: 1px solid var(--edge);
    font-size: 13px;
    --label-gap: 4px;
  }
  label.file { cursor: pointer; }
  label.file input { display: none; }
  .zoom { text-align: right; }
</style>
