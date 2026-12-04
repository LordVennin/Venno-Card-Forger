<script lang="ts">
  import Dialog from "../ui/Dialog.svelte";
  import { card, RARITIES } from "../state/card.svelte";
  import { emptyCard, useCustomCard } from "../state/card-panel.svelte";
  import { readTypeLine, SUPERTYPES, TYPES, writeTypeLine } from "../lib/typeline";
  import FormattingHelp from "./FormattingHelp.svelte";
  import TemplatePicker from "./TemplatePicker.svelte";

  // File › Custom card…: a card written from nothing, as a list to fill out. It is a draft until
  // Create card (or Update card, for a custom card that is open) builds it; Cancel leaves the card
  // that was open as it was. The few things that are hard to get right by hand have a button: the
  // type line, keywords, reminder text, ability words, modal choices and the flavor's attribution.
  // Symbols are typed in braces; Formatting help says how.

  const editing = !!card.raw?.custom;
  let draft = $state<Record<string, any>>(editing ? JSON.parse(JSON.stringify(card.raw)) : emptyCard());
  let help = $state(false);
  let folder = $state(card.folder || card.templates.find((t) => t.folder === "cardsmith-normal")?.folder || card.templates.find((t) => t.buildable)?.folder || "");
  let showKeywords = $state(false);
  let rules = $state<HTMLTextAreaElement>();
  let flavor = $state<HTMLTextAreaElement>();
  let pt = $state(draft.power || draft.toughness ? `${draft.power ?? ""}/${draft.toughness ?? ""}` : "");

  const parts = $derived(readTypeLine(String(draft.type_line ?? "")));
  const has = (type: string) => parts.types.includes(type);
  const vehicle = $derived(/\bVehicle\b/.test(parts.subtypes));
  const toggle = (list: string[], item: string) => (list.includes(item) ? list.filter((x) => x !== item) : [...list, item]);
  const setType = (change: Partial<ReturnType<typeof readTypeLine>>) => (draft.type_line = writeTypeLine({ ...parts, ...change }));

  const KEYWORDS = ["Flying", "First strike", "Double strike", "Deathtouch", "Defender", "Flash", "Haste", "Hexproof", "Indestructible", "Lifelink", "Menace", "Reach", "Trample", "Vigilance", "Ward {2}", "Prowess"];

  /** Put text in a box where its cursor is (replacing what is selected), or around the selection with `after`. */
  function put(box: HTMLTextAreaElement | undefined, field: string, text: string, after = "") {
    if (!box) return;
    const [a, b] = [box.selectionStart, box.selectionEnd];
    const chosen = box.value.slice(a, b);
    const inner = after ? `${text}${chosen}${after}` : text;
    draft[field] = box.value.slice(0, a) + inner + box.value.slice(b);
    box.value = draft[field];
    box.focus();
    const at = after && !chosen ? a + text.length : a + inner.length;
    box.setSelectionRange(at, at);
  }

  /** A keyword on the rules' first line (joined with commas, as cards do), or a line of its own above the rest. */
  function keyword(word: string) {
    const text = String(draft.oracle_text ?? "");
    const lines = text.split("\n");
    const first = lines[0] ?? "";
    const plain = /^[A-Z][a-z ]+( \{\d\})?(, [a-z ]+( \{\d\})?)*$/.test(first);
    draft.oracle_text = !text ? word : plain ? [`${first}, ${word.toLowerCase()}`, ...lines.slice(1)].join("\n") : `${word}\n${text}`;
  }

  function done() {
    const at = pt.indexOf("/");
    draft.power = (at < 0 ? pt : pt.slice(0, at)).trim();
    draft.toughness = at < 0 ? "" : pt.slice(at + 1).trim();
    if (!draft.name?.trim()) draft.name = "New Card";
    card.showCustom = false;
    void useCustomCard($state.snapshot(draft), folder);
  }
</script>

