<script lang="ts">
  import { card } from "../state/card.svelte";
  import { build, openTemplate } from "../state/card-panel.svelte";
  import { ed } from "../state/editor.svelte";
</script>

<!-- The template the card is built on, its look, and whether its text casts shadows. -->
<div class="row">
  <select class="grow" bind:value={card.folder} onchange={openTemplate} disabled={ed.busy || !card.templates.length} title="The template the card is built on">
    <option value="" disabled>{card.templates.length ? "Choose a template" : "No templates yet"}</option>
    {#each card.templates as t}
      <option value={t.folder} disabled={!t.buildable}>{t.name}{t.buildable ? "" : " (no card layers found)"}</option>
    {/each}
  </select>
</div>
{#if card.importing}
  {@const importing = card.importing}
  <p class="note">
    {importing.count > 1 ? `${importing.index + 1} of ${importing.count}: ` : ""}{importing.file}:
    {importing.phase === "reading" ? `reading, ${importing.percent}%` : importing.phase === "converting" ? `converting, ${importing.percent}%` : "writing…"}
  </p>
  <progress max="100" value={importing.phase === "finishing" ? 100 : importing.percent}></progress>
{/if}
{#if !card.fontCount}<p class="note">No card fonts yet, so card text cannot be drawn. They download by themselves when the internet is there; or install them in Settings at the top right.</p>{/if}
{#if card.styles.length > 1 || card.raw}
  <div class="form">
    {#if card.styles.length > 1}
      <label for="card-look" title="Some templates hold several looks, such as the normal frame's full-art and Stargazing versions.">Look</label>
      <select id="card-look" bind:value={card.look} onchange={() => card.raw && build()}>
        <option value="">{card.styles[0]}</option>
        {#each card.styles.slice(1) as name (name)}<option value={name}>{name}</option>{/each}
      </select>
    {/if}
    {#if card.raw}
      <label for="card-shadows" title="The normal frames leave text shadows off and the borderless one turns them on, as Proxyshop does. Choose here to have them your way.">Shadows</label>
      <select id="card-shadows" bind:value={card.shadows} onchange={() => build()} title="Whether the card's text casts a shadow">
        <option value="template">As the template has them</option>
        <option value="on">On</option>
        <option value="off">Off</option>
      </select>
    {/if}
  </div>
{/if}

<style>
  progress { width: 100%; }
</style>
