<script lang="ts">
  import { card } from "../state/card.svelte";
  import { downloaded, startCardPanel } from "../state/card-panel.svelte";
  import { ed } from "../state/editor.svelte";
  import CardTextDialog from "./CardTextDialog.svelte";
  import SetFields from "./SetFields.svelte";
  import SettingsDialog from "./SettingsDialog.svelte";
  import TemplateDownloads from "./TemplateDownloads.svelte";

  // The card's side of the window. Its text is typed on the card itself; the card is found and its
  // template chosen in the top bar; its art and fill are in the art layer's properties. What stays
  // here, while a card is open, is its set, rarity and set symbol, and what the build warns of.
  // What it all does is in `state/card-panel.svelte.ts`.

  startCardPanel();
  // A field the canvas asked for (text that is not typed on the card) is in the card's text dialog.
  $effect(() => {
    if (ed.focusField) card.showText = true;
  });
</script>

{#if card.raw && card.side}
  <aside class="card">
    <h3>Set</h3>
    <SetFields />
    {#each card.warnings as warning}<p class="warning">{warning}</p>{/each}
  </aside>
{:else if card.filePath && !card.folder}
  <aside class="card">
    <p class="note">This file opened as plain layers: move, restyle, paint and export as before. Its card is not available, because its template is not in the templates folder or it was not built as a card here.</p>
  </aside>
{/if}

{#if card.showText}<CardTextDialog />{/if}
{#if card.showDownloads}
  <TemplateDownloads start={card.downloadNow} say={(text) => (ed.status = text)} close={() => ((card.showDownloads = false), (card.downloadNow = undefined))} imported={downloaded} />
{/if}
{#if card.showSettings}<SettingsDialog />{/if}

<style>
  .card {
    grid-area: card;
    overflow: auto;
    background: var(--bg-panel);
    border-right: 1px solid var(--edge);
    box-shadow: var(--bevel-out);
    font-size: 13px;
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px;
  }
  h3 { margin: 0; font-size: 11px; text-transform: uppercase; letter-spacing: 0.08em; color: var(--text-label); }
</style>
