<script lang="ts">
  import { card } from "../state/card.svelte";
  import { ed } from "../state/editor.svelte";

  // How long the last stroke and the last drag took, step by step: the time each pointer move
  // spent with the core, as the median, the 95th percentile and the worst.
  const at = (sorted: number[], q: number) => sorted[Math.min(sorted.length - 1, Math.floor(sorted.length * q))]!;
  const stats = (values: number[]) => {
    const sorted = [...values].sort((a, b) => a - b);
    return { median: at(sorted, 0.5), p95: at(sorted, 0.95), worst: sorted[sorted.length - 1]! };
  };
  const ms = (v: number) => `${v.toFixed(1)} ms`;
  const rows = $derived([
    ...(ed.timings.core.length
      ? [
          { name: "Stroke step", count: ed.timings.core.length, ...stats(ed.timings.core) },
        ]
      : []),
    ...(ed.dragTimings.length ? [{ name: "Drag step", count: ed.dragTimings.length, ...stats(ed.dragTimings) }] : []),
  ]);
  // A step that takes more than a frame (60 a second) shows as a full bar.
  const FRAME = 1000 / 60;
</script>

{#if card.imagesLoaded}<p class="note">Last loaded {card.imagesLoaded}</p>{/if}
{#if rows.length}
  <div class="grid">
    <span></span><span class="h">median</span><span class="h">95th</span><span class="h">worst</span>
    {#each rows as r (r.name)}
      <span class="name" title="{r.count} pointer moves">{r.name}</span><span>{ms(r.median)}</span><span>{ms(r.p95)}</span><span>{ms(r.worst)}</span>
      <span class="bar" title="The median against one frame at 60 a second"><i style:width="{Math.min(100, (r.median / FRAME) * 100)}%"></i></span>
    {/each}
  </div>
  {#if ed.lastStroke}<p class="note">Last {ed.lastStroke}</p>{/if}
{:else}
  <p class="note">Paint a stroke or drag a layer to see how long each step takes.</p>
{/if}

<style>
  .grid { display: grid; grid-template-columns: 1fr auto auto auto; gap: 3px 10px; font-size: 12px; font-variant-numeric: tabular-nums; align-items: center; }
  .grid span:not(.name):not(.bar) { text-align: right; }
  .h { color: var(--text-faint); font-size: 11px; }
  .name { color: var(--text-label); }
  .bar { grid-column: 1 / -1; height: 3px; margin-bottom: 6px; background: var(--bg-app); border-radius: 2px; overflow: hidden; }
  .bar i { display: block; height: 100%; background: var(--good); }
  .note { margin-top: 6px; }
</style>
