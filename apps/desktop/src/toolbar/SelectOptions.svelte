<script lang="ts">
  import { ed } from "../state/editor.svelte";
</script>

<!-- The select tool's options: how to select, and the magic wand's settings. -->
<select bind:value={ed.selectMode} title="How to select">
  <option value="rect">Rectangle</option>
  <option value="lasso">Lasso</option>
  <option value="wand">Magic wand</option>
</select>
{#if ed.selectMode === "wand"}
  <label title="How different a color may be and still be selected">Tolerance <input type="range" min="0" max="128" bind:value={ed.wandTolerance} /> <output>{ed.wandTolerance}</output></label>
  <label title="Only the part touching the click; off: that color everywhere on the layer"><input type="checkbox" bind:checked={ed.wandContiguous} /> Contiguous</label>
{/if}

<style>
  label { display: flex; align-items: center; gap: 4px; color: #b5b7bd; }
  input[type="range"] { width: 70px; }
  output { min-width: 2.6em; color: #e6e6e6; font-variant-numeric: tabular-nums; }
  select { background: #3a3d43; color: inherit; border: 1px solid #50545c; border-radius: 4px; padding: 3px 6px; font: inherit; }
</style>
