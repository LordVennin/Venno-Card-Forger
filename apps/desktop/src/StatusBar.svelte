<script lang="ts">
  import { ed } from "./state/editor.svelte";
</script>

<!-- What just happened, warnings from the core, and the shortcuts. (Timings are in their tab under the layers.) -->
<footer>
  <span>{ed.status}</span>
  {#each ed.history.warnings as warning}<span class="warning">{warning}</span>{/each}
  <span class="hint">V: move (drag moves the selected layer, click picks one, Ctrl-drag takes what is under the pointer) · double-click text to edit · T: new text · arrows: nudge · Wheel: zoom · Alt-drag: pan · B/E: brush/eraser · Ctrl+Z: undo</span>
</footer>

<style>
  footer {
    grid-area: footer;
    display: flex;
    flex-wrap: wrap;
    gap: 4px 16px;
    padding: 4px 12px;
    font-size: 12px;
    color: var(--text-dim);
    background: var(--bg-bar);
    border-top: 1px solid var(--edge);
    font-variant-numeric: tabular-nums;
  }
  .hint { margin-left: auto; color: var(--text-faint); }
</style>
