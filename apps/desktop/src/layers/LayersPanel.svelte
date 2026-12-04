<script lang="ts">
  import Slider from "../ui/Slider.svelte";
  import { duplicateSelected, removeSelected, setProp } from "../state/document";
  import { ed } from "../state/editor.svelte";
  import { panels } from "../state/panels.svelte";
  import FolderTab from "../ui/FolderTab.svelte";
  import LayersList from "./LayersList.svelte";
  import LowerTabs from "./LowerTabs.svelte";
  import NewLayer from "./NewLayer.svelte";

  // The layers panel: the selected layer's blend mode and opacity over the list, the list, the
  // buttons for new layers, copies and deleting, and the tabs under them (its properties, the
  // history, the timings). Its folder tab, or L, hides it.
  const BLENDS = ["normal", "multiply", "screen", "overlay", "softLight", "linearLight", "luminosity"];
  let list = $state<HTMLElement>();
</script>

<aside class:reordering={ed.dragged !== null} class:closed={!panels.layersOpen} aria-label="Layers">
  <FolderTab label="Layers" keys="L" side="right" open={panels.layersOpen} ontoggle={() => panels.toggleLayers()} />
  {#if panels.layersOpen}
    <div class="top">
      <h2 class="heading">Layers</h2>
      <div class="look">
        <select value={ed.selected?.blend ?? "normal"} disabled={!ed.selected} title="Blend mode: how the selected layer mixes with what is under it" onchange={(e) => setProp({ blend: e.currentTarget.value }, "Blend mode")}>
          {#each BLENDS as mode}<option value={mode}>{mode}</option>{/each}
        </select>
        <Slider label="Opacity" title="The selected layer's opacity" min={0} max={1} step={0.01} disabled={!ed.selected} value={ed.selected?.opacity ?? 1} percent onchange={(v) => setProp({ opacity: v }, "Opacity")} />
      </div>
    </div>
    <div class="list" bind:this={list}><LayersList scroller={list} /></div>
    <div class="actions">
      <NewLayer />
      <span class="spacer"></span>
      <button class="small" onclick={duplicateSelected} disabled={ed.busy || !ed.active} title="Make a copy of the selected layer just above it (Ctrl+J)">Duplicate</button>
      <button class="small" onclick={removeSelected} disabled={ed.busy || !ed.active} title="Delete the selected layer (Del)">Delete</button>
    </div>
    <LowerTabs />
  {/if}
</aside>

<style>
  aside {
    grid-area: aside;
    position: relative;
    display: flex;
    flex-direction: column;
    min-height: 0;
    min-width: 0;
    background: var(--bg-panel);
    border-left: 1px solid var(--edge);
    box-shadow: var(--bevel-out);
  }
  aside.closed { border-left: none; }
  /* While a row is dragged, the pointer shows it over the whole panel. */
  aside.reordering, aside.reordering :global(*) { cursor: grabbing !important; }
  .top { padding: 8px 10px 6px; flex: none; }
  h2 { margin: 4px 0 8px; }
  /* The blend mode on one line, the opacity under it. */
  .look { display: flex; flex-direction: column; align-items: stretch; gap: 6px; --label-gap: 6px; --slider-width: 118px; font-size: 12px; }
  /* The list sits in a well sunk into the panel. */
  .list { flex: 1; min-height: 60px; overflow: auto; margin: 0 8px; padding: 3px; background: var(--bg-app); border: 1px solid var(--border); border-radius: var(--radius); box-shadow: var(--bevel-in); }
  .actions { display: flex; align-items: center; gap: 4px; padding: 6px 10px; flex: none; }
</style>
