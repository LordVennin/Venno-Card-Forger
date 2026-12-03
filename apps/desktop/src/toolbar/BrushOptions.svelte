<script lang="ts">
  import ColorPicker from "../ui/ColorPicker.svelte";
  import Slider from "../ui/Slider.svelte";
  import { ed } from "../state/editor.svelte";
  import { pickOnce } from "../state/input";

  const percent = (v: number) => `${Math.round(v * 100)}%`;

  /** Draw a loaded patch into its little canvas in the toolbar. */
  function drawPatch(node: HTMLCanvasElement, patch: { side: number; rgba: Uint8Array }) {
    const draw = (p: { side: number; rgba: Uint8Array }) => {
      node.width = node.height = p.side;
      node.getContext("2d")?.putImageData(new ImageData(new Uint8ClampedArray(p.rgba), p.side, p.side), 0, 0);
    };
    draw(patch);
    return { update: draw };
  }
</script>

<!-- The brush's settings: size and hardness, then the mixer's, the smudge's or the brush's own. -->
<Slider label="Size" title="Brush size in document pixels ([ and ])" min={1} max={800} bind:value={ed.size} />
<Slider label="Hardness" min={0} max={1} step={0.05} bind:value={ed.hardness} format={percent} />
{#if ed.tool === "paint" && ed.mixing && !ed.erase}
  <span class="mixer-load" title={ed.mixerPatch ? "The brush is loaded with this part of the card" : "The brush paints its color; Alt+click the card or Load to load it with part of the card"}>
    {#if ed.mixerPatch}<canvas class="patch" width={ed.mixerPatch.side} height={ed.mixerPatch.side} use:drawPatch={ed.mixerPatch}></canvas>{:else}<ColorPicker value={ed.color} title="Mixer brush color" oninput={(c) => (ed.color = c)} onpick={pickOnce} />{/if}
  </span>
  <button class:active={ed.loadingMixer} onclick={() => ((ed.loadingMixer = !ed.loadingMixer), (ed.status = ed.loadingMixer ? "Click the card to load the brush with that part of it (Alt+click does this any time)" : ""))} title="Load the brush with part of the card: click where (or Alt+click the card)">Load</button>
  <button disabled={!ed.mixerPatch} onclick={() => (ed.core?.clearMixer(), (ed.mixerPatch = null))} title="Empty the brush: it paints its color again">Clean</button>
  <Slider label="Wet" title="How much of the color it picks up it keeps carrying: higher makes longer streaks" min={0} max={1} step={0.01} bind:value={ed.wet} format={percent} />
  <Slider label="Load" title="How much paint the brush holds: lower runs dry sooner" min={0} max={1} step={0.01} bind:value={ed.paintLoad} format={percent} />
  <Slider label="Mix" title="How much of what it lays down is the color picked up, rather than its own paint" min={0} max={1} step={0.01} bind:value={ed.mix} format={percent} />
  <Slider label="Flow" title="How strongly each dab lays paint down" min={0.05} max={1} step={0.05} bind:value={ed.opacity} format={percent} />
{:else if ed.tool === "paint" && ed.smudging && !ed.erase}
  <Slider label="Strength" title="How far the colors are dragged: higher carries them further along the stroke" min={0.05} max={0.98} step={0.01} bind:value={ed.strength} format={percent} />
{:else}
  <Slider label="Opacity" min={0.05} max={1} step={0.05} bind:value={ed.opacity} format={percent} />
  <ColorPicker value={ed.color} title="Brush color" disabled={ed.erase} oninput={(c) => (ed.color = c)} onpick={pickOnce} />
{/if}

<style>
  .mixer-load { display: inline-flex; align-items: center; }
  .patch { width: 24px; height: 24px; border: 1px solid var(--border-strong); border-radius: var(--radius); image-rendering: auto; }
</style>
