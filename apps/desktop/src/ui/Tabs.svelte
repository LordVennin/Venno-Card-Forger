<script lang="ts" generics="T extends string">
  import type { Snippet } from "svelte";

  // A row of tabs. The tab open is `value`; a click on a tab calls `onselect` (which may also fold
  // the area away when the open tab is clicked again). `end` is put at the row's right end.
  let { tabs, value, onselect, end, label }: { tabs: { id: T; name: string; title?: string }[]; value: T; onselect: (id: T) => void; end?: Snippet; label: string } = $props();
</script>

<div class="tabs" role="tablist" aria-label={label}>
  {#each tabs as t (t.id)}
    <button role="tab" class:on={t.id === value} aria-selected={t.id === value} title={t.title} onclick={() => onselect(t.id)}>{t.name}</button>
  {/each}
  {#if end}<span class="end">{@render end()}</span>{/if}
</div>

<style>
  .tabs { display: flex; align-items: flex-end; gap: 2px; padding: 4px 6px 0; background: var(--bg-bar); border-bottom: 1px solid var(--border); flex: none; }
  button { padding: 4px 10px 5px; margin-bottom: -1px; border: 1px solid transparent; border-bottom: none; border-radius: var(--radius) var(--radius) 0 0; background: none; color: var(--text-dim); font-size: 12px; }
  button:hover { color: var(--text); }
  button.on { background: var(--bg-panel); border-color: var(--border); color: var(--text); }
  .end { margin-left: auto; align-self: center; display: flex; gap: 4px; padding-bottom: 3px; }
</style>
