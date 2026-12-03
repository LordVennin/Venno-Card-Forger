<script lang="ts">
  import { hasNative } from "../lib/native";
  import { ed } from "../state/editor.svelte";
  import { fillSelected } from "../state/pictures";
</script>

<!-- How to heal (with the healing brush in hand), and filling the selection (while there is one). Both need the native side. -->
{#if hasNative && ed.tool === "heal" && !ed.sel}
  <select bind:value={ed.fillTier} title="How to heal">
    <option value="auto">Automatic</option>
    <option value="sd">Stable Diffusion</option>
    <option value="lama">LaMa model</option>
    <option value="patchmatch">PatchMatch</option>
  </select>
{/if}
{#if hasNative && ed.sel}
  <button onclick={fillSelected} disabled={ed.busy || !ed.active} title="Paint over the selection on the selected image layer, made up from what is around it. The result is its own layer.">Fill selection</button>
  <select bind:value={ed.fillTier} title="How to make the fill">
    <option value="auto">Automatic</option>
    <option value="sd">Stable Diffusion</option>
    <option value="lama">LaMa model</option>
    <option value="patchmatch">PatchMatch</option>
  </select>
{/if}
