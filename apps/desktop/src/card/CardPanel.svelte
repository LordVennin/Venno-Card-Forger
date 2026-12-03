<script lang="ts">
  import { tick } from "svelte";
  import Section from "../ui/Section.svelte";
  import { card, fileName } from "../state/card.svelte";
  import { downloaded, openDocument, saveDocument, startCardPanel } from "../state/card-panel.svelte";
  import { exportPng } from "../state/document";
  import { ed } from "../state/editor.svelte";
  import { panels } from "../state/panels.svelte";
  import ArtSection from "./ArtSection.svelte";
  import CardForm from "./CardForm.svelte";
  import CardSearch from "./CardSearch.svelte";
  import CreditLines from "./CreditLines.svelte";
  import SetFields from "./SetFields.svelte";
  import SettingsDialog from "./SettingsDialog.svelte";
  import TemplateChoice from "./TemplateChoice.svelte";
  import TemplateDownloads from "./TemplateDownloads.svelte";

  // The card panel: choose a template, find a card (or write one), give it art, and the card is
  // built on the canvas and rebuilt as its fields change. Its parts fold away under their headings.
  // What it does is in `state/card-panel.svelte.ts`.

  startCardPanel();

  // What each part shows when folded.
  const templateName = $derived(card.templates.find((t) => t.folder === card.folder)?.name ?? "");
  const credits = $derived([String(card.raw?.set ?? "").toUpperCase(), card.raw?.artist ?? ""].filter(Boolean).join(" · "));

  let panel = $state<HTMLElement>();
  // A field the canvas asked for (a double-click on the card's text) gets the cursor; its part of
  // the panel is opened first if it was folded.
  $effect(() => {
    const want = ed.focusField;
    if (!want) return;
    ed.focusField = null;
    void (async () => {
      const section = want.startsWith("line:") ? "credits" : "card";
      if (panels.folded[section]) {
        panels.fold(section, false);
        await tick();
      }
      const field = panel?.querySelector<HTMLInputElement | HTMLTextAreaElement>(`[data-field="${want}"]`);
      // A window without the keyboard's attention does not scroll to what takes the focus; this does.
      field?.scrollIntoView({ block: "center" });
      field?.focus();
      field?.select();
    })();
  });
</script>

<aside class="card" bind:this={panel}>
  <div class="file">
    <button onclick={() => openDocument()} disabled={ed.busy} title="Open a saved card (.cardsmith)">Open…</button>
    <button onclick={saveDocument} disabled={ed.busy} title="Save the card with its layers, to carry on with later">Save…</button>
    <button onclick={exportPng} disabled={ed.busy || ed.nothingOpen} title="Save the card as a PNG picture at its full size">Export PNG…</button>
    {#if card.filePath}<span class="path name" title={card.filePath}>{fileName(card.filePath)}</span>{/if}
  </div>
  {#if card.filePath && !card.raw && !card.folder}
    <p class="note opened">This file opened as plain layers: move, restyle, paint and export as before. Its card form is not available, because its template is not in the templates folder or it was not built as a card here.</p>
  {/if}
  <Section id="template" title="Template" summary={templateName}><TemplateChoice /></Section>
  <Section id="card" title="Card" summary={card.side?.name ?? ""}>
    <CardSearch />
    <CardForm />
  </Section>
  {#if card.raw && card.side}
    <Section id="credits" title="Set & credits" summary={credits}>
      <CreditLines />
      <SetFields />
    </Section>
  {/if}
  <Section id="art" title="Art & fill" summary={card.artPath ? fileName(card.artPath) : ""}><ArtSection /></Section>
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
    background: var(--bg-panel);
    border-right: 1px solid var(--edge);
    font-size: 13px;
    display: flex;
    flex-direction: column;
  }
  .file { display: flex; flex-wrap: wrap; align-items: center; gap: 6px; padding: 8px 10px; border-bottom: 1px solid var(--edge); }
  /* The open file's name, on a line of its own under the buttons. */
  .name { flex-basis: 100%; font-size: 12px; }
  .opened { padding: 6px 10px; border-bottom: 1px solid var(--edge); }
  .warning { padding: 6px 10px; }
</style>
