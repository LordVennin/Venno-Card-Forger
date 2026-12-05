<script lang="ts">
  import { setProp } from "../state/document";
  import { ed } from "../state/editor.svelte";
  import BrushTip from "./BrushTip.svelte";

  // The effect area: where the selected layer's effects show. Show paints them in, Hide paints them
  // out; the layer itself is never touched. A layer's first stroke starts it with none shown (Show)
  // or all shown (Hide), so the first stroke does what it says.
  const area = $derived(ed.selected?.effectsMask);
  const effects = $derived((ed.selected?.effects ?? []).filter((e) => e.enabled).length);
</script>

<div class="modes" role="group" aria-label="What the brush does">
  <button class:active={ed.fxShow} aria-pressed={ed.fxShow} title="Paint where the layer's effects show" onclick={() => (ed.fxShow = true)}>Show effects here</button>
  <button class:active={!ed.fxShow} aria-pressed={!ed.fxShow} title="Paint where the layer's effects are hidden" onclick={() => (ed.fxShow = false)}>Hide effects here</button>
</div>
<BrushTip />
{#if ed.selected && !effects}
  <span class="note">This layer has no effects: add a shadow or glow under Effects first.</span>
{:else if area}
  <button class="small" title="Show the layer's effects everywhere again" onclick={() => setProp({ effectsMask: null }, "Remove effect area")}>Show them everywhere</button>
{/if}

<style>
  .modes { display: flex; }
  .modes button { border-radius: 0; white-space: nowrap; }
  .modes button:first-child { border-radius: var(--radius) 0 0 var(--radius); }
  .modes button:last-child { border-radius: 0 var(--radius) var(--radius) 0; }
  .modes button.active { background: var(--grad-pressed); box-shadow: var(--bevel-in); color: var(--accent-hi); }
  .note { font-size: 12px; color: var(--text-dim); white-space: nowrap; }
</style>
