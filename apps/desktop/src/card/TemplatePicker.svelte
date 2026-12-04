<script lang="ts">
  import { card } from "../state/card.svelte";

  // A choice of template from the library, Cardsmith's own first, for a card about to be made.
  let { value = $bindable(), id }: { value: string; id?: string } = $props();
  const own = $derived(card.templates.filter((t) => t.folder.startsWith("cardsmith-")));
  const others = $derived(card.templates.filter((t) => !t.folder.startsWith("cardsmith-")));
</script>

<select {id} bind:value title="The template the card is built on">
  {#if !card.templates.length}<option value="">No templates yet</option>{/if}
  {#if own.length}
    <optgroup label="Built in">{#each own as t}<option value={t.folder}>{t.name.replace(/^Cardsmith /, "")}</option>{/each}</optgroup>
  {/if}
  {#if others.length}
    <optgroup label="Your templates">{#each others as t}<option value={t.folder} disabled={!t.buildable}>{t.name}{t.buildable ? "" : " (no card layers found)"}</option>{/each}</optgroup>
  {/if}
</select>
