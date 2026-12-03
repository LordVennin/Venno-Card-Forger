<script lang="ts">
  import Popover from "../ui/Popover.svelte";
  import { newImage, newPaintLayer, newShape, newText } from "../state/document";
  import { ed } from "../state/editor.svelte";

  // New layers, just above the selected one: text, a rectangle, a picture from a file, or an empty layer to paint on.
  let imageInput = $state<HTMLInputElement>();
</script>

<Popover label="New ▾" small title="Add a new layer above the selected one" disabled={ed.busy}>
  {#snippet children(close)}
    <button onclick={() => (close(), newText())} title="New text layer (T)">Text</button>
    <button onclick={() => (close(), newShape())} title="New rectangle">Shape</button>
    <button onclick={() => (close(), imageInput?.click())} title="New layer from a picture file">Picture…</button>
    <button onclick={() => (close(), newPaintLayer())} title="New empty layer to paint on">Paint layer</button>
  {/snippet}
</Popover>
<input bind:this={imageInput} type="file" accept=".png,.jpg,.jpeg,.webp" hidden onchange={newImage} />
