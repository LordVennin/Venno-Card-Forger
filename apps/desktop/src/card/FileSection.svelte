<script lang="ts">
  import { card, fileName } from "../state/card.svelte";
  import { openDocument, saveDocument } from "../state/card-panel.svelte";
  import { ed } from "../state/editor.svelte";
</script>

<!-- Opening and saving a card with its layers. -->
<h2>File</h2>
<div class="row">
  <button onclick={() => openDocument()} disabled={ed.busy} title="Open a saved card (.cardsmith)">Open…</button>
  <button onclick={saveDocument} disabled={ed.busy} title="Save the card with its layers, to carry on with later">Save…</button>
  <span class="path" title={card.filePath}>{card.filePath ? fileName(card.filePath) : ""}</span>
</div>
{#if card.filePath && !card.raw && !card.folder}
  <p class="note">This file opened as plain layers: move, restyle, paint and export as before. Its card form is not available, because its template is not in the templates folder or it was not built as a card here.</p>
{/if}

<style>
  h2 { font-size: 12px; text-transform: uppercase; letter-spacing: 0.08em; color: #9a9ca3; margin: 8px 0 0; }
  .row { display: flex; flex-wrap: wrap; gap: 6px; align-items: center; }
  .path { color: #9a9ca3; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  button { background: #3a3d43; color: inherit; border: 1px solid #50545c; border-radius: 4px; padding: 4px 10px; font: inherit; white-space: nowrap; }
  button:disabled { opacity: 0.4; }
  .note { color: #9a9ca3; margin: 0; font-size: 12px; }
</style>
