<script lang="ts">
  import CardPanel from "./card/CardPanel.svelte";
  import Canvas from "./canvas/Canvas.svelte";
  import LayerMenu from "./layers/LayerMenu.svelte";
  import LayersPanel from "./layers/LayersPanel.svelte";
  import { hasNative } from "./lib/native";
  import StatusBar from "./StatusBar.svelte";
  import { card } from "./state/card.svelte";
  import { ed } from "./state/editor.svelte";
  import { panels } from "./state/panels.svelte";
  import { key, keyUp } from "./state/keys";
  import { startEditor } from "./state/view";
  import OptionsBar from "./toolbar/OptionsBar.svelte";
  import ToolRail from "./toolbar/ToolRail.svelte";
  import Toolbar from "./toolbar/Toolbar.svelte";

  // The window: the toolbar (with the card finder), the set panel (while a card is open), the canvas, the layers panel
  // and the status bar. The Rust core (WebAssembly, in a worker) owns the document, its history and
  // the pixels; the state the pieces share is in `state/editor.svelte.ts`.
  startEditor();
</script>

<!-- The webview would drag the canvas or a picture out as an image file, as a browser does; nothing here wants that (lists reorder with pointer events). -->
<svelte:window onkeydown={key} onkeyup={keyUp} onblur={() => (ed.spaceHeld = false)} ondragstart={(e) => e.preventDefault()} />

<main class:with-card={hasNative} style:--dock={panels.layersOpen ? "270px" : "0px"} style:--side={(card.raw && card.side) || (card.filePath && !card.folder) ? "250px" : "0px"}>
  <Toolbar />
  <OptionsBar />
  {#if hasNative && ed.core}<CardPanel />{/if}
  <ToolRail />
  <Canvas />
  <LayersPanel />
  {#if ed.menu && ed.menuLayer}<LayerMenu />{/if}
  <StatusBar />
</main>

<style>
  main {
    display: grid;
    grid-template: "header header header" auto "options options options" auto "rail stage aside" 1fr "footer footer footer" auto / 46px 1fr var(--dock);
    height: 100vh;
  }
  main.with-card {
    grid-template: "header header header header" auto "options options options options" auto "card rail stage aside" 1fr "footer footer footer footer" auto / var(--side) 46px 1fr var(--dock);
  }
  :global(img) { -webkit-user-drag: none; }
</style>
