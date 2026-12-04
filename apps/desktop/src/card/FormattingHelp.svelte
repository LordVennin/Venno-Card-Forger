<script lang="ts">
  import Dialog from "../ui/Dialog.svelte";

  // How a card's text is written: symbols, rules, flavor, types and planeswalkers. Opened from the
  // custom card window's tip line; it is only words, so it can be read beside the card.
  let { close }: { close: () => void } = $props();

  const SYMBOLS: [string, string][] = [
    ["{W} {U} {B} {R} {G}", "White, blue, black, red and green mana"],
    ["{C}", "Colorless mana"],
    ["{1} {2} … {X}", "Generic mana, and X"],
    ["{W/U} {B/G} …", "Hybrid mana: either color"],
    ["{2/W} …", "Two generic, or one of the color"],
    ["{W/P} …", "Phyrexian mana: the color, or 2 life"],
    ["{T} {Q}", "Tap and untap"],
    ["{E} {S}", "Energy and snow"],
  ];
</script>

<Dialog label="Formatting help" width="min(520px, 92vw)" onclose={close}>
  <div class="help">
    <h3>Writing a card's text</h3>

    <h4>Symbols</h4>
    <p>Type them in braces, as Scryfall writes them. The card draws each one as soon as its closing brace is typed.</p>
    <table>
      <tbody>
        {#each SYMBOLS as [typed, meaning]}<tr><td><code>{typed}</code></td><td>{meaning}</td></tr>{/each}
      </tbody>
    </table>
    <p>A cost is its symbols one after another: <code>{"{3}{U}{U}"}</code>. In the rules, the same: <code>{"{2}{R}, {T}: Draw a card."}</code></p>

    <h4>Rules</h4>
    <ul>
      <li>Each line is a paragraph, with a little space between.</li>
      <li>Keywords share the first line, separated by commas: <code>Flying, trample</code>.</li>
      <li>Text in parentheses is reminder text, set in italics: <code>Ward {"{2}"} (Whenever this becomes the target…)</code>.</li>
      <li>An ability word before a dash is set in italics: <code>Landfall — Whenever a land enters…</code>.</li>
      <li>A modal spell: <code>Choose one —</code>, then each choice on its own line starting with <code>•</code>.</li>
    </ul>

    <h4>Flavor text</h4>
    <ul>
      <li>It is set in italics, under a thin line, below the rules.</li>
      <li>Words between asterisks are set upright: <code>The *Weatherlight* sailed on.</code></li>
      <li>Who said it goes on its own line after a quote: <code>"…"</code> then <code>—Gerrard</code>.</li>
    </ul>

    <h4>Types</h4>
    <p>Supertypes, then types, a dash, then subtypes: <code>Legendary Artifact Creature — Golem</code>. The type buttons put them in this order for you. A creature or a Vehicle has a power and toughness, written as <code>2/3</code> (<code>*</code> and <code>+1</code> work too).</p>

    <h4>Planeswalkers and battles</h4>
    <p>Give the loyalty (or defense) in its box, and write each loyalty ability on its own line: <code>+1: Draw a card.</code>, <code>−3: …</code>. Choose a planeswalker template to draw them.</p>

    <div class="end"><button onclick={close}>Close</button></div>
  </div>
</Dialog>

<style>
  .help { overflow: auto; display: flex; flex-direction: column; gap: 6px; font-size: 13px; line-height: 1.45; }
  h3 { margin: 0 0 4px; }
  h4 { margin: 8px 0 0; font-size: 12px; text-transform: uppercase; letter-spacing: 0.06em; color: var(--text-label); }
  p, ul { margin: 0; }
  ul { padding-left: 18px; }
  code { font-size: 12px; background: var(--field-bg, rgba(0, 0, 0, 0.25)); padding: 1px 4px; border-radius: 3px; white-space: nowrap; }
  table { border-collapse: collapse; }
  td { padding: 2px 10px 2px 0; vertical-align: top; }
  .end { display: flex; justify-content: flex-end; margin-top: 6px; }
</style>
