<script lang="ts">
  import { card } from "../state/card.svelte";
  import { downloaded, startCardPanel } from "../state/card-panel.svelte";
  import { ed } from "../state/editor.svelte";
  import CardSearch from "./CardSearch.svelte";
  import FolderTab from "../ui/FolderTab.svelte";
  import { panels } from "../state/panels.svelte";
  import CardTextDialog from "./CardTextDialog.svelte";
  import CustomCard from "./CustomCard.svelte";
  import SetFields from "./SetFields.svelte";
  import SettingsDialog from "./SettingsDialog.svelte";
  import TemplateDownloads from "./TemplateDownloads.svelte";

  // The card's side of the window: finding a card (by name, its printing, or one written from
  // nothing), and while one is open its set, rarity and set symbol, and what the build warns of.
  // Its text is typed on the card itself; its template is chosen in the top bar; its art and fill
  // are in the art layer's properties.
  // What it all does is in `state/card-panel.svelte.ts`.

  startCardPanel();
  // A field the canvas asked for (text that is not typed on the card) is in the card's text dialog.
  $effect(() => {
    if (ed.focusField) card.showText = true;
  });
</script>

<aside class="card" class:closed={!panels.cardOpen} aria-label="Card">
  <FolderTab label="Card" keys="C" side="left" open={panels.cardOpen} ontoggle={() => panels.toggleCard()} />
  {#if panels.cardOpen}
  <div class="scroll">
  <h3>Card</h3>
  <CardSearch />
  {#if card.raw}<button class="quiet" onclick={() => (card.showText = true)} title="All of the card's text in one place, for what is not typed on the card">All of the card's text…</button>{/if}
  {#if card.raw && card.side}
    <h3>Set</h3>
    <SetFields />
  {/if}
  {#if card.filePath && !card.raw && !card.folder}
    <p class="note">This file opened as plain layers: move, restyle, paint and export as before. Its card is not available, because its template is not in the templates folder or it was not built as a card here.</p>
  {/if}
  {#each card.warnings as warning}<p class="warning">{warning}</p>{/each}
</div>
  {/if}
</aside>

{#if card.showText}<CardTextDialog />{/if}
{#if card.showCustom}<CustomCard />{/if}
{#if card.showDownloads}
  <TemplateDownloads start={card.downloadNow} say={(text) => (ed.status = text)} close={() => ((card.showDownloads = false), (card.downloadNow = undefined))} imported={downloaded} />
{/if}
{#if card.showSettings}<SettingsDialog />{/if}

<style>
  .card {
    grid-area: card;
    position: relative;
    min-width: 0;
    min-height: 0;
    display: flex;
    background: var(--bg-panel);
    border-right: 1px solid var(--edge);
    box-shadow: var(--bevel-out);
    font-size: 13px;
  }
  .card.closed { border-right: none; }
  .scroll { flex: 1; min-width: 0; overflow: auto; display: flex; flex-direction: column; gap: 8px; padding: 10px; }
  h3:not(:first-child) { margin-top: 8px; }
  h3 { margin: 0; font-size: 11px; text-transform: uppercase; letter-spacing: 0.08em; color: var(--text-label); }
</style>
