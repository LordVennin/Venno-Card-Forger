<script lang="ts">
  import { ed } from "../state/editor.svelte";
  import { doubleClick, pointerDown, pointerMove, pointerUp, wheel } from "../state/input";
  import { applyView, prepareSoon } from "../state/view";
  import BrushOverlay from "./BrushOverlay.svelte";
  import DrawingOverlay from "./DrawingOverlay.svelte";
  import EmptyState from "./EmptyState.svelte";
  import MoveHandles from "./MoveHandles.svelte";
  import PrintGuides from "./PrintGuides.svelte";
  import { panels } from "../state/panels.svelte";
  import SelectionOverlay from "./SelectionOverlay.svelte";
  import TextBox from "./TextBox.svelte";
  import ZoomControl from "./ZoomControl.svelte";

  // The canvas the core's frame is drawn on, and what is drawn over it: the move tool's handles,
  // the selection, the box text is typed into, the healing path and the brush's outline.

  $effect(() => {
    void [ed.tool, ed.active];
    prepareSoon();
  });

  // Keep the view in step with the window.
  $effect(() => {
    if (!ed.stage) return;
    const observer = new ResizeObserver(() => applyView());
    observer.observe(ed.stage);
    return () => observer.disconnect();
  });
</script>

<section class="stage" bind:this={ed.stage}>
  {#if ed.nothingOpen}<EmptyState />{/if}
  <canvas
    bind:this={ed.canvas}
    onpointerdown={pointerDown}
    onpointermove={pointerMove}
    onpointerup={pointerUp}
    onpointercancel={() => void pointerUp()}
    ondblclick={doubleClick}
    class:moving={ed.tool === "move"}
    class:picking={ed.tool === "pick"}
    class:panning={ed.spaceHeld}
    onpointerleave={() => (ed.cursor = null)}
    onwheel={wheel}
    oncontextmenu={(e) => e.preventDefault()}
  ></canvas>
  {#if ed.tool === "move" && ed.box && !ed.typing}<MoveHandles box={ed.box} />{/if}
  {#if panels.guides && !ed.nothingOpen}<PrintGuides />{/if}
  <SelectionOverlay />
  {#if ed.drawing}<DrawingOverlay />{/if}
  {#if ed.typing}<TextBox />{/if}
  <BrushOverlay />
  {#if !ed.nothingOpen}<ZoomControl />{/if}
</section>

<style>
  .stage {
    grid-area: stage;
    position: relative;
    overflow: hidden;
    /* Checkerboard, so transparency and the area around the document are visible. */
    background: repeating-conic-gradient(var(--checker-light) 0% 25%, var(--checker-dark) 0% 50%) 0 0 / 18px 18px;
    /* Sunk a little below the panels around it. */
    box-shadow: inset 0 0 0 1px var(--edge), inset 0 8px 18px -10px rgba(0, 0, 0, 0.8);
  }
  canvas { position: absolute; inset: 0; width: 100%; height: 100%; touch-action: none; cursor: crosshair; user-select: none; -webkit-user-select: none; -webkit-user-drag: none; }
  canvas.moving { cursor: default; }
  canvas.picking { cursor: crosshair; }
  canvas.panning { cursor: grab; }
</style>
