<script lang="ts">
  import { card, fileName, TIER_NAMES } from "../state/card.svelte";
  import { build, chooseArt, tierChanged, variation } from "../state/card-panel.svelte";
</script>

<!-- The card's art, and how the space around it is filled. -->
<h2 class="heading">Art</h2>
<div class="row">
  <button onclick={chooseArt} disabled={!card.folder}>Choose art…</button>
  <span class="path" title={card.artPath}>{card.artPath ? fileName(card.artPath) : "none"}</span>
</div>
<label
  >Fill around it
  <select bind:value={card.tier} onchange={tierChanged}>
    <option value="auto">Automatic</option>
    {#each card.tiers as t}
      <option value={t.id} title={t.reason ?? ""}>{TIER_NAMES[t.id]}{t.ok ? "" : " (not installed)"}</option>
    {/each}
    <option value="none">No fill</option>
  </select>
</label>
{#if card.tier === "sd"}
  <label class="tall">Prompt <input placeholder="what should be there (optional)" bind:value={card.prompt} onchange={() => build(true)} /></label>
{/if}
<div class="row">
  <button onclick={variation} disabled={!card.raw || card.tier === "none" || !!card.filling} title="Make the fill again, differently">Another variation</button>
  <span class="path">{card.filling}</span>
</div>

<style>
  label.tall { flex-direction: column; align-items: stretch; gap: 2px; }
  label > input, label > select { flex: 1; }
</style>
