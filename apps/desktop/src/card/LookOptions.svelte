<script lang="ts">
  import { card } from "../state/card.svelte";
  import { build } from "../state/card-panel.svelte";
</script>

<!-- The template's looks, and whether the card's text casts a shadow. -->
{#if card.styles.length > 1}
  <label title="Some templates hold several looks, such as the normal frame's full-art and Stargazing versions.">
    Look
    <select bind:value={card.look} onchange={() => card.raw && build()}>
      <option value="">{card.styles[0]}</option>
      {#each card.styles.slice(1) as name (name)}<option value={name}>{name}</option>{/each}
    </select>
  </label>
{/if}

{#if card.raw}
  <label title="The normal frames leave text shadows off and the borderless one turns them on, as Proxyshop does. Choose here to have them your way.">
    Text shadows
    <select bind:value={card.shadows} onchange={() => build()}>
      <option value="template">As the template has them</option>
      <option value="on">On</option>
      <option value="off">Off</option>
    </select>
  </label>
{/if}

<style>
  select { appearance: none; -webkit-appearance: none; max-width: 100%; text-overflow: ellipsis; }
  label { display: flex; align-items: center; gap: 6px; color: #b5b7bd; }
  label > select { flex: 1; min-width: 0; }
  select {
    background: #1e1f22;
    color: #e6e6e6;
    border: 1px solid #50545c;
    border-radius: 4px;
    padding: 4px 6px;
    font: inherit;
  }
</style>
