<script lang="ts">
  import { hasNative } from "../lib/native";
  import { card, fileName } from "../state/card.svelte";
  import { run } from "../state/document";
  import { ed } from "../state/editor.svelte";
  import CardFinder from "./CardFinder.svelte";
  import MenuBar from "./MenuBar.svelte";

  // The bar along the top: the menus, what is open, and history and settings. (The tools are in
  // the column beside the canvas, the tool in hand's settings in the options bar under this one,
  // and the zoom over the canvas.)
  const title = $derived(card.side?.name || (card.filePath ? fileName(card.filePath) : "") || (ed.nothingOpen ? "" : "Untitled"));
  const template = $derived(card.templates.find((t) => t.folder === card.folder)?.name ?? "");
</script>

<header>
  <strong class="brand">Cardsmith</strong>
  <MenuBar />
  {#if hasNative}<CardFinder />{:else}
    <div class="doc-title" title={card.filePath || undefined}>
      {#if title}<b>{title}</b>{#if template}<span class="dim"> · {template}</span>{/if}{/if}
    </div>
  {/if}
  <button disabled={!ed.history.canUndo} onclick={() => run("Undo", () => ed.core!.undo())} title="Undo (Ctrl+Z)">Undo</button>
  <button disabled={!ed.history.canRedo} onclick={() => run("Redo", () => ed.core!.redo())} title="Redo (Ctrl+Shift+Z)">Redo</button>
  {#if hasNative}<button class="settings" onclick={() => (card.showSettings = true)} title="Where templates are kept, and where fonts are read from">Settings</button>{/if}
</header>

<style>
  header {
    grid-area: header;
    min-width: 0;
    display: flex;
    gap: 8px;
    align-items: center;
    padding: 5px 12px;
    background: var(--grad-bar);
    border-bottom: 1px solid var(--edge);
    box-shadow: inset 0 1px 0 var(--hi);
    font-size: 13px;
  }
  .brand { margin-right: 6px; color: var(--accent-hi); letter-spacing: 0.02em; }
  .doc-title { flex: 1; min-width: 0; text-align: center; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; color: var(--text-dim); }
  .doc-title b { color: var(--text); font-weight: 600; }
  .dim { color: var(--text-dim); }
  header > button:not(.settings) { background: none; border-color: transparent; box-shadow: none; color: var(--text-label); }
  header > button:not(.settings):hover:not(:disabled) { background: var(--grad-control); border-color: var(--border); box-shadow: var(--bevel-out); color: var(--text); }
</style>
