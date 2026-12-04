<script lang="ts">
  import { commitText, typed } from "../state/document";
  import { capture, dpr, ed } from "../state/editor.svelte";
  import { caretAt, lineEdge, lineStep, points, selectionBoxes, toDrawn, toTyped, units, wordAt } from "../lib/textedit";

  // Typing into a text layer where it sits: the words change on the card as they are typed. Keys go
  // to a text box no one sees (so pasting, other keyboard layouts and accents work as anywhere);
  // the caret and the selection are drawn over the card's own letters, from where the core says
  // each character is. A click in the words moves the caret, a drag selects, a double-click selects
  // a word. Ctrl+Enter or a click outside keeps the words, Escape puts back what was there.

  let box = $state<HTMLTextAreaElement>();
  let selecting = false;
  const t = $derived(ed.typing!);
  const carets = $derived(t.carets);

  // ---- from document pixels to the screen -----------------------------------------------
  /** A point of the upright text where it shows, turned with the text, in the stage's CSS pixels. */
  function screen(x: number, y: number): [number, number] {
    if (carets?.turn) {
      const [degrees, ax, ay] = carets.turn;
      const r = (degrees * Math.PI) / 180;
      const [dx, dy] = [x - ax, y - ay];
      [x, y] = [ax + dx * Math.cos(r) - dy * Math.sin(r), ay + dx * Math.sin(r) + dy * Math.cos(r)];
    }
    return [((x - ed.view.x) * ed.view.scale) / dpr(), ((y - ed.view.y) * ed.view.scale) / dpr()];
  }
  const poly = (x: number, y: number, w: number, h: number) =>
    [screen(x, y), screen(x + w, y), screen(x + w, y + h), screen(x, y + h)].map((p) => p.join(",")).join(" ");

  /** A pointer's place as a document point. */
  function docPoint(e: PointerEvent | MouseEvent) {
    const r = ed.stage!.getBoundingClientRect();
    return { x: ed.view.x + ((e.clientX - r.left) * dpr()) / ed.view.scale, y: ed.view.y + ((e.clientY - r.top) * dpr()) / ed.view.scale };
  }

  const last = $derived(carets ? carets.x.length - 1 : 0);
  /** A place in what is typed, as a place in the drawn text (they differ where symbols are typed in braces). */
  const at = (i: number) => Math.max(0, Math.min(last, toDrawn(t.map, i)));
  /** A place in the drawn text (a click, a line's end) as a place in what is typed. */
  const typedAt = (drawn: number) => toTyped(t.map, drawn);
  const end = $derived([...t.text].length);
  /** The caret's line on screen. */
  const caret = $derived.by(() => {
    if (!carets) return null;
    const i = at(t.focus);
    const line = carets.lines[carets.line[i] ?? 0]!;
    const [x1, y1] = screen(carets.x[i]!, line.top);
    const [x2, y2] = screen(carets.x[i]!, line.bottom);
    return { x1, y1, x2, y2 };
  });
  const shaded = $derived(carets && t.anchor !== t.focus ? selectionBoxes(carets, at(t.anchor), at(t.focus)) : []);
  /** Where clicks land: the words and a margin around them, on screen. */
  const area = $derived.by(() => {
    if (!carets) return { left: 0, top: 0, width: 0, height: 0 };
    const xs = carets.x;
    const [x0, x1] = [Math.min(...xs), Math.max(...xs)];
    const [y0, y1] = [Math.min(...carets.lines.map((l) => l.top)), Math.max(...carets.lines.map((l) => l.bottom))];
    const corners = [screen(x0, y0), screen(x1, y0), screen(x0, y1), screen(x1, y1)];
    const pad = 14;
    const left = Math.min(...corners.map((c) => c[0])) - pad;
    const top = Math.min(...corners.map((c) => c[1])) - pad;
    return { left, top, width: Math.max(...corners.map((c) => c[0])) + pad - left, height: Math.max(...corners.map((c) => c[1])) + pad - top };
  });

  // ---- the hidden text box ------------------------------------------------------------------
  /** Put the selection into the text box, if it is not what it has. */
  function show() {
    if (!box) return;
    const v = box.value;
    const [a, b] = [Math.min(t.anchor, t.focus), Math.max(t.anchor, t.focus)];
    const [ua, ub] = [units(v, a), units(v, b)];
    const direction = t.focus < t.anchor ? "backward" : "forward";
    if (box.selectionStart !== ua || box.selectionEnd !== ub || (a !== b && box.selectionDirection !== direction)) box.setSelectionRange(ua, ub, direction);
  }
  /** Read the selection from the text box (after a key moved it). */
  function read() {
    if (!box || !ed.typing) return;
    const v = box.value;
    const [a, b] = [points(v, box.selectionStart), points(v, box.selectionEnd)];
    const back = box.selectionDirection === "backward";
    [ed.typing.anchor, ed.typing.focus] = back ? [b, a] : [a, b];
  }
  function moveTo(i: number, extend: boolean) {
    if (!ed.typing) return;
    ed.typing.focus = i;
    if (!extend) ed.typing.anchor = i;
  }
  $effect(() => {
    void [t.anchor, t.focus];
    show();
  });

  function start(node: HTMLTextAreaElement) {
    node.value = t.text;
    node.focus();
    show();
    ed.status = "Typing: a click outside or Ctrl+Enter keeps it · Escape puts back what was there";
  }

  function key(e: KeyboardEvent) {
    e.stopPropagation();
    // A name, a type line, a P/T, a cost and a credit line are one line: Enter is done.
    const single = t.kind === "field" || t.kind === "line" || t.field === "mana_cost";
    if (e.key === "Escape") {
      e.preventDefault();
      void commitText(false);
    } else if (e.key === "Enter" && (e.ctrlKey || e.metaKey || single)) {
      e.preventDefault();
      void commitText(true);
    } else if (carets && (e.key === "ArrowUp" || e.key === "ArrowDown")) {
      e.preventDefault();
      moveTo(typedAt(lineStep(carets, at(t.focus), e.key === "ArrowUp" ? -1 : 1)), e.shiftKey);
    } else if (carets && (e.key === "Home" || e.key === "End") && !e.ctrlKey) {
      e.preventDefault();
      moveTo(typedAt(lineEdge(carets, at(t.focus), e.key === "End")), e.shiftKey);
    } else {
      // Left, right, Ctrl+A and the rest move the box's own selection; read it once they have.
      setTimeout(read, 0);
    }
  }

  function blurred() {
    // Leaving the window (another program, a menu of the desktop) is not leaving the words.
    setTimeout(() => {
      if (document.hasFocus() && ed.typing && document.activeElement !== box) void commitText(true);
    }, 0);
  }

  // ---- the pointer on the words ---------------------------------------------------------------
  function down(e: PointerEvent) {
    if (e.button !== 0 || !carets) return;
    // Keep the keys in the text box.
    e.preventDefault();
    box?.focus();
    const p = docPoint(e);
    const i = typedAt(caretAt(carets, p.x, p.y));
    if (e.detail === 2) {
      const [a, b] = wordAt(t.text, i);
      ed.typing!.anchor = a;
      ed.typing!.focus = b;
      return;
    }
    if (e.detail >= 3) {
      ed.typing!.anchor = 0;
      ed.typing!.focus = end;
      return;
    }
    moveTo(i, e.shiftKey);
    selecting = true;
    capture(e.currentTarget as Element, e.pointerId);
  }
  function move(e: PointerEvent) {
    if (!selecting || !carets) return;
    const p = docPoint(e);
    moveTo(typedAt(caretAt(carets, p.x, p.y)), true);
  }
