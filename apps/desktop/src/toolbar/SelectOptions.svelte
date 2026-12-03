<script lang="ts">
  import Slider from "../ui/Slider.svelte";
  import { ed } from "../state/editor.svelte";
</script>

<!-- The select tool's options: how to select, and the magic wand's settings. -->
<select bind:value={ed.selectMode} title="How to select">
  <option value="rect">Rectangle</option>
  <option value="lasso">Lasso</option>
  <option value="wand">Magic wand</option>
</select>
{#if ed.selectMode === "wand"}
  <Slider label="Tolerance" title="How different a color may be and still be selected" min={0} max={128} bind:value={ed.wandTolerance} />
  <label title="Only the part touching the click; off: that color everywhere on the layer"><input type="checkbox" bind:checked={ed.wandContiguous} /> Contiguous</label>
{/if}
