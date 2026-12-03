<script lang="ts">
  import { ed } from "../state/editor.svelte";
  import BrushTip from "./BrushTip.svelte";
  import TierChoice from "./TierChoice.svelte";
</script>

<!-- Spot healing: the brush, and how the brushed spot is made again. -->
<BrushTip />
<label>Heal with <TierChoice title="How to heal" bind:value={ed.fillTier} /></label>
