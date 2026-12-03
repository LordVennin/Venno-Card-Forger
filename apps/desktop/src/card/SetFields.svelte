<script lang="ts">
  import { card, RARITIES } from "../state/card.svelte";
  import { edit, linesAfresh, ownSymbolChosen, setChanged, setPicked, setsSymbolAgain } from "../state/card-panel.svelte";
</script>

<!-- The card's set (by name), rarity and set symbol, or a symbol of the user's own. -->
<label title="Type part of a set's name"
  >Set
  <input list="set-names" placeholder={card.currentSet?.name ?? "Set name"} bind:value={card.setName} onchange={setPicked} />
  <datalist id="set-names">{#each card.setChoices as s}<option value={s.name}>{s.code.toUpperCase()} · {s.released.slice(0, 4)}</option>{/each}</datalist>
</label>
<div class="row">
  <label
    >Rarity
    <select value={card.raw?.rarity ?? "common"} onchange={(e) => (linesAfresh(), edit("rarity", e.currentTarget.value, "card"), setChanged())}>
      {#each RARITIES as r}<option value={r}>{r}</option>{/each}
    </select>
  </label>
</div>
<div class="row">
  {#if card.extras.symbolSvg}
    <img class="symbol" alt="The set symbol" src={"data:image/svg+xml;utf8," + encodeURIComponent(card.extras.symbolSvg)} />
  {/if}
  <span class="path">{card.ownSymbol ? "Your own symbol" : card.currentSet ? `${card.currentSet.name}, ${card.currentSet.released.slice(0, 4)}` : card.extras.symbolSvg ? "Set symbol" : "No set symbol"}</span>
  <label class="file quiet">Use an SVG… <input type="file" accept=".svg,image/svg+xml" onchange={ownSymbolChosen} /></label>
  {#if card.ownSymbol}<button class="quiet" onclick={setsSymbolAgain}>Use the set's</button>{/if}
</div>

<style>
  .row { display: flex; flex-wrap: wrap; gap: 6px; align-items: center; }
  select { appearance: none; -webkit-appearance: none; max-width: 100%; text-overflow: ellipsis; }
  .path { color: #9a9ca3; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  label { display: flex; align-items: center; gap: 6px; color: #b5b7bd; }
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
  .quiet { background: none; border: none; color: #8ea1e1; text-align: left; padding: 0; }
  .symbol { width: 26px; height: 26px; object-fit: contain; background: #d8d8d8; border-radius: 4px; padding: 2px; }
  label.file { cursor: pointer; }
  label.file input { display: none; }
</style>
