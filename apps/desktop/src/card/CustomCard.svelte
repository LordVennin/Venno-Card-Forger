<script lang="ts">
  import { card, RARITIES } from "../state/card.svelte";
  import { blank, edit, editPt } from "../state/card-panel.svelte";
  import { readTypeLine, SUPERTYPES, TYPES, writeTypeLine } from "../lib/typeline";

  // Writing a card from nothing (File › Custom card…). It floats beside the canvas, so the card is
  // built again behind it as each field changes. Everything a card needs is here, with buttons for
  // what is hard to type: symbols, the type line, reminder text, bullets, the flavor's attribution.

  const side = $derived(card.side);
  const parts = $derived(readTypeLine(String(side?.type_line ?? "")));
  const has = (type: string) => parts.types.includes(type);
  const vehicle = $derived(/\bVehicle\b/.test(parts.subtypes));

  let cost = $state<HTMLInputElement>();
  let rules = $state<HTMLTextAreaElement>();
  let flavor = $state<HTMLTextAreaElement>();
  let more = $state<"" | "hybrid" | "rules-mana" | "keywords">("");

  // A card to write into: the open one if it was written here, a new one otherwise (a card that
  // was looked up stays as it is; its text is typed on the card).
  let started = false;
  $effect.pre(() => {
    if (started) return;
    started = true;
    if (!card.raw?.custom) blank();
  });

  /** Put text in a box where its cursor is (replacing what is selected), or around the selection with `after`. */
  function put(box: HTMLInputElement | HTMLTextAreaElement | undefined, field: string, text: string, after = "") {
    if (!box) return;
    const [a, b] = [box.selectionStart ?? box.value.length, box.selectionEnd ?? box.value.length];
    const chosen = box.value.slice(a, b);
    const inner = after ? `${text}${chosen}${after}` : text;
    box.value = box.value.slice(0, a) + inner + box.value.slice(b);
    edit(field, box.value);
    box.focus();
    // The cursor after what was put in; with a wrap around nothing, between its two halves.
    const at = after && !chosen ? a + text.length : a + inner.length;
    box.setSelectionRange(at, at);
  }

  function setType(change: Partial<ReturnType<typeof readTypeLine>>) {
    edit("type_line", writeTypeLine({ ...parts, ...change }));
  }
  const toggle = (list: string[], item: string) => (list.includes(item) ? list.filter((x) => x !== item) : [...list, item]);

  // Mana symbols as buttons: the color's circle, its letter.
  const COLORS = [
    { s: "W", bg: "#f8f6d8", fg: "#3a3528", title: "White" },
    { s: "U", bg: "#c1d7e9", fg: "#1c3550", title: "Blue" },
    { s: "B", bg: "#bab1ab", fg: "#1e1a18", title: "Black" },
    { s: "R", bg: "#e49977", fg: "#4a1a08", title: "Red" },
    { s: "G", bg: "#a3c095", fg: "#163016", title: "Green" },
    { s: "C", bg: "#d0cbc8", fg: "#333", title: "Colorless" },
  ];
  const GENERIC = ["X", "1", "2", "3", "4", "5", "6", "7"];
  const HYBRIDS = ["W/U", "U/B", "B/R", "R/G", "G/W", "W/B", "U/R", "B/G", "R/W", "G/U", "2/W", "2/U", "2/B", "2/R", "2/G", "W/P", "U/P", "B/P", "R/P", "G/P"];
  const KEYWORDS = ["Flying", "First strike", "Double strike", "Deathtouch", "Defender", "Flash", "Haste", "Hexproof", "Indestructible", "Lifelink", "Menace", "Reach", "Trample", "Vigilance", "Ward {2}", "Prowess"];
  const color = (s: string) => COLORS.find((c) => c.s === s);

  /** A keyword on the rules' first line (joined with commas, as cards do), or a line of its own. */
  function keyword(word: string) {
    const text = String(side?.oracle_text ?? "");
    const lines = text.split("\n");
    const first = lines[0] ?? "";
    const plain = /^[A-Z][a-z ]+( \{\d\})?(, [A-Z]?[a-z ]+( \{\d\})?)*$/.test(first);
    const next = !text ? word : plain ? [`${first}, ${word.toLowerCase()}`, ...lines.slice(1)].join("\n") : `${word}\n${text}`;
    edit("oracle_text", next);
    if (rules) rules.value = next;
  }
</script>

