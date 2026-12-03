<script lang="ts">
  import type { Snippet } from "svelte";

  // A menu at a place in the window (kept inside it). A click anywhere else, or the window
  // losing the focus, closes it. Its items are MenuItem.
  let { x, y, onclose, children }: { x: number; y: number; onclose: () => void; children: Snippet } = $props();
</script>

<svelte:window onpointerdown={(e) => !(e.target as HTMLElement).closest(".menu") && onclose()} onblur={onclose} />

<div class="menu" style:left="{Math.min(x, window.innerWidth - 190)}px" style:top="{Math.min(y, window.innerHeight - 190)}px" role="menu">
  {@render children()}
</div>

<style>
  .menu { position: fixed; z-index: 10; min-width: 170px; display: flex; flex-direction: column; padding: 4px; background: var(--bg-bar); border: 1px solid var(--border); border-radius: var(--radius-lg); box-shadow: var(--shadow-pop); font-size: 13px; }
</style>
