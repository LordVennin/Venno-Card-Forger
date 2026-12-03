<script lang="ts">
  import { duplicateSelected, editText, removeSelected, step, toggle } from "../state/document";
  import { ed } from "../state/editor.svelte";

  // The menu a right-click on a layer's row opens. The right-click selected the layer.
  const menu = $derived(ed.menu!);
  const layer = $derived(ed.menuLayer!);

  /** Do one of the menu's actions on its layer. */
  function fromMenu(action: () => unknown) {
    ed.menu = null;
    action();
  }
</script>

<div class="menu" style:left="{Math.min(menu.x, window.innerWidth - 190)}px" style:top="{Math.min(menu.y, window.innerHeight - 190)}px" role="menu">
  <button role="menuitem" onclick={() => fromMenu(duplicateSelected)}>Duplicate layer <kbd>Ctrl+J</kbd></button>
  <button role="menuitem" onclick={() => fromMenu(() => toggle(layer))}>{layer.visible ? "Hide" : "Show"}</button>
  <button role="menuitem" onclick={() => fromMenu(() => step(1))}>Move up <kbd>Ctrl+]</kbd></button>
  <button role="menuitem" onclick={() => fromMenu(() => step(-1))}>Move down <kbd>Ctrl+[</kbd></button>
  {#if layer.kind === "text"}<button role="menuitem" onclick={() => fromMenu(() => editText(layer.id))}>Edit the text…</button>{/if}
  <button role="menuitem" class="danger" onclick={() => fromMenu(removeSelected)}>Delete layer <kbd>Del</kbd></button>
</div>

<style>
  button {
    background: #3a3d43;
    color: inherit;
    border: 1px solid #50545c;
    border-radius: 4px;
    padding: 4px 10px;
    font: inherit;
  }
  .menu { position: fixed; z-index: 10; min-width: 170px; display: flex; flex-direction: column; padding: 4px; background: #2b2d31; border: 1px solid #50545c; border-radius: 6px; box-shadow: 0 6px 18px rgba(0, 0, 0, 0.5); font-size: 13px; }
  .menu button { display: flex; justify-content: space-between; gap: 16px; background: none; border: none; border-radius: 4px; padding: 5px 8px; text-align: left; }
  .menu button:hover { background: #3d4270; }
  .menu button.danger:hover { background: #7a2e2e; }
  .menu kbd { color: #8a8d94; font: inherit; font-size: 11px; }
</style>
