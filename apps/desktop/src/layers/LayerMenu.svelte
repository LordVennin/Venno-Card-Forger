<script lang="ts">
  import Menu from "../ui/Menu.svelte";
  import MenuItem from "../ui/MenuItem.svelte";
  import { copyEffects, duplicateSelected, editText, flipSelected, pasteEffects, removeSelected, step, toggle } from "../state/document";
  import { fx } from "../state/effects.svelte";
  import { ed } from "../state/editor.svelte";

  // The menu a right-click on a layer's row opens. The right-click selected the layer.
  const menu = $derived(ed.menu!);
  const layer = $derived(ed.menuLayer!);
  const close = () => (ed.menu = null);

  /** Do one of the menu's actions on its layer. */
  function fromMenu(action: () => unknown) {
    close();
    action();
  }
</script>

<Menu x={menu.x} y={menu.y} onclose={close}>
  <MenuItem onclick={() => fromMenu(duplicateSelected)} keys="Ctrl+J">Duplicate layer</MenuItem>
  <MenuItem onclick={() => fromMenu(() => toggle(layer))}>{layer.visible ? "Hide" : "Show"}</MenuItem>
  <MenuItem onclick={() => fromMenu(() => step(1))} keys="Ctrl+]">Move up</MenuItem>
  <MenuItem onclick={() => fromMenu(() => step(-1))} keys="Ctrl+[">Move down</MenuItem>
  {#if layer.kind === "text"}<MenuItem onclick={() => fromMenu(() => editText(layer.id))}>Type on the canvas</MenuItem>{/if}
  {#if layer.kind !== "text" && layer.kind !== "adjustment"}<MenuItem onclick={() => fromMenu(() => flipSelected(true))}>Flip left to right</MenuItem>{/if}
  <MenuItem disabled={!layer.effects?.length} onclick={() => fromMenu(copyEffects)}>Copy effects</MenuItem>
  <MenuItem disabled={!fx.copied} onclick={() => fromMenu(pasteEffects)}>Paste effects</MenuItem>
  <MenuItem onclick={() => fromMenu(removeSelected)} keys="Del" danger>Delete layer</MenuItem>
</Menu>
