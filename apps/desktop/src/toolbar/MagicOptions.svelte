<script lang="ts">
  import { ed } from "../state/editor.svelte";
</script>

<!-- The magic eraser's options. -->
<label title="How alike a color must be to be erased: low takes only the color clicked, high takes more">Tolerance <input type="range" min="0" max="128" bind:value={ed.tolerance} /> <output>{ed.tolerance}</output></label>
<label title="Off: erase that color everywhere on the layer, not only where it touches the click"><input type="checkbox" bind:checked={ed.contiguous} /> Touching only</label>

<style>
  label { display: flex; align-items: center; gap: 4px; color: #b5b7bd; }
  input[type="range"] { width: 70px; }
  output { min-width: 2.6em; color: #e6e6e6; font-variant-numeric: tabular-nums; }
</style>
