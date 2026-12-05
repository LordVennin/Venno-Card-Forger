<script lang="ts">
  import Icon from "../ui/Icon.svelte";
  import { ed } from "../state/editor.svelte";
  import BrushOptions from "./BrushOptions.svelte";
  import EraserOptions from "./EraserOptions.svelte";
  import HealOptions from "./HealOptions.svelte";
  import ShapeOptions from "./ShapeOptions.svelte";
  import ToneOptions from "./ToneOptions.svelte";
  import FxAreaOptions from "./FxAreaOptions.svelte";
  import GradientOptions from "./GradientOptions.svelte";
  import MagicOptions from "./MagicOptions.svelte";
  import MixerOptions from "./MixerOptions.svelte";
  import SelectionActions from "./SelectionActions.svelte";
  import SelectOptions from "./SelectOptions.svelte";
  import SmudgeOptions from "./SmudgeOptions.svelte";

  // The options bar: the tool in hand and only its settings, in one row of fixed height, and
  // what can be done with the selection on the right while there is one.
  const NAMES = { move: "Move", select: "Select", brush: "Brush", mixer: "Mixer brush", smudge: "Smudge", eraser: "Eraser", magic: "Magic eraser", heal: "Spot healing", pick: "Eyedropper", shape: "Shape", gradient: "Gradient", tone: "Tone", fxarea: "Effect area" } as const;

  // The selection's actions fold into one button when the row has too little room for them. Their
  // full width is remembered from when they were last shown whole, so the choice does not flicker.
  let barWidth = $state(0);
  let optionsWidth = $state(0);
  let actionsWidth = $state(0);
  let wholeWidth = $state(0);
  $effect(() => {
    if (actionsWidth) wholeWidth = actionsWidth;
  });
  const folded = $derived(!!ed.sel && wholeWidth > 0 && optionsWidth + wholeWidth + 48 > barWidth);
</script>

<div class="options" bind:clientWidth={barWidth}>
  <div class="clip">
    <div class="tool" bind:offsetWidth={optionsWidth}>
      <span class="name"><Icon name={ed.hand} size={16} />{NAMES[ed.hand]}</span>
      {#if ed.hand === "move"}
        <span class="note">Drag to move the selected layer · its corners scale it · the round handle turns it</span>
      {:else if ed.hand === "select"}<SelectOptions />
      {:else if ed.hand === "brush"}<BrushOptions />
      {:else if ed.hand === "mixer"}<MixerOptions />
      {:else if ed.hand === "smudge"}<SmudgeOptions />
      {:else if ed.hand === "eraser"}<EraserOptions />
      {:else if ed.hand === "magic"}<MagicOptions />
      {:else if ed.hand === "heal"}<HealOptions />
      {:else if ed.hand === "tone"}<ToneOptions />
      {:else if ed.hand === "fxarea"}<FxAreaOptions />
      {:else if ed.hand === "shape"}<ShapeOptions />
      {:else if ed.hand === "gradient"}<GradientOptions />
      {:else if ed.hand === "pick"}
        <span class="note">Click the card to take its color for the brush</span>
      {/if}
    </div>
  </div>
  {#if ed.sel}
    {#if folded}<SelectionActions folded />{:else}<div class="whole" bind:offsetWidth={actionsWidth}><SelectionActions /></div>{/if}
  {/if}
</div>

<style>
  .options {
    grid-area: options;
    display: flex;
    align-items: center;
    gap: 10px;
    height: 36px;
    padding: 0 12px;
    box-sizing: border-box;
    background: var(--bg-bar);
    border-bottom: 1px solid var(--edge);
    box-shadow: inset 0 1px 0 var(--hi);
    font-size: 13px;
    white-space: nowrap;
    min-width: 0;
    /* Tighter labels and boxes. */
    --label-gap: 4px;
    --field-pad: 3px 6px;
    --slider-width: 60px;
  }
  /* What does not fit is cut off rather than wrapped onto another row. */
  .clip { flex: 1; min-width: 0; overflow: hidden; }
  .tool { display: flex; align-items: center; gap: 10px; width: max-content; }
  .name { display: flex; align-items: center; gap: 6px; font-weight: 600; padding-right: 4px; }
  .name :global(svg) { color: var(--accent-hi); }
  .whole { flex: none; margin-left: auto; }
</style>
