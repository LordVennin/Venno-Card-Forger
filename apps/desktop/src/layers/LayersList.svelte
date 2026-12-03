<script lang="ts">
  import { untrack } from "svelte";
  import { editText, fold, groupsAround, moveLayer, select, toggle } from "../state/document";
  import { ed } from "../state/editor.svelte";

  // The layers, top first. Groups are folded and open where they are needed: by their triangle,
  // when one of their layers is selected, and when a dragged row rests on them. Rows are dragged to
  // reorder them, with plain pointer events, because the desktop window keeps the browser's own
  // drag and drop for itself. The panel that scrolls is `scroller`.
  let { scroller }: { scroller: HTMLElement | undefined } = $props();

  // A layer selected anywhere (a click on the card, a search) has its groups opened, so its row shows.
  $effect(() => {
    if (!ed.active || !ed.doc) return;
    const around = groupsAround(ed.active);
    untrack(() => {
      if (around.some((id) => !ed.expanded.has(id))) ed.expanded = new Set([...ed.expanded, ...around]);
    });
  });

  // A press on a row becomes a drag once the pointer has moved a little; until then it is a
  // click, which selects. The moves and the release are listened for on the window, so the
  // drag carries on wherever the pointer goes, and the list scrolls when it nears an edge.
  let pressed: { id: string; x: number; y: number } | null = null;
  let scrolling = 0;

  let opening: string | null = null;
  let openTimer: ReturnType<typeof setTimeout> | undefined;

  function rowDown(e: PointerEvent, id: string) {
    // Not from the tick box or a group's triangle, and not with a button other than the main one.
    if (e.button !== 0 || (e.target as HTMLElement).closest("input, .twisty")) return;
    pressed = { id, x: e.clientX, y: e.clientY };
    window.addEventListener("pointermove", rowMove);
    window.addEventListener("pointerup", rowUp, { once: true });
    window.addEventListener("pointercancel", rowUp, { once: true });
  }

  function rowMove(e: PointerEvent) {
    if (!pressed) return;
    if (!ed.dragged) {
      if (Math.hypot(e.clientX - pressed.x, e.clientY - pressed.y) < 5) return;
      ed.dragged = pressed.id;
      document.getSelection()?.removeAllRanges();
    }
    e.preventDefault();
    ed.dropAt = rowUnder(e);
    // Resting on the lower half of a closed group opens it, so a layer can be dropped deep inside.
    const resting = ed.dropAt?.where === "inside" && !ed.expanded.has(ed.dropAt.id) ? ed.dropAt.id : null;
    if (resting !== opening) {
      clearTimeout(openTimer);
      opening = resting;
      if (resting) openTimer = setTimeout(() => ed.dragged && opening === resting && (ed.expanded = new Set([...ed.expanded, resting])), 600);
    }
    // Near the top or bottom of the panel: scroll, faster the nearer the edge.
    cancelAnimationFrame(scrolling);
    const panel = scroller?.getBoundingClientRect();
    if (!panel || !scroller) return;
    const speed = e.clientY < panel.top + 40 ? -(panel.top + 40 - e.clientY) / 3 : e.clientY > panel.bottom - 40 ? (e.clientY - (panel.bottom - 40)) / 3 : 0;
    if (!speed) return;
    const [x, y] = [e.clientX, e.clientY];
    const scroll = () => {
      if (!ed.dragged || !scroller) return;
      scroller.scrollTop += Math.max(-24, Math.min(24, speed));
      ed.dropAt = rowUnder({ clientX: x, clientY: y } as PointerEvent);
      scrolling = requestAnimationFrame(scroll);
    };
    scrolling = requestAnimationFrame(scroll);
  }

  function rowUp() {
    window.removeEventListener("pointermove", rowMove);
    window.removeEventListener("pointerup", rowUp);
    window.removeEventListener("pointercancel", rowUp);
    cancelAnimationFrame(scrolling);
    clearTimeout(openTimer);
    opening = null;
    pressed = null;
    if (ed.dragged) {
      // The click that ends a drag is not a click on the row.
      suppressClick = true;
      setTimeout(() => (suppressClick = false), 0);
      dropLayer();
    }
  }
  let suppressClick = false;

  function rowUnder(e: PointerEvent): { id: string; where: "above" | "below" | "inside" } | null {
    const row = (document.elementFromPoint(e.clientX, e.clientY) as HTMLElement | null)?.closest<HTMLElement>("li[data-layer]");
    if (!row || row.dataset.layer === ed.dragged) return null;
    const r = row.getBoundingClientRect();
    const lower = e.clientY > r.top + r.height / 2;
    // The lower half of a group's row means "into the group".
    return { id: row.dataset.layer!, where: lower ? (row.dataset.kind === "group" ? "inside" : "below") : "above" };
  }

  /** Put the dragged layer where it was dropped. */
  function dropLayer() {
    const [id, at] = [ed.dragged, ed.dropAt];
    ed.dragged = null;
    ed.dropAt = null;
    if (id && at) moveLayer(id, at.id, at.where);
  }
