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
  import SymbolBrowser from "./SymbolBrowser.svelte";
  import BatchDialog from "./BatchDialog.svelte";
  import BatchBar from "./BatchBar.svelte";
  import TemplateDownloads from "./TemplateDownloads.svelte";

  // The card's side of the window, there only while a card is being worked on: its template (and
  // look and shadows), another card or printing, its art and fill, its set, rarity and symbol, and
  // what the build warns of. Cards are started from File › Create a proxy… and Custom card…; their
  // text is typed on the card itself.
  // What it all does is in `state/card-panel.svelte.ts`.

  startCardPanel();
  // The build's warnings, in a tab at the foot of the pane, folded until asked for.
  let notesOpen = $state(false);
  // A field the canvas asked for (text that is not typed on the card) is in the card's text dialog.
  $effect(() => {
    if (ed.focusField) card.showText = true;
  });
</script>

{#if card.raw}
  <aside class="card" class:closed={!panels.cardOpen} aria-label="Card">
    <FolderTab label="Card" keys="C" side="left" open={panels.cardOpen} ontoggle={() => panels.toggleCard()} />
    {#if panels.cardOpen}
      <div class="pane">
      <div class="scroll">
        <h3>Template</h3>
        <TemplateChoice />
        <h3>Card</h3>
        <CardSearch />
        <button class="edit" onclick={() => (card.raw?.custom ? (card.showCustom = true) : (card.showText = true))} title="All of the card's text in one place (most of it can also be typed straight on the card)">Edit text…</button>
        <h3>Art</h3>
        <ArtSection />
        {#if card.side}
          <h3>Set</h3>
          <SetFields />
        {/if}
      </div>
      {#if card.warnings.length}
        <div class="notes" class:open={notesOpen}>
          <button class="notes-tab" aria-expanded={notesOpen} onclick={() => (notesOpen = !notesOpen)} title={notesOpen ? "Hide the warnings" : "What the last build warned of"}>
            <span class="mark" aria-hidden="true">!</span>
            {card.warnings.length} {card.warnings.length === 1 ? "warning" : "warnings"}
            <span class="chevron" aria-hidden="true">{notesOpen ? "▾" : "▴"}</span>
          </button>
          {#if notesOpen}
            <ul class="notes-list">{#each card.warnings as warning}<li>{warning}</li>{/each}</ul>
          {/if}
        </div>
      {/if}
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
{#if card.showSymbols}<SymbolBrowser />{/if}
{#if card.showBatch}<BatchDialog />{/if}
<BatchBar />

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
  .edit { align-self: flex-start; }
  .pane { flex: 1; min-width: 0; display: flex; flex-direction: column; }
  /* Short of room, the pane scrolls; nothing in it is squeezed. */
  .scroll > :global(*) { flex-shrink: 0; }
  .scroll { flex: 1; min-height: 0; min-width: 0; overflow: auto; display: flex; flex-direction: column; gap: 8px; padding: 10px; }
  .notes { flex: none; border-top: 1px solid var(--edge); box-shadow: inset 0 1px 0 var(--hi); background: var(--bg-panel); }
  .notes-tab { display: flex; align-items: center; gap: 6px; width: 100%; padding: 5px 10px; border: none; border-radius: 0; background: var(--grad-head); box-shadow: none; font-size: 12px; color: var(--text-dim); text-align: left; }
  .notes-tab:hover:not(:disabled) { background: var(--grad-control-hover); color: var(--text); }
  .mark { display: inline-flex; align-items: center; justify-content: center; width: 15px; height: 15px; border-radius: 50%; background: var(--warning); color: #1a1a1a; font-size: 10px; font-weight: 800; flex: none; }
  .chevron { margin-left: auto; font-size: 10px; }
  .notes-list { margin: 0; padding: 6px 10px 10px 26px; max-height: 40vh; overflow: auto; display: flex; flex-direction: column; gap: 5px; font-size: 12px; color: var(--text-dim); }
  h3:not(:first-child) { margin-top: 8px; }
  h3 { margin: 0; font-size: 11px; text-transform: uppercase; letter-spacing: 0.08em; color: var(--text-label); }
</style>
