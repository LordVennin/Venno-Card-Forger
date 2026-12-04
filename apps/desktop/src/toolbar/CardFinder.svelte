<script lang="ts">
  import { card, fileName } from "../state/card.svelte";
  import { ed } from "../state/editor.svelte";

  // In the middle of the top bar: the card that is open. (Its template, art and set are in the card
  // panel on the left while it is open.)
  const title = $derived(card.side?.name || (card.filePath ? fileName(card.filePath) : "") || (ed.nothingOpen ? "" : "Untitled"));
</script>

<div class="finder">
  {#if title}<b class="title" title={card.filePath || undefined}>{title}</b>{/if}

</div>

<style>
  .finder { flex: 1; min-width: 0; display: flex; justify-content: center; gap: 2px; }
  .finder { align-items: center; gap: 8px; }
  .title { font-weight: 600; max-width: 40%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .finder :global(> button) { max-width: 40%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
</style>
