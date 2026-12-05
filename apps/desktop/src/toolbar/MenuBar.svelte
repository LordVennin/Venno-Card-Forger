<script lang="ts">
  import Menu from "../ui/Menu.svelte";
  import MenuItem from "../ui/MenuItem.svelte";
  import MenuSeparator from "../ui/MenuSeparator.svelte";
  import { hasNative, native } from "../lib/native";
  import { card } from "../state/card.svelte";
  import { chooseArt, fail, importTemplates, openDocument, saveDocument } from "../state/card-panel.svelte";
  import { duplicateSelected, exportPng, flipSelected, loadFonts, newImage, newPaintLayer, newShape, newText, removeSelected, run } from "../state/document";
  import { ed } from "../state/editor.svelte";
  import { panels } from "../state/panels.svelte";
  import { copySelection, deselect, eraseSelection, invertSelection, selectAll } from "../state/selecting";
  import { actualSize, fit, zoomBy } from "../state/view";

  // The menus along the top: File, Edit, Select, Templates and View. A click opens one; while one
  // is open, the pointer passing over another title opens that one instead.
  type Name = "File" | "Edit" | "Select" | "Templates" | "View";
  const NAMES: Name[] = hasNative ? ["File", "Edit", "Select", "Templates", "View"] : ["File", "Edit", "Select", "View"];

  let open = $state<{ name: Name; x: number; y: number } | null>(null);
  let fontInput = $state<HTMLInputElement>();
  let imageInput = $state<HTMLInputElement>();

  function show(name: Name, el: HTMLElement) {
    const r = el.getBoundingClientRect();
    open = { name, x: r.left, y: r.bottom + 2 };
  }
  const close = () => (open = null);
  /** Close the menu, then do what its item does. */
  const act = (action: () => unknown) => () => {
    close();
    void action();
  };
</script>

