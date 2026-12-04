<script lang="ts">
  import Slider from "../ui/Slider.svelte";
  import { ed } from "../state/editor.svelte";
  import BrushTip from "./BrushTip.svelte";

  const KINDS = [
    { kind: "blur", name: "Blur", title: "Soften what is under the brush" },
    { kind: "sharpen", name: "Sharpen", title: "Crisp up the edges under the brush (gently: it builds up)" },
    { kind: "dodge", name: "Dodge", title: "Lighten the middle tones (black and white stay)" },
    { kind: "burn", name: "Burn", title: "Darken the middle tones (black and white stay)" },
  ] as const;
</script>

<!-- Blur, sharpen, dodge and burn: which, the brush, and how strongly each dab works. -->
<div class="modes" role="group" aria-label="What the brush does">
  {#each KINDS as k (k.kind)}
    <button class:active={ed.toneKind === k.kind} aria-pressed={ed.toneKind === k.kind} title={k.title} onclick={() => (ed.toneKind = k.kind)}>{k.name}</button>
  {/each}
</div>
<BrushTip />
<Slider label="Strength" title="How much each dab changes: low builds up gently as you go over it again" min={0.02} max={1} step={0.01} bind:value={ed.toneStrength} percent />

<style>
  .modes { display: flex; }
  .modes button { border-radius: 0; }
  .modes button:first-child { border-radius: var(--radius) 0 0 var(--radius); }
  .modes button:last-child { border-radius: 0 var(--radius) var(--radius) 0; }
  .modes button.active { background: var(--grad-pressed); box-shadow: var(--bevel-in); color: var(--accent-hi); }
</style>
