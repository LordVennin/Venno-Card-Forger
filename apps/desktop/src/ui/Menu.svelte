<script lang="ts">
  import type { Snippet } from "svelte";

  // A menu at a place in the window (kept inside it). A click anywhere else, Escape, or the window
  // losing the focus, closes it. Its items are MenuItem and MenuSeparator. `inside` names what
  // else counts as part of it (a menu bar's titles, which handle their own clicks).
  let { x, y, onclose, inside = ".menu", children }: { x: number; y: number; onclose: () => void; inside?: string; children: Snippet } = $props();
</script>

<svelte:window
  onpointerdown={(e) => !(e.target as HTMLElement).closest(inside) && onclose()}
  onkeydowncapture={(e) => e.key === "Escape" && (e.preventDefault(), onclose())}
  onblur={onclose}
/>

<div class="menu" style:left="{Math.min(x, window.innerWidth - 230)}px" style:top="{Math.min(y, window.innerHeight - 190)}px" role="menu">
  {@render children()}
</div>

<style>
  .menu { position: fixed; z-index: 10; min-width: 200px; display: flex; flex-direction: column; padding: 4px; background: var(--bg-bar); border: 1px solid var(--edge); border-radius: var(--radius-lg); box-shadow: var(--bevel-out), var(--shadow-pop); font-size: 13px; }
</style>
