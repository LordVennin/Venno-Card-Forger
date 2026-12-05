<script lang="ts">
  import { ed } from "./state/editor.svelte";

  // The keys and clicks that matter for the tool in hand, then those that work with any tool.
  const HINTS = {
    move: "Click picks a layer · drag moves it · Ctrl-drag takes what is under the pointer · arrows nudge · double-click text to edit",
    select: "Shift adds · Ctrl takes away · Ctrl+D lets go · Delete erases inside",
    brush: "[ and ] change the size · paints on a layer of its own",
    mixer: "Ctrl+click loads the brush from the card · [ and ] change the size",
    smudge: "[ and ] change the size · smudges on a layer of its own",
    eraser: "[ and ] change the size · Restore brings back what was erased",
    magic: "Click a color on the selected layer to erase it",
    heal: "Brush over a mark on the selected picture · [ and ] change the size",
    pick: "Click the card to take its color",
    tone: "Brush over the card · on a layer of its own above the selected one · [ and ] size the brush",
    shape: "Drag out a shape · Shift: equal sides · it is a layer of its own",
    gradient: "Drag from start to end · Shift: eighths of a turn · over the selection, or the whole card",
    fxarea: "Paint where the selected layer's effects show, or are hidden · the layer itself is not changed · [ and ] change the size",
  } as const;

  // Missing fonts are said once, by font, not once for every text layer that uses them.
  const notes = $derived.by(() => {
    const fonts = new Set<string>();
    const other: string[] = [];
    for (const w of ed.history.warnings) {
      const font = /needs the font "([^"]+)", which is not loaded/.exec(w)?.[1];
      if (font) fonts.add(font);
      else other.push(w);
    }
    const all = ed.history.warnings.join("\n");
    const lines = fonts.size ? [`Fonts not loaded: ${[...fonts].join(", ")} (Settings › Fonts)`] : [];
    return { lines: [...lines, ...other.slice(0, 2), ...(other.length > 2 ? [`and ${other.length - 2} more`] : [])], all };
  });
</script>

<!-- What just happened, warnings from the core, and hints for the tool in hand. (Timings are in their tab under the layers.) -->
<footer>
  <span>{ed.status}</span>
  {#each notes.lines as line}<span class="warning" title={notes.all}>{line}</span>{/each}
  <span class="hint">{HINTS[ed.hand]} · wheel zooms · Alt+wheel sizes the brush · Space-drag pans · Ctrl+Z undoes</span>
</footer>

<style>
  footer {
    grid-area: footer;
    display: flex;
    flex-wrap: wrap;
    gap: 4px 16px;
    padding: 4px 12px;
    font-size: 12px;
    color: var(--text-dim);
    background: var(--grad-bar);
    border-top: 1px solid var(--edge);
    box-shadow: inset 0 1px 0 var(--hi);
    font-variant-numeric: tabular-nums;
  }
  .hint { margin-left: auto; color: var(--text-faint); }
</style>
