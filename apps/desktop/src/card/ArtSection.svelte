<script lang="ts">
  import { card, fileName, TIER_NAMES } from "../state/card.svelte";
  import { build, chooseArt, tierChanged, variation } from "../state/card-panel.svelte";
  import { lamaReady } from "../state/models.svelte";
  import LamaDownload from "../ui/LamaDownload.svelte";
</script>

<!-- The card's art, and how the space around it is filled. -->
<div class="row">
  <button onclick={chooseArt} disabled={!card.folder}>Choose art…</button>
  <span class="path grow" title={card.artPath}>{card.artPath ? fileName(card.artPath) : "none"}</span>
</div>
<div class="form">
  <label for="card-fill">Fill around</label>
  <div class="row nowrap">
    <select id="card-fill" class="grow" bind:value={card.tier} onchange={tierChanged} title="How the space the art leaves is filled">
      <option value="auto">Automatic</option>
      {#each card.tiers as t}
        <option value={t.id} title={t.reason ?? ""}>{TIER_NAMES[t.id]}{t.ok ? "" : " (not installed)"}</option>
      {/each}
      <option value="none">No fill</option>
    </select>
    <button onclick={variation} disabled={!card.raw || card.tier === "none" || !!card.filling} title="Make the fill again, differently">Another</button>
  </div>
  {#if card.tier === "sd"}
    <label for="card-prompt">Prompt</label>
    <input id="card-prompt" placeholder="what should be there (optional)" bind:value={card.prompt} onchange={() => build(true)} />
  {/if}
</div>
{#if card.tier === "lama" && card.tiers.length && !lamaReady()}
  <!-- Chosen but not here yet: offered, and once downloaded the fill is made with it. -->
  <LamaDownload ready={() => card.raw && build(true)} />
{/if}
{#if card.filling}<p class="note">{card.filling}</p>{/if}

<style>
  .nowrap { flex-wrap: nowrap; }
</style>
