<script lang="ts">
  import type { Snippet } from "svelte";
  import { panels } from "../state/panels.svelte";

  // A part of a panel under a heading that folds it away. Whether it is folded is remembered (by
  // `id`). `summary` shows beside the heading, so a folded section still says what is in it.
  let { id, title, summary = "", children }: { id: string; title: string; summary?: string; children: Snippet } = $props();
  const folded = $derived(!!panels.folded[id]);
</script>

<section class:folded data-section={id}>
  <button class="head" aria-expanded={!folded} onclick={() => panels.fold(id, !folded)} title={folded ? `Open ${title}` : `Fold ${title} away`}>
    <span class="chevron" aria-hidden="true">{folded ? "▸" : "▾"}</span>
    <span class="title">{title}</span>
    {#if summary}<span class="summary">{summary}</span>{/if}
  </button>
  {#if !folded}
    <div class="body">{@render children()}</div>
  {/if}
</section>

<style>
  section { border-bottom: 1px solid var(--edge); }
  .head { display: flex; align-items: center; gap: 6px; width: 100%; padding: 7px 10px; background: var(--bg-bar); border: none; border-radius: 0; text-align: left; }
  .head:hover { background: var(--bg-control); }
  .chevron { width: 10px; font-size: 10px; color: var(--text-dim); flex: none; }
  .title { font-size: 12px; font-weight: bold; text-transform: uppercase; letter-spacing: 0.08em; color: var(--text-dim); flex: none; }
  .summary { margin-left: auto; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; color: var(--text-faint); font-size: 12px; }
  .body { display: flex; flex-direction: column; gap: 6px; padding: 8px 10px 10px; }
</style>
