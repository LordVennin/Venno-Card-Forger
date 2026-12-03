<script lang="ts">
  import Slider from "../ui/Slider.svelte";
  import { ed } from "../state/editor.svelte";

  const modes = [
    { mode: "rect", name: "Rectangle", title: "Drag out a rectangle" },
    { mode: "lasso", name: "Lasso", title: "Draw around what to select" },
    { mode: "wand", name: "Magic wand", title: "Click a color on the selected layer to select it" },
  ] as const;
</script>

<!-- The select tool's options: how to select, and the magic wand's settings. -->
<div class="modes" role="group" aria-label="How to select">
  {#each modes as m (m.mode)}
    <button class:active={ed.selectMode === m.mode} aria-pressed={ed.selectMode === m.mode} title={m.title} onclick={() => (ed.selectMode = m.mode)}>{m.name}</button>
  {/each}
</div>
{#if ed.selectMode === "wand"}
  <Slider label="Tolerance" title="How different a color may be and still be selected" min={0} max={128} bind:value={ed.wandTolerance} />
  <label title="Only the part touching the click; off: that color everywhere on the layer"><input type="checkbox" bind:checked={ed.wandContiguous} /> Contiguous</label>
{/if}
<span class="note">Shift adds · Ctrl takes away</span>

<style>
  .modes { display: flex; }
  .modes button { border-radius: 0; margin-left: -1px; }
  .modes button:first-child { border-radius: var(--radius) 0 0 var(--radius); margin-left: 0; }
  .modes button:last-child { border-radius: 0 var(--radius) var(--radius) 0; }
</style>
