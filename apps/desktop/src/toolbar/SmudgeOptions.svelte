<script lang="ts">
  import Slider from "../ui/Slider.svelte";
  import { ed } from "../state/editor.svelte";
  import BrushTip from "./BrushTip.svelte";
</script>

<!-- Smudging: how far the colors are dragged. -->
<BrushTip />
<Slider label="Strength" title="How far the colors are dragged: higher carries them further along the stroke" min={0.05} max={0.98} step={0.01} bind:value={ed.strength} format={(v) => `${Math.round(v * 100)}%`} />
