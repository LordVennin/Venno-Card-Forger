<script lang="ts">
  import Dialog from "../ui/Dialog.svelte";
  import { native, type Printing } from "../lib/native";
  import { card } from "../state/card.svelte";
  import { createProxy } from "../state/card-panel.svelte";
  import TemplatePicker from "./TemplatePicker.svelte";

  // File › Create a proxy…: a card by name, the set (printing) it is from, and the template it is
  // built on. Its art, fill and text are worked on afterwards, in the card panel and on the card.
  let name = $state("");
  let names = $state<string[]>([]);
  let prints = $state<Printing[]>([]);
  let printing = $state("");
  let looking = $state("");
  let folder = $state(card.folder || card.templates.find((t) => t.folder === "cardsmith-normal")?.folder || card.templates.find((t) => t.buildable)?.folder || "");
  let found = $state("");

  // Names as they are typed (not every letter: Scryfall asks apps to be sparing), and a card's
  // printings once its whole name is there.
  let waiting: ReturnType<typeof setTimeout> | undefined;
  function typed() {
    clearTimeout(waiting);
    const text = name;
    // The name just chosen: no more suggestions (they would keep the list open).
    if (found && text.trim().toLowerCase() === found.toLowerCase()) {
      names = [];
      return;
    }
    waiting = setTimeout(async () => {
      names = await native.autocomplete(text).catch(() => []);
      const exact = names.find((n) => n.toLowerCase() === text.trim().toLowerCase());
      if (exact && exact !== found) void lookUp(exact);
    }, 250);
  }

  async function lookUp(which = name.trim()) {
    if (!which) return;
    looking = `Looking up ${which}…`;
    try {
      prints = await native.printings(which);
      found = which;
      name = which;
      // A name was chosen: the suggestions close.
      names = [];
      printing = prints[0] ? `${prints[0].set}/${prints[0].number}` : "";
      looking = prints.length ? "" : "No printings found; the card is made from its newest.";
    } catch (err) {
      prints = [];
      found = which;
      looking = `Its printings could not be read (${err instanceof Error ? err.message : err}); the newest is used.`;
    }
  }

  function create() {
    card.showProxy = false;
    void createProxy(found || name.trim(), printing, folder, $state.snapshot(prints));
  }
</script>

<Dialog label="Create a proxy" width="min(560px, 94vw)" onclose={() => (card.showProxy = false)}>
  <div class="proxy">
    <h3>Create a proxy</h3>
    <div class="list">
      <label for="px-name">Card</label>
      <div class="row">
        <input id="px-name" list="px-names" placeholder="The card's name" bind:value={name} oninput={typed} onkeydown={(e) => e.key === "Enter" && lookUp()} />
        <datalist id="px-names">{#each names as n}<option value={n}></option>{/each}</datalist>
        <button onclick={() => lookUp()} disabled={!name.trim()}>Look up</button>
      </div>

      <label for="px-set">Set</label>
      <select id="px-set" bind:value={printing} disabled={!prints.length}>
        {#if !prints.length}<option value="">{found ? "The newest printing" : "Look the card up first"}</option>{/if}
        {#each prints as p}<option value="{p.set}/{p.number}">{p.setName} · {p.set.toUpperCase()} {p.number} · {p.year} · {p.artist}</option>{/each}
      </select>
      {#if prints.some((p) => p.thumbnail)}
        <span></span>
        <div class="prints">
          {#each prints as p}
            {#if p.thumbnail}
              <button class:chosen={printing === `${p.set}/${p.number}`} onclick={() => (printing = `${p.set}/${p.number}`)} title="{p.setName} · {p.set.toUpperCase()} {p.number} · {p.year}"><img src={p.thumbnail} alt="{p.setName} {p.number}" loading="lazy" /></button>
            {/if}
          {/each}
        </div>
      {/if}

      <label for="px-template">Template</label>
      <TemplatePicker id="px-template" bind:value={folder} />
    </div>
    {#if looking}<p class="note">{looking}</p>{/if}
    <div class="end">
      <button onclick={() => (card.showProxy = false)}>Cancel</button>
      <button class="primary" onclick={create} disabled={!(found || name.trim()) || !folder}>Create proxy</button>
    </div>
  </div>
</Dialog>

<style>
  .proxy { display: flex; flex-direction: column; gap: 10px; }
  h3 { margin: 0; }
  .list { display: grid; grid-template-columns: max-content 1fr; gap: 8px 12px; align-items: center; font-size: 13px; }
  .list > label { text-align: right; color: var(--text-label); font-size: 12px; }
  .row { display: flex; gap: 6px; }
  .row input { flex: 1; }
  .prints { display: flex; gap: 4px; overflow-x: auto; padding-bottom: 4px; }
  .prints button { padding: 0; border: 2px solid transparent; border-radius: 5px; background: none; flex: none; }
  .prints button.chosen { border-color: var(--accent); }
  .prints img { display: block; height: 84px; border-radius: var(--radius); }
  .end { display: flex; justify-content: flex-end; gap: 8px; }
</style>
