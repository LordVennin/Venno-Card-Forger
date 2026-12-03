<script lang="ts">
  import { symbolColor } from "../lib/symbols";
  import { card } from "../state/card.svelte";
  import { edit, editPt, setChanged, symbolsTyped, togglePalette } from "../state/card-panel.svelte";
  import SymbolPalette from "./SymbolPalette.svelte";

  // The card's own text, as the card shows it. Typing "{" in the cost or the rules opens the symbol palette.
  let costBox = $state<HTMLInputElement>();
  let rulesBox = $state<HTMLTextAreaElement>();

  // What was typed for power and toughness is kept as typed until another card or face is shown.
  $effect(() => {
    void card.side;
    card.ptTyped = null;
  });
</script>

{#if card.raw && card.side}
  {@const side = card.side}
  <div class="form">
    <label for="card-name">Name</label>
    <input id="card-name" data-field="name" value={side.name ?? ""} oninput={(e) => edit("name", e.currentTarget.value)} />
    <label for="card-cost" title={"Type { for the symbols"}>Mana cost</label>
    <div class="with-chip">
      <input id="card-cost" bind:this={costBox} data-field="mana_cost" value={side.mana_cost ?? ""} placeholder={"{1}{G}"} oninput={(e) => (edit("mana_cost", e.currentTarget.value), symbolsTyped("mana_cost", e.currentTarget))} />
      <button class="chip" onclick={() => togglePalette("mana_cost", costBox ?? null)} title="Symbols">{"{ }"}</button>
    </div>
    {#if card.palette?.field === "mana_cost"}<div class="wide"><SymbolPalette /></div>{/if}
    <label for="card-type">Type</label>
    <input id="card-type" data-field="type_line" value={side.type_line ?? ""} oninput={(e) => edit("type_line", e.currentTarget.value)} onchange={setChanged} />
    <label for="card-rules" class="top" title={"Type { for the symbols"}>Rules</label>
    <div class="with-chip top">
      <textarea id="card-rules" bind:this={rulesBox} rows="5" data-field="oracle_text" value={side.oracle_text ?? ""} oninput={(e) => (edit("oracle_text", e.currentTarget.value), symbolsTyped("oracle_text", e.currentTarget))}></textarea>
      <button class="chip" onclick={() => togglePalette("oracle_text", rulesBox ?? null)} title="Symbols">{"{ }"}</button>
    </div>
    {#if card.palette?.field === "oracle_text"}<div class="wide"><SymbolPalette /></div>{/if}
    {#if /\{[^{}\s]+\}/.test(side.oracle_text ?? "")}
      <div class="chips wide" title="The rules text with its symbols">
        {#each String(side.oracle_text).split(/(\{[^{}\s]+\})/) as part}
          {#if /^\{[^{}\s]+\}$/.test(part)}<span class="sym" style:background={symbolColor(part)}>{part.slice(1, -1)}</span>{:else}{part}{/if}
        {/each}
      </div>
    {/if}
    <label for="card-flavor" class="top">Flavor</label>
    <textarea id="card-flavor" rows="3" value={side.flavor_text ?? ""} oninput={(e) => edit("flavor_text", e.currentTarget.value)}></textarea>
    <label for="card-pt" title="As it shows on the card, e.g. 2/3 or */1+*">P / T</label>
    <input id="card-pt" class="short" data-field="pt" title="Power and toughness, as they show on the card, e.g. 2/3 or */1+*" value={card.ptTyped ?? (side.power || side.toughness ? `${side.power ?? ""}/${side.toughness ?? ""}` : "")} oninput={(e) => editPt(e.currentTarget.value)} />
  </div>
{/if}

<style>
  .with-chip { display: flex; gap: 6px; align-items: center; min-width: 0; }
  .with-chip.top { align-items: start; }
  .with-chip > input, .with-chip > textarea { flex: 1; }
  .short { width: 5em; }
  .chips { white-space: pre-wrap; color: var(--text-soft); font-size: 12px; line-height: 1.7; padding-left: 82px; }
  .chips .sym { display: inline-flex; align-items: center; justify-content: center; vertical-align: middle; }
  .chip { padding: 0 6px; font-size: 11px; color: var(--text-label); }
  .sym { min-width: 24px; height: 24px; padding: 0 4px; border-radius: 12px; border: 1px solid #111; color: #111; font-size: 11px; font-weight: 600; }
</style>
