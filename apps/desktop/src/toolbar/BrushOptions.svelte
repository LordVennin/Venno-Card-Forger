<script lang="ts">
  import ColorPicker from "../ui/ColorPicker.svelte";
  import { ed } from "../state/editor.svelte";
  import { pickOnce } from "../state/input";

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
<label title="Brush size in document pixels ([ and ])">Size <input type="range" min="1" max="800" bind:value={ed.size} /> <output>{ed.size}</output></label>
<label>Hardness <input type="range" min="0" max="1" step="0.05" bind:value={ed.hardness} /> <output>{Math.round(ed.hardness * 100)}%</output></label>
{#if ed.tool === "paint" && ed.mixing && !ed.erase}
  <span class="mixer-load" title={ed.mixerPatch ? "The brush is loaded with this part of the card" : "The brush paints its color; Alt+click the card or Load to load it with part of the card"}>
    {#if ed.mixerPatch}<canvas class="patch" width={ed.mixerPatch.side} height={ed.mixerPatch.side} use:drawPatch={ed.mixerPatch}></canvas>{:else}<ColorPicker value={ed.color} title="Mixer brush color" oninput={(c) => (ed.color = c)} onpick={pickOnce} />{/if}
  </span>
  <button class:active={ed.loadingMixer} onclick={() => ((ed.loadingMixer = !ed.loadingMixer), (ed.status = ed.loadingMixer ? "Click the card to load the brush with that part of it (Alt+click does this any time)" : ""))} title="Load the brush with part of the card: click where (or Alt+click the card)">Load</button>
  <button disabled={!ed.mixerPatch} onclick={() => (ed.core?.clearMixer(), (ed.mixerPatch = null))} title="Empty the brush: it paints its color again">Clean</button>
  <label title="How much of the color it picks up it keeps carrying: higher makes longer streaks">Wet <input type="range" min="0" max="1" step="0.01" bind:value={ed.wet} /> <output>{Math.round(ed.wet * 100)}%</output></label>
  <label title="How much paint the brush holds: lower runs dry sooner">Load <input type="range" min="0" max="1" step="0.01" bind:value={ed.paintLoad} /> <output>{Math.round(ed.paintLoad * 100)}%</output></label>
  <label title="How much of what it lays down is the color picked up, rather than its own paint">Mix <input type="range" min="0" max="1" step="0.01" bind:value={ed.mix} /> <output>{Math.round(ed.mix * 100)}%</output></label>
  <label title="How strongly each dab lays paint down">Flow <input type="range" min="0.05" max="1" step="0.05" bind:value={ed.opacity} /> <output>{Math.round(ed.opacity * 100)}%</output></label>
{:else if ed.tool === "paint" && ed.smudging && !ed.erase}
  <label title="How far the colors are dragged: higher carries them further along the stroke">Strength <input type="range" min="0.05" max="0.98" step="0.01" bind:value={ed.strength} /> <output>{Math.round(ed.strength * 100)}%</output></label>
{:else}
  <label>Opacity <input type="range" min="0.05" max="1" step="0.05" bind:value={ed.opacity} /> <output>{Math.round(ed.opacity * 100)}%</output></label>
  <ColorPicker value={ed.color} title="Brush color" disabled={ed.erase} oninput={(c) => (ed.color = c)} onpick={pickOnce} />
{/if}

<style>
  label { display: flex; align-items: center; gap: 4px; color: #b5b7bd; }
  input[type="range"] { width: 70px; }
  output { min-width: 2.6em; color: #e6e6e6; font-variant-numeric: tabular-nums; }
  button {
    background: #3a3d43;
    color: inherit;
    border: 1px solid #50545c;
    border-radius: 4px;
    padding: 4px 10px;
    font: inherit;
  }
  button.active { background: #5865f2; border-color: #5865f2; }
  button:disabled { opacity: 0.4; }
  /* As the canvas rule in the app's stylesheet had it, before the toolbar was a component of its own. */
  canvas { position: absolute; inset: 0; width: 100%; height: 100%; touch-action: none; cursor: crosshair; user-select: none; -webkit-user-select: none; -webkit-user-drag: none; }
  .mixer-load { display: inline-flex; align-items: center; }
  .patch { width: 24px; height: 24px; border: 1px solid #6b6f78; border-radius: 4px; image-rendering: auto; }
</style>