<Dialog label="Custom card" width="min(560px, 94vw)" closable={!help} onclose={() => (card.showCustom = false)}>
  <div class="custom">
    <h3>{editing ? "Change this custom card" : "A custom card"}</h3>
    <div class="list">
      <label for="cc-template">Template</label>
      <TemplatePicker id="cc-template" bind:value={folder} />

      <label for="cc-name">Name</label>
      <input id="cc-name" bind:value={draft.name} placeholder="The card's name" />

      <label for="cc-cost">Mana cost</label>
      <input id="cc-cost" bind:value={draft.mana_cost} placeholder={"e.g. {2}{G}{G}"} />

      <span class="label">Type</span>
      <div class="type">
        <div class="chips">
          {#each SUPERTYPES as s}<button class="chip" class:on={parts.supertypes.includes(s)} aria-pressed={parts.supertypes.includes(s)} onclick={() => setType({ supertypes: toggle(parts.supertypes, s) })}>{s}</button>{/each}
        </div>
        <div class="chips">
          {#each TYPES as t}<button class="chip" class:on={has(t)} aria-pressed={has(t)} onclick={() => setType({ types: toggle(parts.types, t) })}>{t}</button>{/each}
        </div>
        <input value={parts.subtypes} oninput={(e) => setType({ subtypes: e.currentTarget.value })} placeholder={has("Creature") ? "Subtypes, e.g. Elf Druid" : has("Land") ? "e.g. Forest" : "Subtypes, if any"} />
        <span class="preview" title="The type line as the card prints it">{draft.type_line || "—"}</span>
      </div>

      <label for="cc-rules" class="top">Rules</label>
      <div class="box">
        <div class="tools">
          <button class="small" aria-expanded={showKeywords} onclick={() => (showKeywords = !showKeywords)} title="Common keywords">Keywords ▾</button>
          <button class="small" onclick={() => put(rules, "oracle_text", "(", ")")} title="Reminder text, set in italics. Select words first to wrap them.">( reminder )</button>
          <button class="small" onclick={() => put(rules, "oracle_text", " — ")} title="After an ability word (Landfall — …), which is set in italics">Ability word —</button>
          <button class="small" onclick={() => put(rules, "oracle_text", "\n• ")} title="A choice of a modal spell, after 'Choose one —'">• Choice</button>
        </div>
        {#if showKeywords}
          <div class="chips">{#each KEYWORDS as k}<button class="chip" onclick={() => keyword(k)}>{k}</button>{/each}</div>
        {/if}
        <textarea id="cc-rules" bind:this={rules} bind:value={draft.oracle_text} rows="5" placeholder={"Flying\n{T}: Add {G}."}></textarea>
      </div>

      <label for="cc-flavor" class="top">Flavor</label>
      <div class="box">
        <div class="tools">
          <button class="small" onclick={() => put(flavor, "flavor_text", "\n—")} title="Who said it, on a line of its own">— Who said it</button>
          <button class="small" onclick={() => put(flavor, "flavor_text", "*", "*")} title="Flavor text is in italics; words between asterisks are not">*Not italic*</button>
        </div>
        <textarea id="cc-flavor" bind:this={flavor} bind:value={draft.flavor_text} rows="3" placeholder={'"A line of story."\n—Someone'}></textarea>
      </div>

      {#if has("Creature") || vehicle}
        <label for="cc-pt">Power / toughness</label>
        <input id="cc-pt" class="short" bind:value={pt} placeholder="2/3" />
      {/if}
      {#if has("Planeswalker")}
        <label for="cc-loyalty">Loyalty</label>
        <input id="cc-loyalty" class="short" bind:value={draft.loyalty} placeholder="4" />
      {/if}
      {#if has("Battle")}
        <label for="cc-defense">Defense</label>
        <input id="cc-defense" class="short" bind:value={draft.defense} placeholder="5" />
      {/if}

      <label for="cc-artist">Artist</label>
      <input id="cc-artist" bind:value={draft.artist} placeholder="Who made the art" />
      <label for="cc-number">Number</label>
      <input id="cc-number" class="short" bind:value={draft.collector_number} placeholder="1" />
      <label for="cc-rarity">Rarity</label>
      <select id="cc-rarity" class="short" bind:value={draft.rarity}>
        {#each RARITIES as r}<option value={r}>{r}</option>{/each}
      </select>
    </div>

    <p class="tip">
      Tip: symbols go in braces, as on Scryfall: {"{G}"}, {"{2}{U}"}, {"{T}"}. Each line of the rules is a paragraph.
      <button class="link" onclick={() => (help = true)}>Formatting help</button>
    </p>
    <div class="end">
      <button onclick={() => (card.showCustom = false)}>Cancel</button>
      <button class="primary" onclick={done} disabled={!folder}>{editing ? "Update card" : "Create card"}</button>
    </div>
  </div>
</Dialog>

{#if help}<FormattingHelp close={() => (help = false)} />{/if}

<style>
  .custom { display: flex; flex-direction: column; gap: 10px; min-height: 0; }
  h3 { margin: 0; }
  .list { display: grid; grid-template-columns: max-content 1fr; gap: 8px 12px; align-items: center; overflow: auto; padding-right: 4px; font-size: 13px; }
  .list > label, .label { text-align: right; color: var(--text-label); font-size: 12px; }
  .top { align-self: start; padding-top: 4px; }
  .label { align-self: start; padding-top: 4px; }
  .short { width: 7em; justify-self: start; }
  .type, .box { display: flex; flex-direction: column; gap: 5px; }
  .chips, .tools { display: flex; flex-wrap: wrap; gap: 4px; }
  .chip { padding: 2px 8px; border-radius: 12px; font-size: 12px; }
  .chip.on { background: var(--grad-pressed); box-shadow: var(--bevel-in); color: var(--accent-hi); border-color: var(--accent); }
  .preview { font-weight: 600; font-size: 12px; color: var(--text-dim); }
  textarea { resize: vertical; font-family: inherit; }
  .tip { margin: 0; font-size: 12px; color: var(--text-dim); }
  .link { background: none; border: none; box-shadow: none; padding: 0; color: var(--link); text-decoration: underline; cursor: pointer; font-size: 12px; }
  .end { display: flex; justify-content: flex-end; gap: 8px; }
</style>
