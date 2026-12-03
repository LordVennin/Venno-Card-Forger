<script lang="ts">
  import { card } from "../state/card.svelte";
  import { edit, editPt, setChanged } from "../state/card-panel.svelte";

  // The card's own text, as the card shows it. Symbols are typed as Scryfall writes them, in
  // braces: {G}, {2}{U}, {T}, {W/U}.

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
    <label for="card-cost">Mana cost</label>
    <input id="card-cost" data-field="mana_cost" value={side.mana_cost ?? ""} placeholder={"{1}{G}"} title={"Symbols in braces, e.g. {2}{U}{U} or {W/U}"} oninput={(e) => edit("mana_cost", e.currentTarget.value)} />
    <label for="card-type">Type</label>
    <input id="card-type" data-field="type_line" value={side.type_line ?? ""} placeholder="Creature — Elf Druid" oninput={(e) => edit("type_line", e.currentTarget.value)} onchange={setChanged} />
    <label for="card-rules" class="top">Rules</label>
    <textarea id="card-rules" rows="5" data-field="oracle_text" value={side.oracle_text ?? ""} placeholder={"{T}: Add {G}."} title={"Symbols in braces, e.g. {T}, {G}, {2}{R}"} oninput={(e) => edit("oracle_text", e.currentTarget.value)}></textarea>
    <label for="card-flavor" class="top">Flavor</label>
    <textarea id="card-flavor" rows="3" value={side.flavor_text ?? ""} oninput={(e) => edit("flavor_text", e.currentTarget.value)}></textarea>
    <label for="card-pt" title="As it shows on the card, e.g. 2/3 or */1+*">P / T</label>
    <input id="card-pt" class="short" data-field="pt" placeholder="2/3" title="Power and toughness, as they show on the card, e.g. 2/3 or */1+*" value={card.ptTyped ?? (side.power || side.toughness ? `${side.power ?? ""}/${side.toughness ?? ""}` : "")} oninput={(e) => editPt(e.currentTarget.value)} />
  </div>
{/if}

<style>
  .short { width: 5em; }
</style>
