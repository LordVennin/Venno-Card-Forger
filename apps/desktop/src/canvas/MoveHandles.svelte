<script lang="ts">
  import type { Rect } from "../lib/core";
  import { handleDown, handleMove, handleUp } from "../state/input";
  import { onScreen } from "../state/view";

  // The selected layer's outline, with a handle at each corner to scale it and a round one to turn it.
  let { box }: { box: Rect } = $props();
  const at = $derived(onScreen(box));
</script>

<div class="outline" style:left="{at.left}px" style:top="{at.top}px" style:width="{at.width}px" style:height="{at.height}px">
  {#each [{ hx: 0, hy: 0 }, { hx: 1, hy: 0 }, { hx: 0, hy: 1 }, { hx: 1, hy: 1 }] as corner}
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div
      class="handle"
      style:left="{corner.hx * 100}%"
      style:top="{corner.hy * 100}%"
      style:cursor={corner.hx === corner.hy ? "nwse-resize" : "nesw-resize"}
      onpointerdown={(e) => handleDown(e, corner)}
      onpointermove={handleMove}
      onpointerup={handleUp}
    ></div>
  {/each}
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="handle turn" title="Drag to turn (Shift: steps of 15°)" onpointerdown={(e) => handleDown(e, null)} onpointermove={handleMove} onpointerup={handleUp}></div>
</div>

<style>
  .outline { position: absolute; border: 1px solid var(--guide); outline: 1px solid rgba(0, 0, 0, 0.5); pointer-events: none; box-sizing: border-box; }
  .handle { position: absolute; width: 10px; height: 10px; margin: -5px 0 0 -5px; background: #fff; border: 1px solid #1f5fd0; pointer-events: auto; touch-action: none; user-select: none; -webkit-user-select: none; -webkit-user-drag: none; }
  .handle.turn { left: 50%; top: -22px; border-radius: 50%; cursor: grab; }
</style>