</script>

<ul>
  {#each ed.layers as { layer, depth } (layer.id)}
    <li
      style:padding-left="{depth * 14}px"
      class:hidden={!layer.visible}
      class:selected={layer.id === ed.active}
      data-layer={layer.id}
      data-kind={layer.kind}
      class:lifted={ed.dragged === layer.id}
      class:drop-above={ed.dropAt?.id === layer.id && ed.dropAt.where === "above"}
      class:drop-below={ed.dropAt?.id === layer.id && ed.dropAt.where === "below"}
      class:drop-inside={ed.dropAt?.id === layer.id && ed.dropAt.where === "inside"}
      onpointerdown={(e) => rowDown(e, layer.id)}
      oncontextmenu={(e) => {
        e.preventDefault();
        select(layer.id);
        ed.menu = { x: e.clientX, y: e.clientY, id: layer.id };
      }}
    >
      <span class="grip" title="Drag a row to another place in the list: onto the top half of a row to go above it, the bottom half to go below (or into a group; rest there to open it)">⠿</span>
      {#if layer.kind === "group"}
        <button class="twisty" onclick={(e) => fold(layer, e.altKey)} title={ed.expanded.has(layer.id) ? "Close the group (Alt: and every group in it)" : "Open the group (Alt: and every group in it)"} aria-expanded={ed.expanded.has(layer.id)}>{ed.expanded.has(layer.id) ? "▾" : "▸"}</button>
      {:else}
        <span class="twisty-space"></span>
      {/if}
      <input type="checkbox" checked={layer.visible} onchange={() => toggle(layer)} title="Visible" />
      <button class="name" onclick={() => !suppressClick && select(layer.id)} ondblclick={() => editText(layer.id)} title={layer.kind === "text" ? "Double-click to edit the text" : "Select this layer"}>
        {layer.name}
        <small>{layer.kind === "group" ? `group · ${layer.children.length}` : layer.kind}{layer.clip ? " · clipped" : ""}</small>
      </button>
    </li>
  {/each}
</ul>

<style>
  button {
    background: #3a3d43;
    color: inherit;
    border: 1px solid #50545c;
    border-radius: 4px;
    padding: 4px 10px;
    font: inherit;
  }
  .grip { cursor: grab; color: #6d7078; padding: 0 2px; user-select: none; }
  .twisty { background: none; border: none; color: #b5b7bd; padding: 0; width: 14px; flex: none; cursor: pointer; font-size: 11px; line-height: 1; }
  .twisty-space { width: 14px; flex: none; }
  :global(aside) ul li { touch-action: none; user-select: none; -webkit-user-select: none; }
  li.lifted { opacity: 0.45; }
  li.drop-above { box-shadow: 0 -2px 0 #5b9dff; }
  li.drop-below { box-shadow: 0 2px 0 #5b9dff; }
  li.drop-inside { outline: 2px solid #5b9dff; outline-offset: -2px; }
  ul { list-style: none; margin: 0 0 12px; padding: 0; font-size: 13px; }
  li { display: flex; align-items: center; gap: 4px; padding-block: 1px; border-radius: 4px; }
  li.selected { background: #3d4270; }
  li.hidden .name { color: #777; }
  .name { flex: 1; text-align: left; background: none; border: none; padding: 2px 4px; }
  small { color: #777; margin-left: 4px; }
</style>
