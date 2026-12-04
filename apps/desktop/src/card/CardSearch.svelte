<script lang="ts">
  import { card } from "../state/card.svelte";
  import { blank, find, pickPrinting, typed } from "../state/card-panel.svelte";
</script>

<!-- Finding a card by name, and choosing its printing; or starting one from nothing. -->
<div class="row">
  <input id="card-search" class="grow" list="card-names" placeholder="Find a card by name (Ctrl+F)" bind:value={card.search} oninput={typed} onkeydown={(e) => e.key === "Enter" && find()} />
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
<button class="quiet" onclick={() => (blank(), (card.showCustom = true))} title="File › Custom card…: write every part of a card, with buttons for symbols and types">…or write a card from nothing</button>

<style>
  .prints { display: flex; gap: 4px; overflow-x: auto; padding-bottom: 4px; }
  .prints button { padding: 0; border: 2px solid transparent; border-radius: 5px; background: none; flex: none; }
  .prints button.chosen { border-color: var(--accent); }
  .prints img { display: block; height: 96px; border-radius: var(--radius); }
</style>
