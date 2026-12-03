<script lang="ts">
  import { card } from "../state/card.svelte";
  import { blank, find, pickPrinting, typed } from "../state/card-panel.svelte";
</script>

<!-- Finding a card by name, and choosing its printing; or starting one from nothing. -->
<h2>Card</h2>
<div class="row">
  <input class="grow" list="card-names" placeholder="Card name" bind:value={card.search} oninput={typed} onkeydown={(e) => e.key === "Enter" && find()} />
  <datalist id="card-names">{#each card.names as name}<option value={name}></option>{/each}</datalist>
  <button onclick={() => find()} disabled={!card.search.trim()}>Find</button>
</div>
{#if card.prints.length > 1}
  <select bind:value={card.printing} onchange={pickPrinting} title="Which printing">
    {#each card.prints as p}
      <option value="{p.set}/{p.number}">{p.setName} · {p.set.toUpperCase()} {p.number} · {p.year} · {p.artist}</option>
    {/each}
  </select>
{/if}
{#if card.prints.some((p) => p.thumbnail)}
  <div class="prints" title="Printings, newest first">
    {#each card.prints as p}
      {#if p.thumbnail}
        <button class:chosen={card.printing === `${p.set}/${p.number}`} onclick={() => ((card.printing = `${p.set}/${p.number}`), pickPrinting())} title="{p.setName} · {p.set.toUpperCase()} {p.number} · {p.year} · {p.artist}">
          <img src={p.thumbnail} alt="{p.setName} {p.number}" loading="lazy" />
        </button>
      {/if}
    {/each}
  </div>
{/if}
<button class="quiet" onclick={blank}>…or write a card from nothing</button>

<style>
  h2 { font-size: 12px; text-transform: uppercase; letter-spacing: 0.08em; color: #9a9ca3; margin: 8px 0 0; }
  .row { display: flex; flex-wrap: wrap; gap: 6px; align-items: center; }
  select { appearance: none; -webkit-appearance: none; max-width: 100%; text-overflow: ellipsis; }
  .grow { flex: 1; min-width: 0; }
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
  .quiet { background: none; border: none; color: #8ea1e1; text-align: left; padding: 0; }
  .prints { display: flex; gap: 4px; overflow-x: auto; padding-bottom: 4px; }
  .prints button { padding: 0; border: 2px solid transparent; border-radius: 5px; background: none; flex: none; }
  .prints button.chosen { border-color: #5865f2; }
  .prints img { display: block; height: 96px; border-radius: 4px; }
</style>
