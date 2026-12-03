<script lang="ts">
  import { card, fileName } from "../state/card.svelte";
  import { openDocument, saveDocument } from "../state/card-panel.svelte";
  import { ed } from "../state/editor.svelte";
</script>

<!-- Opening and saving a card with its layers. -->
<h2 class="heading">File</h2>
<div class="row">
  <button onclick={() => openDocument()} disabled={ed.busy} title="Open a saved card (.cardsmith)">Open…</button>
  <button onclick={saveDocument} disabled={ed.busy} title="Save the card with its layers, to carry on with later">Save…</button>
  <span class="path" title={card.filePath}>{card.filePath ? fileName(card.filePath) : ""}</span>
</div>
{#if card.filePath && !card.raw && !card.folder}
  <p class="note">This file opened as plain layers: move, restyle, paint and export as before. Its card form is not available, because its template is not in the templates folder or it was not built as a card here.</p>
{/if}
