<script lang="ts">
  import Tabs from "../ui/Tabs.svelte";
  import { ed } from "../state/editor.svelte";
  import { panels } from "../state/panels.svelte";
  import History from "./History.svelte";
  import LayerProps from "./LayerProps.svelte";
  import Timings from "./Timings.svelte";

  // Under the layers: the selected layer's properties, the history and the timings, in tabs.
  // The grip above them drags the area taller or shorter; the open tab clicked again, or ▾,
  // folds it down to its tabs.
  const TABS = [
    { id: "properties" as const, name: "Properties", title: "The selected layer's properties" },
    { id: "history" as const, name: "History", title: "Every step, to go back to" },
    { id: "timings" as const, name: "Timings", title: "How long the last stroke and drag took" },
  ];

  let area = $state<HTMLElement>();
  let resizing: { y: number; height: number } | null = null;

  function down(e: PointerEvent) {
    if (e.button !== 0) return;
    resizing = { y: e.clientY, height: panels.lowerHeight };
    (e.currentTarget as HTMLElement).setPointerCapture?.(e.pointerId);
  }

  function move(e: PointerEvent) {
    if (!resizing || !area) return;
    // As tall as leaves the list some room, and never shorter than a few lines.
    const panel = area.parentElement!.getBoundingClientRect();
    const most = Math.max(120, panel.height - 220);
    panels.lowerHeight = Math.round(Math.min(most, Math.max(100, resizing.height + resizing.y - e.clientY)));
  }

  function up() {
    if (!resizing) return;
    resizing = null;
    panels.save();
  }

  function fold() {
    panels.lowerFolded = !panels.lowerFolded;
    panels.save();
  }
</script>

<section class="lower" bind:this={area} style:height={panels.lowerFolded ? "auto" : `${panels.lowerHeight}px`}>
  {#if !panels.lowerFolded}
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="resize" title="Drag to make this taller or shorter" onpointerdown={down} onpointermove={move} onpointerup={up} onpointercancel={up}></div>
  {/if}
  <Tabs label="The selected layer, history and timings" tabs={TABS} value={panels.tab} onselect={(id) => panels.openTab(id)}>
    {#snippet end()}
      <button class="fold" onclick={fold} title={panels.lowerFolded ? "Open this area" : "Fold this area down to its tabs"} aria-expanded={!panels.lowerFolded}>{panels.lowerFolded ? "▴" : "▾"}</button>
    {/snippet}
  </Tabs>
  {#if !panels.lowerFolded}
    <div class="body">
      {#if panels.tab === "properties"}
        {#if ed.selected}<LayerProps layer={ed.selected} />{:else}<p class="note">Select a layer to see its properties.</p>{/if}
      {:else if panels.tab === "history"}
        <History />
      {:else}
        <Timings />
      {/if}
    </div>
  {/if}
</section>

<style>
  .lower { display: flex; flex-direction: column; flex: none; min-height: 0; border-top: 1px solid var(--edge); box-shadow: inset 0 1px 0 var(--hi); }
  .resize { height: 6px; flex: none; cursor: ns-resize; background: var(--bg-bar); touch-action: none; display: grid; place-items: center; }
  .resize::after { content: ""; width: 28px; height: 2px; border-radius: 1px; background: var(--border); }
  .resize:hover::after { background: var(--text-dim); }
  .fold, .fold:hover:not(:disabled) { background: none; border: none; box-shadow: none; padding: 0 6px; color: var(--text-dim); font-size: 11px; }
  .fold:hover { color: var(--text); }
  .body { flex: 1; min-height: 0; overflow: auto; padding: 8px 10px; }
</style>
