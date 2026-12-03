<script lang="ts">
  import type { Layer } from "@cardsmith/doc";
  import ColorPicker from "../ui/ColorPicker.svelte";
  import Slider from "../ui/Slider.svelte";
  import { hasNative, native } from "../lib/native";
  import { duplicateSelected, editText, EFFECT_NAMES, removeSelected, setEffect, setProp, step } from "../state/document";
  import { ed, hex, rgb } from "../state/editor.svelte";
  import { upscaleSelected } from "../state/pictures";

  // The selected layer's properties: opacity and blend, its text or color, its name, its picture's
  // size (with upscaling), clipping, locking, masks and effects, and moving, copying and deleting it.
  let { layer: selected }: { layer: Layer } = $props();
</script>

<div class="props">
  <Slider label="Opacity" min={0} max={1} step={0.01} value={selected.opacity} format={(v) => `${Math.round(v * 100)}%`} onchange={(v) => setProp({ opacity: v }, "Opacity")} />
  <label
    >Blend
    <select value={selected.blend} onchange={(e) => setProp({ blend: e.currentTarget.value }, "Blend mode")}>
      {#each ["normal", "multiply", "screen", "overlay", "softLight", "linearLight", "luminosity"] as mode}<option value={mode}>{mode}</option>{/each}
    </select>
  </label>
  {#if selected.kind === "text"}
    {@const text = selected}
    <label
      >Font
      <select value={text.style.font} onchange={(e) => setProp({ style: { ...text.style, font: e.currentTarget.value } }, "Font")}>
        {#each ed.fonts as font}<option value={font}>{font}</option>{/each}
      </select>
    </label>
    <label>
      Size <input class="number" type="number" min="1" value={Math.round(text.style.size)} onchange={(e) => setProp({ style: { ...text.style, size: Math.max(1, Number(e.currentTarget.value)) } }, "Text size")} />
      <ColorPicker value={hex(text.style.color)} title="Text color" onchange={(c) => setProp({ style: { ...text.style, color: rgb(c, text.style.color[3]) } }, "Text color")} />
      <select value={text.style.align} onchange={(e) => setProp({ style: { ...text.style, align: e.currentTarget.value } }, "Alignment")}>
        {#each ["left", "center", "right"] as align}<option value={align}>{align}</option>{/each}
      </select>
    </label>
    <button class="small" onclick={() => editText(text.id)}>Edit the text…</button>
  {/if}
  {#if selected.kind === "shape" && selected.fill.type === "solid"}
    {@const shape = selected}
    <label>Color <ColorPicker value={hex(shape.fill.type === "solid" ? shape.fill.color : [0, 0, 0, 1])} title="Shape color" onchange={(c) => setProp({ fill: { type: "solid", color: rgb(c) } }, "Shape color")} /></label>
  {/if}
  <label>Name <input class="text" value={selected.name} onchange={(e) => setProp({ name: e.currentTarget.value || selected.name }, "Rename")} /></label>
  {#if hasNative && (selected.kind === "pixel" || selected.kind === "art" || selected.kind === "fill") && selected.asset}
    {@const picture = ed.doc?.assets[selected.asset]}
    {@const shown = Math.hypot(selected.transform[0], selected.transform[3])}
    <div class="upscale">
      <span class="note" title="The picture's own size, and how much larger the card shows it">
        {picture?.width ?? "?"} × {picture?.height ?? "?"} px{#if shown > 1.05}, shown at {shown.toFixed(1)}×: <strong>upscale for a sharp print</strong>{/if}
      </span>
      {#if ed.upscaling}
        <span class="note">{ed.upscaling}</span>
        <button class="small" onclick={() => native.cancelUpscale()}>Stop</button>
      {:else}
        <select bind:value={ed.upscaleModel} title="Fast: a few seconds, good for most art. Best: sharper detail, a minute or more on the processor.">
          <option value="fast">Fast</option>
          <option value="best">Best</option>
        </select>
        <button class="small" onclick={upscaleSelected} disabled={ed.busy} title="Make the picture four times larger with a Real-ESRGAN model, so it prints sharp. It keeps its place and size on the card; the model is downloaded the first time (5 MB fast, 62 MB best).">Upscale ×4</button>
      {/if}
    </div>
  {/if}
  <div class="checks">
    <label title="Show this layer only where the layer beneath it has ink"><input type="checkbox" checked={selected.clip} onchange={(e) => setProp({ clip: e.currentTarget.checked }, "Clip to the layer below")} /> Clip</label>
    <label title="Keep it from being moved"><input type="checkbox" checked={!!selected.locked?.position} onchange={(e) => setProp({ locked: { ...selected.locked, position: e.currentTarget.checked } }, "Lock position")} /> Lock</label>
    {#if selected.mask}
      <label title="The layer's pixel mask"><input type="checkbox" checked={selected.mask.enabled !== false} onchange={(e) => setProp({ mask: { ...selected.mask, enabled: e.currentTarget.checked } }, "Mask")} /> Mask</label>
    {/if}
    {#if selected.vectorMask}
      <label title="The layer's vector mask"><input type="checkbox" checked={selected.vectorMask.enabled !== false} onchange={(e) => setProp({ vectorMask: { ...selected.vectorMask, enabled: e.currentTarget.checked } }, "Vector mask")} /> Vector mask</label>
    {/if}
  </div>
  {#if selected.effects?.length}
    <label class="fx-head"><input type="checkbox" checked={selected.effectsEnabled !== false} onchange={(e) => setProp({ effectsEnabled: e.currentTarget.checked }, "Layer effects")} /> Effects</label>
    {#each selected.effects as effect, i}
      <div class="fx">
        <label><input type="checkbox" checked={effect.enabled} onchange={(e) => setEffect(i, { enabled: e.currentTarget.checked })} /> {EFFECT_NAMES[effect.type] ?? effect.type}</label>
        {#if "opacity" in effect}
          <label title="Opacity">%<input class="number" type="number" min="0" max="100" value={Math.round(effect.opacity * 100)} onchange={(e) => setEffect(i, { opacity: Math.min(100, Math.max(0, Number(e.currentTarget.value))) / 100 })} /></label>
        {/if}
        {#if "distance" in effect}
          <label title="Distance in pixels">↘<input class="number" type="number" min="0" value={effect.distance} onchange={(e) => setEffect(i, { distance: Math.max(0, Number(e.currentTarget.value)) })} /></label>
        {/if}
        {#if "size" in effect}
          <label title="Size in pixels">⌀<input class="number" type="number" min="0" value={effect.size} onchange={(e) => setEffect(i, { size: Math.max(0, Number(e.currentTarget.value)) })} /></label>
        {/if}
        {#if "color" in effect}
          <ColorPicker value={hex(effect.color)} title="Effect color" onchange={(c) => setEffect(i, { color: rgb(c, effect.color[3]) })} />
        {/if}
      </div>
    {/each}
  {/if}
  <div class="new">
    <button class="small" onclick={() => step(1)} title="One place up in its group (Ctrl+])">Up</button>
    <button class="small" onclick={() => step(-1)} title="One place down in its group (Ctrl+[)">Down</button>
    <button class="small" onclick={duplicateSelected} title="Make a copy of this layer just above it (Ctrl+J)">Duplicate</button>
    <button class="small" onclick={removeSelected} title="Delete this layer (Del)">Delete</button>
  </div>
</div>

<style>
  .upscale { display: flex; flex-wrap: wrap; gap: 6px; align-items: center; }
  .upscale .note { flex-basis: 100%; }
  .checks { display: flex; flex-wrap: wrap; gap: 2px 10px; }
  .fx { display: flex; flex-wrap: wrap; align-items: center; gap: 2px 6px; padding-left: 8px; }
  .new { display: flex; flex-wrap: wrap; gap: 4px; margin-bottom: 8px; }
  .props {
    display: flex;
    flex-direction: column;
    gap: 5px;
    padding: 6px;
    margin-bottom: 8px;
    background: var(--bg-app);
    border-radius: var(--radius);
    font-size: 12px;
    /* Tighter labels, and smaller boxes that stand out from the box they are in. */
    --label-gap: 4px;
    --field-bg: var(--bg-bar);
    --field-pad: 2px 4px;
  }
  .props select, .props input:not([type="checkbox"]) { flex: 1; }
  .props .number { width: 4em; flex: none; }
</style>
