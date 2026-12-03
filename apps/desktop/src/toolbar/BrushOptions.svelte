<script lang="ts">
  import Slider from "../ui/Slider.svelte";
  import { ed } from "../state/editor.svelte";
  import BrushTip from "./BrushTip.svelte";
</script>

<!-- The brush: it paints the color at the bottom of the tool column. -->
<BrushTip />
<Slider label="Opacity" min={0.05} max={1} step={0.05} bind:value={ed.opacity} format={(v) => `${Math.round(v * 100)}%`} />
