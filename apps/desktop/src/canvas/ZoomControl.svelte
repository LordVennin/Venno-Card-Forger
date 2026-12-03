<script lang="ts">
  import { ed } from "../state/editor.svelte";
  import { fit, zoomBy } from "../state/view";
</script>

<!-- The zoom, in the canvas's corner: smaller, how large, larger, and fit to the window. -->
<div class="zoom" role="group" aria-label="Zoom">
  <button onclick={() => zoomBy(0.8)} title="Zoom out (Ctrl+-)" aria-label="Zoom out">−</button>
  <output title="How large the card is shown">{Math.round(ed.view.scale * 100)}%</output>
  <button onclick={() => zoomBy(1.25)} title="Zoom in (Ctrl+=)" aria-label="Zoom in">+</button>
  <button onclick={fit} title="Fit to window (0)">Fit</button>
</div>

<style>
  .zoom { position: absolute; right: 12px; bottom: 12px; z-index: 3; display: flex; align-items: center; gap: 2px; padding: 3px; background: var(--bg-bar); border: 1px solid var(--border); border-radius: var(--radius-lg); box-shadow: var(--shadow-pop); font-size: 12px; }
  button { padding: 2px 8px; background: none; border-color: transparent; }
  button:hover { background: var(--bg-control); border-color: var(--border); }
  output { min-width: 3.4em; text-align: center; }
</style>
