<script lang="ts">
  import Popover from "../ui/Popover.svelte";
  import { card, fileName } from "../state/card.svelte";
  import { ed } from "../state/editor.svelte";
  import TemplateChoice from "../card/TemplateChoice.svelte";

  // In the middle of the top bar: the card that is open, and the template it is built on, with its
  // look and shadows. (Cards are found in the card panel on the left.)
  const title = $derived(card.side?.name || (card.filePath ? fileName(card.filePath) : "") || (ed.nothingOpen ? "" : "Untitled"));
  const template = $derived(card.templates.find((t) => t.folder === card.folder)?.name ?? "");
</script>

<div class="finder">
  {#if title}<b class="title" title={card.filePath || undefined}>{title}</b>{/if}
  <Popover label={template ? `${template} ▾` : "Template ▾"} quiet title="The template the card is built on, its look, and its text shadows">
    {#snippet children()}
      <div class="panel"><TemplateChoice /></div>
    {/snippet}
  </Popover>
</div>

<style>
  .finder { flex: 1; min-width: 0; display: flex; justify-content: center; gap: 2px; }
  .finder { align-items: center; gap: 8px; }
  .title { font-weight: 600; max-width: 40%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .finder :global(> button) { max-width: 40%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .panel { display: flex; flex-direction: column; gap: 8px; width: 300px; font-size: 13px; }
</style>
