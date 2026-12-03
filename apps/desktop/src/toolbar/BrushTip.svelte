<script lang="ts">
  import Slider from "../ui/Slider.svelte";
  import { ed } from "../state/editor.svelte";

</script>

<!-- The brush's size and hardness, shared by every tool that brushes. -->
<Slider label="Size" title="Brush size in document pixels ([ and ])" min={1} max={800} bind:value={ed.size} unit="px" />
<Slider label="Hardness" min={0} max={1} step={0.05} bind:value={ed.hardness} percent />
