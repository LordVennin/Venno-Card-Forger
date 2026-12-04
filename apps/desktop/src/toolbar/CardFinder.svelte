<script lang="ts">
  import Popover from "../ui/Popover.svelte";
  import { card, fileName } from "../state/card.svelte";
  import { ed } from "../state/editor.svelte";
  import CardSearch from "../card/CardSearch.svelte";
  import TemplateChoice from "../card/TemplateChoice.svelte";

  // In the middle of the top bar: the card that is open, which finds another (or writes one), and
  // the template it is built on, with its look and shadows.
  const title = $derived(card.side?.name || (card.filePath ? fileName(card.filePath) : "") || (ed.nothingOpen ? "" : "Untitled"));
  const template = $derived(card.templates.find((t) => t.folder === card.folder)?.name ?? "");
</script>

<div class="finder">
  <Popover label={title ? `${title} ▾` : "Find a card ▾"} quiet title="Find a card by name, choose its printing, or write one from nothing (Ctrl+F)">
    {#snippet children(close)}
      <div class="panel search">
        <CardSearch />
        {#if card.raw}
          <button class="quiet" onclick={() => (close(), (card.showText = true))} title="All of the card's text in one place, for what is not typed on the card">All of the card's text…</button>
        {/if}
      </div>
    {/snippet}
  </Popover>
  <Popover label={template ? `${template} ▾` : "Template ▾"} quiet title="The template the card is built on, its look, and its text shadows">
    {#snippet children()}
      <div class="panel"><TemplateChoice /></div>
    {/snippet}
  </Popover>
</div>

<style>
  .finder { flex: 1; min-width: 0; display: flex; justify-content: center; gap: 2px; }
  .finder :global(> button:first-of-type) { font-weight: 600; color: var(--text); }
  .finder :global(> button) { max-width: 40%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .panel { display: flex; flex-direction: column; gap: 8px; width: 300px; font-size: 13px; }
  .search { width: min(520px, 80vw); }
</style>
