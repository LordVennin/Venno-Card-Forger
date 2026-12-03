<script lang="ts">
  import { card, fileName, TIER_NAMES } from "../state/card.svelte";
  import { build, chooseArt, tierChanged, variation } from "../state/card-panel.svelte";
</script>

<!-- The card's art, and how the space around it is filled. -->
<h2>Art</h2>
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
  h2 { font-size: 12px; text-transform: uppercase; letter-spacing: 0.08em; color: #9a9ca3; margin: 8px 0 0; }
  .row { display: flex; flex-wrap: wrap; gap: 6px; align-items: center; }
  select { appearance: none; -webkit-appearance: none; max-width: 100%; text-overflow: ellipsis; }
  .path { color: #9a9ca3; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  label { display: flex; align-items: center; gap: 6px; color: #b5b7bd; }
  label.tall { flex-direction: column; align-items: stretch; gap: 2px; }
  label > input, label > select { flex: 1; min-width: 0; }
  input, select {
    background: #1e1f22;
    color: #e6e6e6;
    border: 1px solid #50545c;
    border-radius: 4px;
    padding: 4px 6px;
    font: inherit;
  }
  button { background: #3a3d43; color: inherit; border: 1px solid #50545c; border-radius: 4px; padding: 4px 10px; font: inherit; white-space: nowrap; }
  button:disabled { opacity: 0.4; }
</style>
