<script lang="ts">
  import { card } from "../state/card.svelte";
  import { downloaded, startCardPanel } from "../state/card-panel.svelte";
  import { ed } from "../state/editor.svelte";
  import CardSearch from "./CardSearch.svelte";
  import FolderTab from "../ui/FolderTab.svelte";
  import { panels } from "../state/panels.svelte";
  import ArtSection from "./ArtSection.svelte";
  import CardTextDialog from "./CardTextDialog.svelte";
  import ProxyDialog from "./ProxyDialog.svelte";
  import TemplateChoice from "./TemplateChoice.svelte";
  import CustomCard from "./CustomCard.svelte";
  import SetFields from "./SetFields.svelte";
  import SettingsDialog from "./SettingsDialog.svelte";
  import TemplateDownloads from "./TemplateDownloads.svelte";

  // The card's side of the window, there only while a card is being worked on: its template (and
  // look and shadows), another card or printing, its art and fill, its set, rarity and symbol, and
  // what the build warns of. Cards are started from File › Create a proxy… and Custom card…; their
  // text is typed on the card itself.
  // What it all does is in `state/card-panel.svelte.ts`.

  startCardPanel();
  // A field the canvas asked for (text that is not typed on the card) is in the card's text dialog.
  $effect(() => {
    if (ed.focusField) card.showText = true;
  });
</script>

{#if card.raw}
  <aside class="card" class:closed={!panels.cardOpen} aria-label="Card">
    <FolderTab label="Card" keys="C" side="left" open={panels.cardOpen} ontoggle={() => panels.toggleCard()} />
    {#if panels.cardOpen}
      <div class="scroll">
        <h3>Template</h3>
        <TemplateChoice />
        <h3>Card</h3>
        <CardSearch />
        <div class="links">
          {#if card.raw.custom}<button class="quiet" onclick={() => (card.showCustom = true)} title="Change what this card says, in the list it was written in">Edit the custom card…</button>{/if}
          <button class="quiet" onclick={() => (card.showText = true)} title="All of the card's text in one place, for what is not typed on the card">All of the card's text…</button>
        </div>
        <h3>Art</h3>
        <ArtSection />
        {#if card.side}
          <h3>Set</h3>
          <SetFields />
        {/if}
        {#each card.warnings as warning}<p class="warning">{warning}</p>{/each}
      </div>
    {/if}
  </aside>
{/if}

{#if card.showText}<CardTextDialog />{/if}
{#if card.showCustom}<CustomCard />{/if}
{#if card.showProxy}<ProxyDialog />{/if}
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
  .links { display: flex; flex-direction: column; align-items: flex-start; }
  .scroll { flex: 1; min-width: 0; overflow: auto; display: flex; flex-direction: column; gap: 8px; padding: 10px; }
  h3:not(:first-child) { margin-top: 8px; }
  h3 { margin: 0; font-size: 11px; text-transform: uppercase; letter-spacing: 0.08em; color: var(--text-label); }
</style>
