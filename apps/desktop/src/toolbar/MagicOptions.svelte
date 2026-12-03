<script lang="ts">
  import Slider from "../ui/Slider.svelte";
  import { ed } from "../state/editor.svelte";
</script>

<!-- The magic eraser's options. -->
<Slider label="Tolerance" title="How alike a color must be to be erased: low takes only the color clicked, high takes more" min={0} max={128} bind:value={ed.tolerance} />
<label title="Off: erase that color everywhere on the layer, not only where it touches the click"><input type="checkbox" bind:checked={ed.contiguous} /> Touching only</label>
