<script lang="ts">
  import { ed } from "../state/editor.svelte";
  import BrushTip from "./BrushTip.svelte";
  import TierChoice from "./TierChoice.svelte";
</script>

<!-- Spot healing: the brush, and how the brushed spot is made again. -->
<BrushTip />
<label>Heal with <TierChoice title="How to heal: PatchMatch takes a fraction of a second; the LaMa model and Stable Diffusion take seconds" bind:value={ed.healTier} /></label>
