<script lang="ts">
  import Dialog from "../ui/Dialog.svelte";
  import { native, type SymbolEntry } from "../lib/native";
  import { card } from "../state/card.svelte";
  import { useSet, useSymbol } from "../state/card-panel.svelte";

  // Templates › Set symbols…, or Browse… beside the card's symbol: every set symbol of hexproof.io's
  // package (the one Proxyshop uses), in a rarity, found by set name or code. A symbol can be put on
  // the open card as its own, or one of the sets that use it chosen as the card's set. The package
  // is downloaded here too (about 15 MB); it is otherwise fetched the first time a card needs it.

  const LETTERS: [string, string][] = [["C", "Common"], ["U", "Uncommon"], ["R", "Rare"], ["M", "Mythic"], ["T", "Timeshifted"], ["S", "Special"]];
  const letterOf = (rarity: unknown) => ({ uncommon: "U", rare: "R", mythic: "M", timeshifted: "T", special: "S", bonus: "S" })[String(rarity)] ?? "C";

  let symbols = $state<SymbolEntry[]>([]);
  let downloaded = $state<number | null>(null);
  let loading = $state(true);
  let downloading = $state(false);
  let problem = $state("");
  let query = $state("");
  let rarity = $state(letterOf(card.raw?.rarity));
  let chosen = $state<SymbolEntry | null>(null);
  /** How many of the found symbols are drawn; more as the list is scrolled. */
  let limit = $state(120);
  /** Drawings already read, by symbol and rarity. */
  let svgs = $state<Record<string, string | null>>({});

  async function load() {
    loading = true;
    try {
      const found = await native.symbolCatalog();
      symbols = found.symbols;
      downloaded = found.downloaded;
      svgs = {};
      // The card's own set first, so it can be found at a glance.
      const own = String(card.raw?.set ?? "").toLowerCase();
      chosen = (own && symbols.find((s) => s.sets.some((x) => x.code === own))) || null;
    } catch (e) {
      problem = `The symbols could not be read: ${e}`;
    } finally {
      loading = false;
    }
  }
  void load();

  async function download() {
    downloading = true;
    problem = "";
    try {
      await native.downloadSymbols();
      await load();
    } catch (e) {
      problem = `The symbols could not be downloaded: ${e}`;
    } finally {
      downloading = false;
    }
  }

  const found = $derived.by(() => {
    const q = query.trim().toLowerCase();
    if (!q) return symbols;
    return symbols.filter((s) => s.symbol.toLowerCase().includes(q) || s.sets.some((x) => x.code.includes(q) || x.name.toLowerCase().includes(q)));
  });
  const shown = $derived(found.slice(0, limit));

  // Read the drawings of what is shown and not read yet, a batch at a time.
  $effect(() => {
    const letter = rarity;
    // The chosen one too, which the search may hide.
    const wanted = new Set([...shown.map((s) => s.symbol), ...(chosen ? [chosen.symbol] : [])]);
    const missing = [...wanted].filter((s) => !(`${s}/${letter}` in svgs));
    if (!missing.length) return;
    void native.symbolSvgs(missing, letter).then((drawn) => {
      const next = { ...svgs };
      missing.forEach((s, i) => (next[`${s}/${letter}`] = drawn[i] ?? null));
      svgs = next;
    });
  });

  const svgOf = (s: SymbolEntry) => svgs[`${s.symbol}/${rarity}`];
  const src = (svg: string) => "data:image/svg+xml;utf8," + encodeURIComponent(svg);
  /** A symbol's name: the set the search found, else the set whose own symbol it is, else its newest set. */
  function title(s: SymbolEntry) {
    const q = query.trim().toLowerCase();
    const matched = q ? s.sets.find((x) => x.name.toLowerCase().includes(q) || x.code === q) : undefined;
    return (matched ?? s.sets.find((x) => x.code.toUpperCase() === s.symbol) ?? s.sets[0])?.name ?? s.symbol;
  }
  const when = $derived(downloaded ? new Date(downloaded * 1000).toLocaleDateString(undefined, { day: "numeric", month: "short", year: "numeric" }) : "");

  function scrolled(e: Event) {
    const el = e.currentTarget as HTMLElement;
    if (el.scrollTop + el.clientHeight > el.scrollHeight - 300 && limit < found.length) limit += 120;
  }
  $effect(() => {
    void query;
    limit = 120;
  });
</script>

