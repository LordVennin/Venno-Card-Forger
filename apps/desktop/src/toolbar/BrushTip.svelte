<script lang="ts">
  import Slider from "../ui/Slider.svelte";
  import { ed } from "../state/editor.svelte";

  const percent = (v: number) => `${Math.round(v * 100)}%`;
</script>

<!-- The brush's size and hardness, shared by every tool that brushes. -->
<Slider label="Size" title="Brush size in document pixels ([ and ])" min={1} max={800} bind:value={ed.size} />
<Slider label="Hardness" min={0} max={1} step={0.05} bind:value={ed.hardness} format={percent} />
