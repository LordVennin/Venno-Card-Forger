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

<style>
  button {
    background: #3a3d43;
    color: inherit;
    border: 1px solid #50545c;
    border-radius: 4px;
    padding: 4px 10px;
    font: inherit;
  }
  button:disabled { opacity: 0.4; }
  select { background: #3a3d43; color: inherit; border: 1px solid #50545c; border-radius: 4px; padding: 3px 6px; font: inherit; }
</style>
