<script lang="ts">
  import { card } from "../state/card.svelte";
  import { openTemplate } from "../state/card-panel.svelte";
  import { ed } from "../state/editor.svelte";
</script>

<!-- The template the card is built on. -->
<h2 class="heading">Template</h2>
<select bind:value={card.folder} onchange={openTemplate} disabled={ed.busy || !card.templates.length}>
  <option value="" disabled>{card.templates.length ? "Choose a template" : "No templates yet"}</option>
  {#each card.templates as t}
    <option value={t.folder} disabled={!t.buildable}>{t.name}{t.buildable ? "" : " (no card layers found)"}</option>
  {/each}
</select>