<div class="custom" role="dialog" aria-label="Custom card">
  <header>
    <h3>Custom card</h3>
    <span class="grow"></span>
    <button class="small" onclick={() => blank()} title="Start again with an empty card">New card</button>
    <button class="small" onclick={() => (card.showCustom = false)}>Done</button>
  </header>
  {#if !card.folder}<p class="warn">Choose a template first (in the middle of the top bar): the card is built on it as you write.</p>{/if}

  {#if side}
    <div class="body">
      <label class="field">Name <input data-custom="name" value={side.name ?? ""} oninput={(e) => edit("name", e.currentTarget.value)} placeholder="The card's name" /></label>

      <section>
        <span class="head">Mana cost</span>
        <input bind:this={cost} value={side.mana_cost ?? ""} oninput={(e) => edit("mana_cost", e.currentTarget.value)} placeholder="Click the symbols, or type {'{2}{G}'}" />
        <div class="symbols">
          {#each COLORS as c}<button class="pip" style:background={c.bg} style:color={c.fg} title="{c.title} ({'{'}{c.s}{'}'})" onclick={() => put(cost, "mana_cost", `{${c.s}}`)}>{c.s}</button>{/each}
          {#each GENERIC as g}<button class="pip generic" title="{g === 'X' ? 'X' : g + ' generic'} ({'{'}{g}{'}'})" onclick={() => put(cost, "mana_cost", `{${g}}`)}>{g}</button>{/each}
          <button class="small" aria-expanded={more === "hybrid"} onclick={() => (more = more === "hybrid" ? "" : "hybrid")} title="Hybrid and Phyrexian symbols">More ▾</button>
          <button class="small quiet" onclick={() => cost && ((cost.value = ""), edit("mana_cost", ""))} title="No cost (a land)">Clear</button>
        </div>
        {#if more === "hybrid"}
          <div class="symbols">
            {#each HYBRIDS as h}{@const [a, b] = h.split("/")}<button class="pip split" style:--a={color(a!)?.bg ?? "#d0cbc8"} style:--b={b === "P" ? "#d0cbc8" : (color(b!)?.bg ?? "#d0cbc8")} title={b === "P" ? `Phyrexian ${color(a!)?.title}` : `Hybrid ${h}`} onclick={() => put(cost, "mana_cost", `{${h}}`)}>{h}</button>{/each}
          </div>
        {/if}
      </section>

      <section>
        <span class="head">Type</span>
        <div class="chips">
          {#each SUPERTYPES as s}<button class="chip" class:on={parts.supertypes.includes(s)} aria-pressed={parts.supertypes.includes(s)} onclick={() => setType({ supertypes: toggle(parts.supertypes, s) })}>{s}</button>{/each}
        </div>
        <div class="chips">
          {#each TYPES as t}<button class="chip" class:on={has(t)} aria-pressed={has(t)} onclick={() => setType({ types: toggle(parts.types, t) })}>{t}</button>{/each}
        </div>
        <input value={parts.subtypes} oninput={(e) => setType({ subtypes: e.currentTarget.value })} placeholder={has("Creature") ? "Subtypes, e.g. Elf Druid" : has("Land") ? "e.g. Forest" : has("Planeswalker") ? "e.g. Jace" : "Subtypes (optional), e.g. Aura, Equipment"} />
        <p class="preview" title="The type line as the card prints it">{side.type_line || "—"}</p>
      </section>

      <section>
        <span class="head">Rules</span>
        <div class="tools">
          <button class="pip tap" title="Tap ({'{T}'})" onclick={() => put(rules, "oracle_text", "{T}")}>T</button>
          <button class="pip tap" title="Untap ({'{Q}'})" onclick={() => put(rules, "oracle_text", "{Q}")}>Q</button>
          <button class="small" aria-expanded={more === "rules-mana"} onclick={() => (more = more === "rules-mana" ? "" : "rules-mana")} title="Mana symbols, for costs in the rules">Mana ▾</button>
          <button class="small" aria-expanded={more === "keywords"} onclick={() => (more = more === "keywords" ? "" : "keywords")} title="Common keywords">Keywords ▾</button>
          <button class="small" onclick={() => put(rules, "oracle_text", "(", ")")} title="Reminder text: shown in italics. Select words first to wrap them.">( reminder )</button>
          <button class="small" onclick={() => put(rules, "oracle_text", " — ")} title="After an ability word, e.g. Landfall — ; the word before it is set in italics">—</button>
          <button class="small" onclick={() => put(rules, "oracle_text", "\n• ")} title="A choice of a modal spell (Choose one —), on a line of its own">• choice</button>
        </div>
        {#if more === "rules-mana"}
          <div class="symbols">
            {#each COLORS as c}<button class="pip" style:background={c.bg} style:color={c.fg} title={c.title} onclick={() => put(rules, "oracle_text", `{${c.s}}`)}>{c.s}</button>{/each}
            {#each GENERIC as g}<button class="pip generic" onclick={() => put(rules, "oracle_text", `{${g}}`)}>{g}</button>{/each}
            {#each ["E", "S", "P"] as s}<button class="pip generic" title={s === "E" ? "Energy" : s === "S" ? "Snow" : "Phyrexian"} onclick={() => put(rules, "oracle_text", `{${s}}`)}>{s}</button>{/each}
          </div>
        {/if}
        {#if more === "keywords"}
          <div class="chips">{#each KEYWORDS as k}<button class="chip" onclick={() => keyword(k)}>{k}</button>{/each}</div>
        {/if}
        <textarea bind:this={rules} rows="5" value={side.oracle_text ?? ""} oninput={(e) => edit("oracle_text", e.currentTarget.value)} placeholder={"Flying\n{T}: Add {G}.\nWhen this enters, draw a card. (Reminder text goes in parentheses.)"}></textarea>
        <p class="hint">Each line is a paragraph. Symbols go in braces: {"{T}"}, {"{2}{R}"}. Text in (parentheses) and words before — are in italics.</p>
      </section>

      <section>
        <span class="head">Flavor text</span>
        <div class="tools">
          <button class="small" onclick={() => put(flavor, "flavor_text", "\n—")} title="Who said it, on a line of its own">— who said it</button>
          <button class="small" onclick={() => put(flavor, "flavor_text", "*", "*")} title="Flavor text is in italics; words between asterisks are not. Select words first to wrap them.">*not italic*</button>
        </div>
        <textarea bind:this={flavor} rows="3" value={side.flavor_text ?? ""} oninput={(e) => edit("flavor_text", e.currentTarget.value)} placeholder={'"A quote, or a line of story."\n—Someone'}></textarea>
      </section>

      {#if has("Creature") || vehicle || has("Planeswalker") || has("Battle")}
        <section class="stats">
          {#if has("Creature") || vehicle}
            <label class="field">Power / toughness <input class="short" value={card.ptTyped ?? (side.power || side.toughness ? `${side.power ?? ""}/${side.toughness ?? ""}` : "")} oninput={(e) => editPt(e.currentTarget.value)} placeholder="2/3" /></label>
          {/if}
          {#if has("Planeswalker")}
            <label class="field" title="Abilities go in the rules, one a line: +1: …, −2: …">Loyalty <input class="short" value={side.loyalty ?? ""} oninput={(e) => edit("loyalty", e.currentTarget.value)} placeholder="4" /></label>
          {/if}
          {#if has("Battle")}
            <label class="field">Defense <input class="short" value={side.defense ?? ""} oninput={(e) => edit("defense", e.currentTarget.value)} placeholder="5" /></label>
          {/if}
        </section>
      {/if}

      <section class="credits">
        <span class="head">Credits</span>
        <label class="field">Artist <input value={side.artist ?? card.raw?.artist ?? ""} oninput={(e) => edit("artist", e.currentTarget.value, "card")} placeholder="Who made the art" /></label>
        <label class="field">Number <input class="short" value={card.raw?.collector_number ?? ""} oninput={(e) => edit("collector_number", e.currentTarget.value, "card")} placeholder="1" /></label>
        <label class="field">Rarity
          <select value={card.raw?.rarity ?? "common"} onchange={(e) => edit("rarity", e.currentTarget.value, "card")}>
            {#each RARITIES as r}<option value={r}>{r}</option>{/each}
          </select>
        </label>
        <p class="hint">The set and its symbol are in the panel on the left; art is in File › Choose art….</p>
      </section>
    </div>
  {/if}
</div>

<style>
  .custom {
    position: fixed;
    left: 8px;
    top: 82px;
    bottom: 34px;
    width: min(420px, 90vw);
    z-index: 40;
    display: flex;
    flex-direction: column;
    background: var(--bg-panel);
    border: 1px solid var(--edge);
    border-radius: var(--radius-lg);
    box-shadow: var(--bevel-out), var(--shadow-pop);
    font-size: 13px;
  }
  header { display: flex; align-items: center; gap: 6px; padding: 8px 12px; border-bottom: 1px solid var(--edge); }
  h3 { margin: 0; font-size: 14px; }
  .grow { flex: 1; }
  .body { overflow: auto; padding: 10px 12px 14px; display: flex; flex-direction: column; gap: 14px; }
  section { display: flex; flex-direction: column; gap: 6px; }
  .head { font-size: 11px; text-transform: uppercase; letter-spacing: 0.08em; color: var(--text-label); }
  .field { display: flex; align-items: center; gap: 8px; }
  .field input, .field select { flex: 1; }
  .field .short { flex: none; width: 6em; }
  textarea { resize: vertical; font-family: inherit; }
  .symbols, .tools, .chips { display: flex; flex-wrap: wrap; gap: 4px; align-items: center; }
  .pip { width: 24px; height: 24px; padding: 0; border-radius: 50%; display: grid; place-items: center; font-weight: 700; font-size: 11px; border: 1px solid rgba(0, 0, 0, 0.5); box-shadow: inset 0 -2px 0 rgba(0, 0, 0, 0.2); }
  .pip.generic { background: #cac5c0; color: #222; }
  .pip.tap { background: #cac5c0; color: #222; }
  .pip.split { width: auto; min-width: 24px; padding: 0 5px; border-radius: 12px; background: linear-gradient(135deg, var(--a) 50%, var(--b) 50%); color: #222; font-size: 10px; }
  .chip { padding: 2px 8px; border-radius: 12px; font-size: 12px; }
  .chip.on { background: var(--grad-pressed); box-shadow: var(--bevel-in); color: var(--accent-hi); border-color: var(--accent); }
  .preview { margin: 0; padding: 4px 8px; background: var(--field-bg, rgba(0, 0, 0, 0.2)); border-radius: var(--radius); font-weight: 600; }
  .hint { margin: 0; font-size: 11px; color: var(--text-dim); }
  .warn { margin: 8px 12px 0; color: var(--warning, #e0b050); }
  .stats { flex-direction: row; flex-wrap: wrap; gap: 12px; }
</style>
