<script lang="ts">
  import { newImage, newPaintLayer, newShape, newText } from "../state/document";
  import { ed } from "../state/editor.svelte";
  import History from "./History.svelte";
  import LayerProps from "./LayerProps.svelte";
  import LayersList from "./LayersList.svelte";

  // The right-hand panel: new layers, the selected layer's properties, the layers and the history.
  let imageInput = $state<HTMLInputElement>();
  let listPanel = $state<HTMLElement>();
</script>

<aside bind:this={listPanel} class:reordering={ed.dragged !== null}>
  <h2 class="heading">Layers</h2>
  <div class="new">
    <button class="small" onclick={newText} disabled={ed.busy} title="New text layer (T)">+ Text</button>
    <button class="small" onclick={newShape} disabled={ed.busy} title="New rectangle">+ Shape</button>
    <button class="small" onclick={() => imageInput?.click()} disabled={ed.busy} title="New layer from a picture file">+ Image</button>
    <button class="small" onclick={newPaintLayer} disabled={ed.busy} title="New empty layer to paint on">+ Paint</button>
    <input bind:this={imageInput} type="file" accept=".png,.jpg,.jpeg,.webp" hidden onchange={newImage} />
  </div>
  {#if ed.selected}<LayerProps layer={ed.selected} />{/if}
  <LayersList scroller={listPanel} />
  <History />
</aside>

<style>
  /* While a row is dragged, the pointer shows it over the whole panel. */
  aside.reordering, aside.reordering :global(*) { cursor: grabbing !important; }
  .new { display: flex; flex-wrap: wrap; gap: 4px; margin-bottom: 8px; }
  aside {
    grid-area: aside;
    overflow: auto;
    background: var(--bg-panel);
    border-left: 1px solid var(--edge);
    padding: 8px 10px;
  }
  h2 { margin: 4px 0 8px; }
</style>