<nav class="menubar" aria-label="Menus">
  {#each NAMES as name (name)}
    <button
      class="title"
      class:open={open?.name === name}
      aria-haspopup="menu"
      aria-expanded={open?.name === name}
      onclick={(e) => (open?.name === name ? close() : show(name, e.currentTarget))}
      onpointerenter={(e) => open && open.name !== name && show(name, e.currentTarget)}>{name}</button
    >
  {/each}
</nav>
<input bind:this={fontInput} type="file" accept=".ttf,.otf,.ttc" multiple hidden onchange={loadFonts} />
<input bind:this={imageInput} type="file" accept=".png,.jpg,.jpeg,.webp" hidden onchange={newImage} />

{#if open}
  <Menu x={open.x} y={open.y} onclose={close} inside=".menu, .menubar">
    {#if open.name === "File"}
      <MenuItem onclick={act(() => openDocument())} keys="Ctrl+O" disabled={!hasNative || ed.busy} title="Open a saved card (.cardsmith)">Open…</MenuItem>
      <MenuItem onclick={act(saveDocument)} keys="Ctrl+S" disabled={!hasNative || ed.busy || ed.nothingOpen} title="Save the card with its layers, to carry on with later">Save…</MenuItem>
      {#if hasNative}
        <MenuItem onclick={act(() => (card.showProxy = true))} keys="Ctrl+N" title="A card by name, the set it is from, and the template to build it on">Create a proxy…</MenuItem>
        <MenuItem onclick={act(() => (card.showBatch = true))} disabled={ed.busy} title="Many cards at once, from pictures named after their cards, as Proxyshop does it">Batch…</MenuItem>
        <MenuItem onclick={act(() => (card.showCustom = true))} title="Fill out a card's details from nothing (or change the custom card that is open)">Custom card…</MenuItem>
        <MenuItem onclick={act(() => chooseArt())} disabled={!card.folder} title="The picture the card shows; its fill is set in the art layer's properties">Choose art…</MenuItem>
        <MenuItem onclick={act(() => (card.showText = true))} disabled={!card.raw} title="All of the card's text in one place, for what is not typed on the card">Card text…</MenuItem>
      {/if}
      <MenuItem onclick={act(exportPng)} keys="Ctrl+Shift+E" disabled={!hasNative || ed.busy || ed.nothingOpen} title="Save the card as a PNG picture at its full size">Export PNG…</MenuItem>
      <MenuSeparator />
      <MenuItem onclick={act(() => fontInput?.click())} title="Load font files (TTF, OTF) so text layers can be drawn. Fonts are never stored in documents.">Load fonts…</MenuItem>
    {:else if open.name === "Edit"}
      <MenuItem onclick={act(() => run("Undo", () => ed.core!.undo()))} keys="Ctrl+Z" disabled={!ed.history.canUndo}>Undo</MenuItem>
      <MenuItem onclick={act(() => run("Redo", () => ed.core!.redo()))} keys="Ctrl+Shift+Z" disabled={!ed.history.canRedo}>Redo</MenuItem>
      <MenuSeparator />
      <MenuItem onclick={act(duplicateSelected)} keys="Ctrl+J" disabled={ed.busy || !ed.active}>Duplicate layer</MenuItem>
      <MenuItem onclick={act(() => flipSelected(true))} disabled={ed.busy || !ed.active} title="Mirror the selected layer in place (pictures, shapes, groups; not text)">Flip left to right</MenuItem>
      <MenuItem onclick={act(() => flipSelected(false))} disabled={ed.busy || !ed.active}>Flip upside down</MenuItem>
      <MenuItem onclick={act(removeSelected)} keys="Del" disabled={ed.busy || !ed.active}>Delete layer</MenuItem>
      <MenuSeparator />
      <MenuItem onclick={act(newText)} keys="T" disabled={ed.busy || ed.nothingOpen}>New text layer</MenuItem>
      <MenuItem onclick={act(newShape)} disabled={ed.busy || ed.nothingOpen}>New rectangle</MenuItem>
      <MenuItem onclick={act(() => imageInput?.click())} disabled={ed.busy || ed.nothingOpen}>New layer from a picture…</MenuItem>
      <MenuItem onclick={act(newPaintLayer)} disabled={ed.busy || ed.nothingOpen}>New paint layer</MenuItem>
    {:else if open.name === "Select"}
      <MenuItem onclick={act(selectAll)} keys="Ctrl+A" disabled={ed.nothingOpen}>All</MenuItem>
      <MenuItem onclick={act(deselect)} keys="Ctrl+D" disabled={!ed.sel}>Deselect</MenuItem>
      <MenuItem onclick={act(invertSelection)} keys="Ctrl+Shift+I" disabled={ed.nothingOpen}>Invert</MenuItem>
      <MenuSeparator />
      <MenuItem onclick={act(() => eraseSelection(false))} keys="Del" disabled={ed.busy || !ed.sel || !ed.active}>Erase inside</MenuItem>
      <MenuItem onclick={act(() => eraseSelection(true))} disabled={ed.busy || !ed.sel || !ed.active}>Erase outside</MenuItem>
      <MenuItem onclick={act(copySelection)} keys="Ctrl+J" disabled={ed.busy || !ed.sel || !ed.active}>Copy to a new layer</MenuItem>
    {:else if open.name === "Templates"}
      <MenuItem onclick={act(() => importTemplates())} disabled={ed.busy || !!card.importing} title="Convert Proxyshop template PSDs into templates this app can use. Several can be chosen at once.">Import PSDs…</MenuItem>
      <MenuItem onclick={act(() => (card.showDownloads = true))} disabled={ed.busy || !!card.importing} title="Download templates from Proxyshop's list and import them, as many as you like at once">Download templates…</MenuItem>
      <MenuItem onclick={act(() => (card.showSymbols = true))} title="Browse every set's symbol, and download them for use offline">Set symbols…</MenuItem>
      <MenuItem onclick={act(() => native.showTemplates().catch(fail("The folder could not be opened")))}>Show the library folder</MenuItem>
      <MenuSeparator />
      <MenuItem onclick={act(() => (card.showSettings = true))} title="Where templates are kept, and where fonts are read from">Settings…</MenuItem>
    {:else if open.name === "View"}
      <MenuItem onclick={act(() => zoomBy(1.25))} keys="Ctrl+=" disabled={ed.nothingOpen}>Zoom in</MenuItem>
      <MenuItem onclick={act(() => zoomBy(0.8))} keys="Ctrl+-" disabled={ed.nothingOpen}>Zoom out</MenuItem>
      <MenuItem onclick={act(fit)} keys="0" disabled={ed.nothingOpen}>Fit to window</MenuItem>
      <MenuItem onclick={act(actualSize)} keys="Ctrl+1" disabled={ed.nothingOpen}>Actual pixels</MenuItem>
      <MenuSeparator />
      <MenuItem onclick={act(() => panels.toggleGuides())} keys="Ctrl+;" title="Where the card is cut, with its rounded corners, and the area an eighth of an inch inside it to keep text in">{panels.guides ? "Hide print guides" : "Show print guides"}</MenuItem>
      {#if hasNative}<MenuItem onclick={act(() => panels.toggleCard())} keys="C">{panels.cardOpen ? "Hide the card panel" : "Show the card panel"}</MenuItem>{/if}
      <MenuItem onclick={act(() => panels.toggleLayers())} keys="L">{panels.layersOpen ? "Hide the layers" : "Show the layers"}</MenuItem>
    {/if}
  </Menu>
{/if}

<style>
  .menubar { display: flex; align-items: center; gap: 2px; }
  .title { background: none; border-color: transparent; box-shadow: none; padding: 3px 9px; color: var(--text-label); }
  .title:hover:not(:disabled) { background: var(--grad-control); border-color: var(--border); box-shadow: var(--bevel-out); color: var(--text); }
  .title.open, .title.open:hover:not(:disabled) { background: var(--grad-pressed); border-color: var(--border); box-shadow: var(--bevel-in); color: var(--accent-hi); }
</style>
