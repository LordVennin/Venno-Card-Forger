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
  label > select { flex: 1; }
</style>
