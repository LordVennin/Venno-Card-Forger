<script lang="ts">
  import Popover from "../ui/Popover.svelte";
  import { ADJUSTMENTS, newAdjustment, newImage, newPaintLayer, newShape, newText } from "../state/document";
  import { ed } from "../state/editor.svelte";

  // New layers, just above the selected one: text, a rectangle, a picture from a file, or an empty layer to paint on.
  let imageInput = $state<HTMLInputElement>();
</script>

<Popover label="New ▾" small title="Add a new layer above the selected one" disabled={ed.busy}>
  {#snippet children(close)}
    <button onclick={() => (close(), newText())} title="New text layer (T)">Text</button>
    <button onclick={() => (close(), newShape())} title="New rectangle">Shape</button>
    <button onclick={() => (close(), imageInput?.click())} title="New layer from a picture file">Picture…</button>
    <button onclick={() => (close(), newPaintLayer())} title="New empty layer to paint on">Paint layer</button>
    <span class="head">Adjustment</span>
    {#each Object.entries(ADJUSTMENTS) as [type, { name }]}
      <button onclick={() => (close(), newAdjustment(type as keyof typeof ADJUSTMENTS))} title="A layer that changes the colors of everything beneath it (Clip: only the layer below). Its sliders are in Properties.">{name}</button>
    {/each}
  {/snippet}
</Popover>
<input bind:this={imageInput} type="file" accept=".png,.jpg,.jpeg,.webp" hidden onchange={newImage} />

<style>
  .head { font-size: 11px; color: var(--text-dim); margin-top: 4px; }
</style>
