<script lang="ts">
  import { ed } from "./state/editor.svelte";

  const stats = (values: number[]) => {
    if (!values.length) return "–";
    const sorted = [...values].sort((a, b) => a - b);
    const at = (q: number) => sorted[Math.min(sorted.length - 1, Math.floor(sorted.length * q))]!.toFixed(1);
    return `median ${at(0.5)} · 95th ${at(0.95)} · worst ${sorted[sorted.length - 1]!.toFixed(1)} ms`;
  };
</script>

<!-- What just happened, the last stroke's timings, warnings from the core, and the shortcuts. -->
<footer>
  <span>{ed.status}</span>
  {#if ed.timings.core.length}
    <span class="perf">
      Last stroke, per pointer move ({ed.timings.core.length}): core {stats(ed.timings.core)} · to screen {stats(ed.timings.blit)} · {ed.lastStroke}
    </span>
  {/if}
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
  .perf { color: var(--good); }
  .hint { margin-left: auto; color: var(--text-faint); }
</style>
