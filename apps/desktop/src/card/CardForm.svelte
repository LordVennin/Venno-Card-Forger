<script lang="ts">
  import { symbolColor } from "../lib/symbols";
  import { card } from "../state/card.svelte";
  import { edit, editPt, setChanged, symbolsTyped, togglePalette } from "../state/card-panel.svelte";
  import CreditLines from "./CreditLines.svelte";
  import SetFields from "./SetFields.svelte";
  import SymbolPalette from "./SymbolPalette.svelte";

  // The card's own text, as the card shows it. Typing "{" in the cost or the rules opens the symbol palette.

  // What was typed for power and toughness is kept as typed until another card or face is shown.
  $effect(() => {
    void card.side;
    card.ptTyped = null;
  });
</script>

{#if card.raw && card.side}
  {@const side = card.side}
  <label>Name <input data-field="name" value={side.name ?? ""} oninput={(e) => edit("name", e.currentTarget.value)} /></label>
  <label title={"Type { for the symbols"}
    >Mana cost
    <input data-field="mana_cost" value={side.mana_cost ?? ""} placeholder={"{1}{G}"} oninput={(e) => (edit("mana_cost", e.currentTarget.value), symbolsTyped("mana_cost", e.currentTarget))} />
    <button class="chip" onclick={(e) => togglePalette("mana_cost", e.currentTarget.previousElementSibling as HTMLInputElement)} title="Symbols">{"{ }"}</button>
  </label>
  {#if card.palette?.field === "mana_cost"}<SymbolPalette />{/if}
  <label>Type <input data-field="type_line" value={side.type_line ?? ""} oninput={(e) => edit("type_line", e.currentTarget.value)} onchange={setChanged} /></label>
  <label class="tall" title={"Type { for the symbols"}
    ><span class="row">Rules <button class="chip" onclick={(e) => togglePalette("oracle_text", e.currentTarget.closest("label")!.querySelector("textarea"))} title="Symbols">{"{ }"}</button></span>
    <textarea rows="5" data-field="oracle_text" value={side.oracle_text ?? ""} oninput={(e) => (edit("oracle_text", e.currentTarget.value), symbolsTyped("oracle_text", e.currentTarget))}></textarea>
  </label>
  {#if card.palette?.field === "oracle_text"}<SymbolPalette />{/if}
  {#if /\{[^{}\s]+\}/.test(side.oracle_text ?? "")}
    <div class="chips" title="The rules text with its symbols">
      {#each String(side.oracle_text).split(/(\{[^{}\s]+\})/) as part}
        {#if /^\{[^{}\s]+\}$/.test(part)}<span class="sym" style:background={symbolColor(part)}>{part.slice(1, -1)}</span>{:else}{part}{/if}
      {/each}
    </div>
  {/if}
  <label class="tall">Flavor <textarea rows="3" value={side.flavor_text ?? ""} oninput={(e) => edit("flavor_text", e.currentTarget.value)}></textarea></label>
  <label title="As it shows on the card, e.g. 2/3 or */1+*">Power / toughness <input class="short" data-field="pt" value={card.ptTyped ?? (side.power || side.toughness ? `${side.power ?? ""}/${side.toughness ?? ""}` : "")} oninput={(e) => editPt(e.currentTarget.value)} /></label>
  <CreditLines />
  <SetFields />
{/if}

<style>
  .row { display: flex; flex-wrap: wrap; gap: 6px; align-items: center; }
  label { display: flex; align-items: center; gap: 6px; color: #b5b7bd; }
  label.tall { flex-direction: column; align-items: stretch; gap: 2px; }
  label > input, label > textarea { flex: 1; min-width: 0; }
  input, textarea {
    background: #1e1f22;
    color: #e6e6e6;
    border: 1px solid #50545c;
    border-radius: 4px;
    padding: 4px 6px;
    font: inherit;
  }
  textarea { resize: vertical; }
  .short { width: 3.2em; flex: none; }
  button { background: #3a3d43; color: inherit; border: 1px solid #50545c; border-radius: 4px; padding: 4px 10px; font: inherit; white-space: nowrap; }
  .chips { white-space: pre-wrap; color: #c8c9cd; font-size: 12px; line-height: 1.7; }
  .chips .sym { display: inline-flex; align-items: center; justify-content: center; vertical-align: middle; }
  .chip { padding: 0 6px; font-size: 11px; color: #b5b7bd; }
  .sym { min-width: 24px; height: 24px; padding: 0 4px; border-radius: 12px; border: 1px solid #111; color: #111; font-size: 11px; font-weight: 600; }
</style>
