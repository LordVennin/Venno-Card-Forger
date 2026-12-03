<script lang="ts">
  import Slider from "../ui/Slider.svelte";
  import { ed } from "../state/editor.svelte";
  import BrushTip from "./BrushTip.svelte";
</script>

<!-- The eraser, which can also bring back what it took. -->
<BrushTip />
<Slider label="Opacity" min={0.05} max={1} step={0.05} bind:value={ed.opacity} format={(v) => `${Math.round(v * 100)}%`} />
<label title="Bring back what was erased, instead of erasing. Works on any layer that is not a paint layer: those are erased through a mask, so nothing is lost."><input type="checkbox" bind:checked={ed.restore} /> Restore</label>
