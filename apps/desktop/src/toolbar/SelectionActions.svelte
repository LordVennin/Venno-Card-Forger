<script lang="ts">
  import { ed } from "../state/editor.svelte";
  import { copySelection, deselect, eraseSelection, featherSelection, invertSelection } from "../state/selecting";
</script>

<!-- What can be done with the selection, shown while there is one. -->
<span class="divider"></span>
<button onclick={() => eraseSelection(false)} disabled={ed.busy || !ed.active} title="Erase the selected layer inside the selection (Delete). Nothing is lost: the eraser's Restore brings it back.">Erase inside</button>
<button onclick={() => eraseSelection(true)} disabled={ed.busy || !ed.active} title="Erase everything of the selected layer outside the selection: select a figure, then this cuts it out.">Erase outside</button>
<button onclick={copySelection} disabled={ed.busy || !ed.active} title="Copy what of the selected layer is selected onto a layer of its own just above it (Ctrl+J)">Copy to layer</button>
<button onclick={invertSelection} title="Select everything else instead (Ctrl+Shift+I)">Invert</button>
<label title="Soften the selection's edge by this many pixels"><button onclick={featherSelection}>Feather</button><input class="number" type="number" min="1" max="200" bind:value={ed.featherBy} />px</label>
<button onclick={deselect} title="Let go of the selection (Ctrl+D, Esc)">Deselect</button>

<style>
  .divider { width: 1px; align-self: stretch; background: #50545c; margin-inline: 4px; }
  label { display: flex; align-items: center; gap: 4px; color: #b5b7bd; }
  button {
    background: #3a3d43;
    color: inherit;
    border: 1px solid #50545c;
    border-radius: 4px;
    padding: 4px 10px;
    font: inherit;
  }
  button:disabled { opacity: 0.4; }
</style>
