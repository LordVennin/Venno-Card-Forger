<script lang="ts">
  // How a fill is made: the fill tiers, best first, or the best one installed.
  let { value = $bindable(), title }: { value: string; title: string } = $props();
</script>

<select bind:value {title}>
  <option value="auto">Automatic</option>
  <option value="sd">Stable Diffusion</option>
  <option value="lama">LaMa model</option>
  <option value="patchmatch">PatchMatch</option>
</select>