<Dialog label="Set symbols" width="min(760px, 94vw)" closable={!downloading} onclose={() => (card.showSymbols = false)}>
  <div class="browser">
    <div class="head">
      <h3>Set symbols</h3>
      <span class="state">
        {#if loading}Reading…{:else if downloaded}{symbols.length} symbols, downloaded {when}{:else}Not downloaded yet{/if}
      </span>
      <button onclick={download} disabled={downloading} title="Download hexproof.io's set symbols and set data (about 15 MB), the ones Proxyshop uses">
        {downloading ? "Downloading…" : downloaded ? "Update" : "Download symbols"}
      </button>
    </div>
    <div class="filters">
      <input type="search" bind:value={query} placeholder="Find a set by name or code" aria-label="Find a set" />
      <div class="rarities" role="radiogroup" aria-label="Rarity">
        {#each LETTERS as [letter, name]}
          <button class="chip" class:on={rarity === letter} role="radio" aria-checked={rarity === letter} title={name} onclick={() => (rarity = letter)}>{letter}</button>
        {/each}
      </div>
    </div>
    {#if problem}<p class="problem">{problem}</p>{/if}

    <div class="grid" onscroll={scrolled}>
      {#if !loading && !symbols.length}
        <p class="empty">No symbols yet. Download them to browse every set's symbol, and to have them when offline.</p>
      {:else if !loading && !found.length}
        <p class="empty">No set matches “{query}”.</p>
      {/if}
      {#each shown as s (s.symbol)}
        {@const svg = svgOf(s)}
        <button class="tile" class:on={chosen === s} onclick={() => (chosen = s)} ondblclick={() => svg && card.raw && (useSymbol(svg), (card.showSymbols = false))} title={s.sets.length ? s.sets.map((x) => `${x.name} (${x.code.toUpperCase()}, ${x.released.slice(0, 4)})`).join("\n") : s.symbol}>
          <span class="pic">{#if svg}<img alt="" src={src(svg)} />{:else if svg === null}<span class="none">—</span>{/if}</span>
          <span class="name">{title(s)}</span>
          <span class="code">{s.symbol}{s.sets.length > 1 ? ` · ${s.sets.length} sets` : ""}</span>
        </button>
      {/each}
    </div>

    <div class="foot">
      {#if chosen}
        {@const svg = svgOf(chosen)}
        <div class="picked">
          <strong>{title(chosen)}</strong>
          {#if chosen.sets.length}
            <select aria-label="Use one of the sets with this symbol as the card's set" disabled={!card.raw} onchange={(e) => (useSet(e.currentTarget.value), (card.showSymbols = false))}>
              <option value="" selected disabled>Make the card from a set with it…</option>
              {#each chosen.sets as x}<option value={x.code}>{x.name} ({x.code.toUpperCase()}, {x.released.slice(0, 4)})</option>{/each}
            </select>
          {/if}
        </div>
        <button class="primary" disabled={!svg || !card.raw} onclick={() => svg && (useSymbol(svg), (card.showSymbols = false))} title={card.raw ? "Put this symbol on the card, keeping its set" : "Open a card first"}>Use this symbol</button>
      {:else}
        <span class="hint">{card.raw ? "Choose a symbol to use it on the card (double-click uses it at once)." : "Open a card to use a symbol on it."}</span>
      {/if}
      <button onclick={() => (card.showSymbols = false)} disabled={downloading}>Close</button>
    </div>
  </div>
</Dialog>

<style>
  .browser { display: flex; flex-direction: column; gap: 10px; min-height: 0; height: min(640px, 80vh); }
  .head { display: flex; align-items: center; gap: 12px; }
  h3 { margin: 0; }
  .state { flex: 1; font-size: 12px; color: var(--text-dim); }
  .filters { display: flex; gap: 10px; align-items: center; }
  .filters input { flex: 1; }
  .rarities { display: flex; gap: 3px; }
  .chip { padding: 2px 9px; border-radius: 12px; font-size: 12px; }
  .chip.on { background: var(--grad-pressed); box-shadow: var(--bevel-in); color: var(--accent-hi); border-color: var(--accent); }
  .problem { margin: 0; color: var(--danger, #e57373); font-size: 12px; }
  .grid { flex: 1; min-height: 0; overflow: auto; display: grid; grid-template-columns: repeat(auto-fill, minmax(104px, 1fr)); gap: 6px; align-content: start; padding: 2px; }
  .empty { grid-column: 1 / -1; color: var(--text-dim); font-size: 13px; }
  .tile { display: flex; flex-direction: column; align-items: center; gap: 3px; padding: 8px 4px 6px; min-width: 0; height: auto; }
  .tile.on { border-color: var(--accent); box-shadow: var(--bevel-in), 0 0 0 1px var(--accent); }
  .pic { width: 56px; height: 56px; display: flex; align-items: center; justify-content: center; background: #d8d8d8; border-radius: var(--radius); }
  .pic img { width: 48px; height: 48px; object-fit: contain; }
  .none { color: #777; }
  .name { font-size: 11px; max-width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .code { font-size: 10px; color: var(--text-dim); }
  .foot { display: flex; align-items: center; gap: 10px; }
  .picked { flex: 1; display: flex; align-items: center; gap: 10px; min-width: 0; }
  .picked strong { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .picked select { min-width: 0; max-width: 300px; }
  .hint { flex: 1; font-size: 12px; color: var(--text-dim); }
</style>
