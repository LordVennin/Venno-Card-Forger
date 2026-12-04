<script lang="ts">
  import Slider from "../ui/Slider.svelte";
  import { ed } from "../state/editor.svelte";
</script>

<!-- The shape tool: rectangles (with rounded corners) or ellipses, in the brush color. -->
<div class="modes" role="group" aria-label="What shape">
  <button class:active={ed.shapeKind === "rect"} aria-pressed={ed.shapeKind === "rect"} onclick={() => (ed.shapeKind = "rect")}>Rectangle</button>
  <button class:active={ed.shapeKind === "ellipse"} aria-pressed={ed.shapeKind === "ellipse"} onclick={() => (ed.shapeKind = "ellipse")}>Ellipse</button>
</div>
{#if ed.shapeKind === "rect"}<Slider label="Corners" title="How round the corners are, in card pixels" min={0} max={400} bind:value={ed.corner} unit="px" />{/if}
<span class="note">Drag on the card · Shift: equal sides · in the brush color</span>

<style>
  .modes { display: flex; }
  .modes button { border-radius: 0; }
  .modes button:first-child { border-radius: var(--radius) 0 0 var(--radius); }
  .modes button:last-child { border-radius: 0 var(--radius) var(--radius) 0; }
  .modes button.active { background: var(--grad-pressed); box-shadow: var(--bevel-in); color: var(--accent-hi); }
</style>
