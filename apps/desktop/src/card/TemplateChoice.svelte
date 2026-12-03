<script lang="ts">
  import { card } from "../state/card.svelte";
  import { openTemplate } from "../state/card-panel.svelte";
  import { ed } from "../state/editor.svelte";
</script>

<!-- The template the card is built on. -->
<h2>Template</h2>
<select bind:value={card.folder} onchange={openTemplate} disabled={ed.busy || !card.templates.length}>
  <option value="" disabled>{card.templates.length ? "Choose a template" : "No templates yet"}</option>
  {#each card.templates as t}
    <option value={t.folder} disabled={!t.buildable}>{t.name}{t.buildable ? "" : " (no card layers found)"}</option>
  {/each}
</select>

<style>
  h2 { font-size: 12px; text-transform: uppercase; letter-spacing: 0.08em; color: #9a9ca3; margin: 8px 0 0; }
  select { appearance: none; -webkit-appearance: none; max-width: 100%; text-overflow: ellipsis; }
  select {
    background: #1e1f22;
    color: #e6e6e6;
    border: 1px solid #50545c;
    border-radius: 4px;
    padding: 4px 6px;
    font: inherit;
  }
</style>
