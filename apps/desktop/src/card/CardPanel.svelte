<script lang="ts">
  import { card } from "../state/card.svelte";
  import { downloaded, startCardPanel } from "../state/card-panel.svelte";
  import { ed } from "../state/editor.svelte";
  import ArtSection from "./ArtSection.svelte";
  import CardForm from "./CardForm.svelte";
  import CardSearch from "./CardSearch.svelte";
  import FileSection from "./FileSection.svelte";
  import LookOptions from "./LookOptions.svelte";
  import SettingsDialog from "./SettingsDialog.svelte";
  import TemplateChoice from "./TemplateChoice.svelte";
  import TemplateDownloads from "./TemplateDownloads.svelte";
  import TemplatesSection from "./TemplatesSection.svelte";

  // The card panel: choose a template, find a card (or write one), give it art, and the card is
  // built on the canvas and rebuilt as its fields change. What it does is in `state/card-panel.svelte.ts`.

  startCardPanel();

  let panel = $state<HTMLElement>();
  // A field the canvas asked for (a double-click on the card's text) gets the cursor.
  $effect(() => {
    if (!ed.focusField) return;
    const field = panel?.querySelector<HTMLInputElement | HTMLTextAreaElement>(`[data-field="${ed.focusField}"]`);
    ed.focusField = null;
    // A window without the keyboard's attention does not scroll to what takes the focus; this does.
    field?.scrollIntoView({ block: "center" });
    field?.focus();
    field?.select();
  });
</script>

<aside class="card" bind:this={panel}>
  <FileSection />
  <TemplatesSection />
  <TemplateChoice />
  <CardSearch />
  <CardForm />
  <LookOptions />
  <ArtSection />
  {#each card.warnings as warning}<p class="warning">{warning}</p>{/each}
</aside>

{#if card.showDownloads}
  <TemplateDownloads start={card.downloadNow} say={(text) => (ed.status = text)} close={() => ((card.showDownloads = false), (card.downloadNow = undefined))} imported={downloaded} />
{/if}

{#if card.showSettings}<SettingsDialog />{/if}

<style>
  .card {
    grid-area: card;
    overflow: auto;
    background: #26282c;
    border-right: 1px solid #111;
    padding: 8px 10px;
    font-size: 13px;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .warning { color: #f0b232; margin: 0; }
</style>
