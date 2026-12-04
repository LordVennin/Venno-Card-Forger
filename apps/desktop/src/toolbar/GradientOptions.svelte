<script lang="ts">
  import ColorPicker from "../ui/ColorPicker.svelte";
  import { ed } from "../state/editor.svelte";
</script>

<!-- The gradient tool: linear or radial, from the brush color to clear or to a second color. -->
<div class="modes" role="group" aria-label="What kind of gradient">
  <button class:active={!ed.gradientRadial} aria-pressed={!ed.gradientRadial} onclick={() => (ed.gradientRadial = false)}>Linear</button>
  <button class:active={ed.gradientRadial} aria-pressed={ed.gradientRadial} onclick={() => (ed.gradientRadial = true)} title="Out from where the drag starts">Radial</button>
</div>
<label>
  To
  <select value={ed.gradientToClear ? "clear" : "color"} onchange={(e) => (ed.gradientToClear = e.currentTarget.value === "clear")}>
    <option value="clear">clear</option>
    <option value="color">a color</option>
  </select>
</label>
{#if !ed.gradientToClear}<ColorPicker value={ed.gradientColor} title="The color the gradient ends in" oninput={(c) => (ed.gradientColor = c)} />{/if}
<span class="note">Drag from where it starts to where it ends · over the selection, or the whole card</span>

<style>
  .modes { display: flex; }
  .modes button { border-radius: 0; }
  .modes button:first-child { border-radius: var(--radius) 0 0 var(--radius); }
  .modes button:last-child { border-radius: 0 var(--radius) var(--radius) 0; }
  .modes button.active { background: var(--grad-pressed); box-shadow: var(--bevel-in); color: var(--accent-hi); }
</style>