</script>

<svelte:window onfocus={() => ed.typing && box?.focus()} />

<textarea
  class="keys"
  bind:this={box}
  use:start
  style:left="{caret?.x1 ?? 0}px"
  style:top="{caret?.y1 ?? 0}px"
  spellcheck="false"
  autocomplete="off"
  aria-label="The words of {t.name}"
  oninput={(e) => {
    typed(e.currentTarget.value);
    read();
  }}
  onkeydown={key}
  onblur={blurred}
></textarea>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  class="words"
  style:left="{area.left}px"
  style:top="{area.top}px"
  style:width="{area.width}px"
  style:height="{area.height}px"
  onpointerdown={down}
  onpointermove={move}
  onpointerup={() => (selecting = false)}
  ondblclick={(e) => e.stopPropagation()}
></div>

<svg class="marks" aria-hidden="true">
  {#each shaded as b}<polygon class="shade" points={poly(b.x, b.y, b.width, b.height)} />{/each}
  {#if caret && t.anchor === t.focus}
    {#key `${t.focus}:${t.text.length}`}
      <line class="caret" x1={caret.x1} y1={caret.y1} x2={caret.x2} y2={caret.y2} />
    {/key}
  {/if}
</svg>

<style>
  /* Takes the keys; no one sees it. It sits at the caret so the desktop's input methods show their box there. */
  .keys { position: absolute; width: 1px; height: 1em; padding: 0; border: 0; opacity: 0; resize: none; overflow: hidden; white-space: pre; pointer-events: none; z-index: 2; }
  .words { position: absolute; cursor: text; z-index: 2; outline: 1px dashed var(--guide); outline-offset: -6px; }
  .marks { position: absolute; inset: 0; width: 100%; height: 100%; pointer-events: none; z-index: 3; overflow: visible; }
  .shade { fill: var(--accent); fill-opacity: 0.35; }
  .caret { stroke: #fff; stroke-width: 2; mix-blend-mode: difference; animation: blink 1.06s steps(1) infinite; }
  @keyframes blink { 50% { opacity: 0; } }
</style>
