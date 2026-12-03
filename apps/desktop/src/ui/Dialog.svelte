<script lang="ts">
  import type { Snippet } from "svelte";

  // A dialog over the window: a click beside it or Escape closes it, unless `closable` is off
  // (while it is busy with something that must not be left).
  let {
    label,
    width = "min(520px, 92vw)",
    closable = true,
    onclose,
    children,
  }: { label: string; width?: string; closable?: boolean; onclose: () => void; children: Snippet } = $props();
</script>

<svelte:window onkeydowncapture={(e) => e.key === "Escape" && closable && (e.preventDefault(), onclose())} />

<div class="backdrop" role="presentation" onclick={(e) => e.target === e.currentTarget && closable && onclose()}>
  <div class="dialog" role="dialog" aria-label={label} style:width>
    {@render children()}
  </div>
</div>

<style>
  .backdrop { position: fixed; inset: 0; background: rgba(5, 6, 8, 0.55); display: flex; align-items: center; justify-content: center; z-index: 50; }
  .dialog { background: var(--bg-panel); border: 1px solid var(--edge); border-radius: 8px; box-shadow: var(--bevel-out), 0 20px 50px rgba(0, 0, 0, 0.6); padding: 16px 18px; max-height: 88vh; display: flex; flex-direction: column; gap: 8px; color: var(--text-strong); }
</style>
