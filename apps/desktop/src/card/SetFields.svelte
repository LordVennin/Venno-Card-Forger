<script lang="ts">
  import { card, RARITIES } from "../state/card.svelte";
  import { edit, linesAfresh, ownSymbolChosen, setChanged, setPicked, setsSymbolAgain } from "../state/card-panel.svelte";
</script>

<!-- The card's set (by name), rarity and set symbol, or a symbol of the user's own. -->
<div class="form">
  <label for="card-set" title="Type part of a set's name">Set</label>
  <input id="card-set" list="set-names" placeholder={card.currentSet?.name ?? "Set name"} bind:value={card.setName} onchange={setPicked} title="Type part of a set's name" />
  <datalist id="set-names">{#each card.setChoices as s}<option value={s.name}>{s.code.toUpperCase()} · {s.released.slice(0, 4)}</option>{/each}</datalist>
  <label for="card-rarity">Rarity</label>
  <select id="card-rarity" value={card.raw?.rarity ?? "common"} onchange={(e) => (linesAfresh(), edit("rarity", e.currentTarget.value, "card"), setChanged())}>
    {#each RARITIES as r}<option value={r}>{r}</option>{/each}
  </select>
  <span class="label">Symbol</span>
  <div class="row">
    {#if card.extras.symbolSvg}
      <img class="symbol" alt="The set symbol" src={"data:image/svg+xml;utf8," + encodeURIComponent(card.extras.symbolSvg)} />
    {/if}
    <span class="path grow">{card.ownSymbol ? "Your own symbol" : card.currentSet ? `${card.currentSet.name}, ${card.currentSet.released.slice(0, 4)}` : card.extras.symbolSvg ? "Set symbol" : "No set symbol"}</span>
  </div>
  <span></span>
  <div class="row">
    <button class="small" onclick={() => (card.showSymbols = true)} title="Every set's symbol, to choose one for the card">Browse…</button>
    <label class="file">Use an SVG… <input type="file" accept=".svg,image/svg+xml" onchange={ownSymbolChosen} /></label>
    {#if card.ownSymbol}<button class="quiet" onclick={setsSymbolAgain}>Use the set's</button>{/if}
  </div>
</div>

<style>
  .label { text-align: right; font-size: 12px; color: var(--text-label); }
  .symbol { width: 26px; height: 26px; object-fit: contain; background: #d8d8d8; border-radius: var(--radius); padding: 2px; }
  label.file { cursor: pointer; color: var(--link); font-size: 12px; }
  label.file input { display: none; }
</style>
