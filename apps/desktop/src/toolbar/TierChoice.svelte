<script lang="ts">
  // How a fill is made: the fill tiers, best first, or the best one installed. A tier that is not
  // installed says so, and the LaMa model, when chosen and missing, can be downloaded from here.
  import { card } from "../state/card.svelte";
  import { lamaReady } from "../state/models.svelte";
  import LamaDownload from "../ui/LamaDownload.svelte";

  let { value = $bindable(), title }: { value: string; title: string } = $props();
  const missing = (id: string) => card.tiers.some((t) => t.id === id && !t.ok);
</script>

<select bind:value {title}>
  <option value="auto">Automatic</option>
  <option value="sd">Stable Diffusion{missing("sd") ? " (not installed)" : ""}</option>
  <option value="lama">LaMa model{missing("lama") ? " (not installed)" : ""}</option>
  <option value="patchmatch">PatchMatch</option>
</select>
{#if value === "lama" && card.tiers.length && !lamaReady()}<LamaDownload compact />{/if}
