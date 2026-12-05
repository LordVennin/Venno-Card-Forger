<script lang="ts">
  import ColorPicker from "../ui/ColorPicker.svelte";
  import Icon, { type IconName } from "../ui/Icon.svelte";
  import { hasNative } from "../lib/native";
  import { newText } from "../state/document";
  import { ed, type Hand } from "../state/editor.svelte";
  import { chooseTool, pickOnce } from "../state/input";

  // The tools, in a column beside the canvas, in groups: moving and selecting; painting and
  // erasing; healing, picking a color and adding text. The brush color is at the bottom.
  type Entry = { hand: Hand; name: string; title: string; icon: IconName; native?: boolean };
  const groups: Entry[][] = [
    [
      { hand: "move", name: "Move", icon: "move", title: "Move and scale layers (V)" },
      { hand: "select", name: "Select", icon: "select", title: "Select part of the card (M): a rectangle, freehand, or by color. Shift adds to the selection, Ctrl takes away." },
    ],
    [
      { hand: "brush", name: "Brush", icon: "brush", title: "Brush (B)" },
      { hand: "mixer", name: "Mixer", icon: "mixer", title: "Mixer brush (X): Ctrl+click the card to load the brush with that part of it, then paint with it, mixed with the colors already there. Works on a layer of its own just above the selected one." },
      { hand: "smudge", name: "Smudge", icon: "smudge", title: "Smudge (R): drag the colors under the brush along, as with a finger in wet paint. Works on a layer of its own just above the selected one, so the picture underneath is never changed." },
      { hand: "tone", name: "Blur, sharpen, dodge and burn", icon: "tone", title: "Blur, sharpen, dodge and burn (O): soften or crisp up what is under the brush, or lighten or darken its middle tones. Works on a layer of its own just above the selected one, so the picture underneath is never changed." },
      { hand: "fxarea", name: "Effect area", icon: "fxarea", title: "Effect area (K): paint where the selected layer's effects (its shadow, glow or stroke) show, or where they are hidden, without touching the layer. For a shadow from only the part of a character that pops out over the frame." },
      { hand: "eraser", name: "Eraser", icon: "eraser", title: "Eraser (E)" },
      { hand: "magic", name: "Magic eraser", icon: "magic", title: "Magic eraser (W): click a color on the selected layer to erase that color where it touches the click. For cutting a character out of its background." },
    ],
    [
      { hand: "heal", name: "Heal", icon: "heal", native: true, title: "Spot healing (J): brush over a mark, a signature or a speck on the selected picture, and it is made again from what is around it, on a layer of its own" },
      { hand: "pick", name: "Eyedropper", icon: "pick", title: "Take the brush color from the picture (I)" },
    ],
    [
      { hand: "shape", name: "Shape", icon: "shape", title: "Shape (U): drag out a rectangle or an ellipse in the brush color, as a layer of its own. Shift: a square or a circle." },
      { hand: "gradient", name: "Gradient", icon: "gradient", title: "Gradient (G): drag from where the brush color starts to where it ends, over the selection or the whole card, as a layer of its own. Shift keeps to eighths of a turn." },
    ],
  ];
</script>

<nav class="rail" aria-label="Tools">
  {#each groups as group, g}
    {#if g}<hr />{/if}
    {#each group.filter((t) => !t.native || hasNative) as t (t.hand)}
      <button class:active={ed.hand === t.hand} onclick={() => chooseTool(t.hand)} title={t.title} aria-label={t.name} aria-pressed={ed.hand === t.hand}><Icon name={t.icon} /></button>
    {/each}
  {/each}
  <button onclick={newText} disabled={ed.busy} title="New text layer (T)" aria-label="New text layer"><Icon name="text" /></button>
  <div class="color"><ColorPicker value={ed.color} title="Brush color" beside oninput={(c) => (ed.color = c)} onpick={pickOnce} /></div>
</nav>

<style>
  .rail { grid-area: rail; display: flex; flex-direction: column; align-items: center; gap: 3px; padding: 8px 0; background: var(--bg-panel); border-right: 1px solid var(--edge); box-shadow: var(--bevel-out); min-height: 0; overflow: hidden auto; }
  button { position: relative; width: 34px; height: 34px; padding: 0; display: grid; place-items: center; background: none; border-color: transparent; box-shadow: none; color: var(--text-label); flex: none; }
  button:hover:not(:disabled) { background: var(--grad-control); border-color: var(--border); box-shadow: var(--bevel-out); color: var(--text); }
  /* The tool in hand is pressed in, with a bar of the accent beside it. */
  button.active, button.active:hover:not(:disabled) { background: var(--grad-pressed); border-color: var(--border); box-shadow: var(--bevel-in); color: var(--accent-hi); }
  button.active::before { content: ""; position: absolute; left: -7px; top: 7px; bottom: 7px; width: 3px; border-radius: 0 2px 2px 0; background: var(--accent); }
  hr { width: 24px; border: none; border-top: 1px solid var(--border); box-shadow: 0 1px 0 var(--hi); margin: 4px 0; flex: none; }
  .color { margin-top: auto; padding-top: 8px; }
</style>
