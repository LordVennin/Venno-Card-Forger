<script lang="ts">
  import type { Adjustment, AdjustmentLayer } from "@cardsmith/doc";
  import Slider from "../ui/Slider.svelte";
  import { ADJUSTMENTS, setAdjustment, tryAdjustment } from "../state/document";

  // An adjustment layer's settings. Sliders show each move on the card and become one step of
  // history when let go; Reset goes back to no change.
  let { layer }: { layer: AdjustmentLayer } = $props();
  const a = $derived(layer.adjustment);

  function change(key: string, value: number | boolean, live = false) {
    const next = { ...a, [key]: value } as Adjustment;
    if (live) tryAdjustment(next);
    else void setAdjustment(next, `${ADJUSTMENTS[a.type].name}: ${key}`);
  }
  type Row = { key: string; label: string; min: number; max: number; step: number; scale?: number; percent?: boolean; unit?: string; title?: string };
  const rows = $derived.by((): Row[] => {
    switch (a.type) {
      case "hueSaturation":
        return a.colorize
          ? [
              { key: "hue", label: "Hue", min: 0, max: 360, step: 1, unit: "°", title: "The one hue everything takes" },
              { key: "saturation", label: "Saturation", min: 0, max: 1, step: 0.01, percent: true },
              { key: "lightness", label: "Lightness", min: -1, max: 1, step: 0.01, percent: true },
            ]
          : [
              { key: "hue", label: "Hue", min: -180, max: 180, step: 1, unit: "°", title: "Turn every color this far round the color wheel" },
              { key: "saturation", label: "Saturation", min: -1, max: 1, step: 0.01, percent: true, title: "Richer colors, or toward gray" },
              { key: "lightness", label: "Lightness", min: -1, max: 1, step: 0.01, percent: true, title: "Toward white, or toward black" },
            ];
      case "brightnessContrast":
        return [
          { key: "brightness", label: "Brightness", min: -1, max: 1, step: 0.01, percent: true, title: "Lift or lower the middle tones (black and white stay)" },
          { key: "contrast", label: "Contrast", min: -1, max: 1, step: 0.01, percent: true },
        ];
      case "levels":
        return [
          { key: "inBlack", label: "Input black", min: 0, max: 1, step: 1 / 255, scale: 255, title: "This and darker becomes black" },
          { key: "gamma", label: "Middle", min: 0.1, max: 4, step: 0.01, title: "Above 1 lightens the middle tones, below 1 darkens them" },
          { key: "inWhite", label: "Input white", min: 0, max: 1, step: 1 / 255, scale: 255, title: "This and lighter becomes white" },
          { key: "outBlack", label: "Output black", min: 0, max: 1, step: 1 / 255, scale: 255, title: "What black becomes" },
          { key: "outWhite", label: "Output white", min: 0, max: 1, step: 1 / 255, scale: 255, title: "What white becomes" },
        ];
    }
  });
</script>

<div class="adjust">
  <div class="head">
    <strong>{ADJUSTMENTS[a.type].name}</strong>
    <span class="grow"></span>
    <button class="small" onclick={() => setAdjustment(ADJUSTMENTS[a.type].start, `Reset ${ADJUSTMENTS[a.type].name}`)} title="Back to no change">Reset</button>
  </div>
  {#if a.type === "hueSaturation"}
    <label title="Give everything one hue, keeping how light each part is"><input type="checkbox" checked={!!a.colorize} onchange={(e) => setAdjustment({ ...a, colorize: e.currentTarget.checked || undefined, ...(e.currentTarget.checked ? { hue: ((a.hue % 360) + 360) % 360, saturation: Math.max(0.25, a.saturation) } : { hue: 0, saturation: 0 }) }, "Colorize")} /> Colorize</label>
  {/if}
  {#each rows as row (`${a.type}:${row.key}:${row.min}:${row.max}`)}
    <Slider label={row.label} title={row.title} value={Number((a as unknown as Record<string, unknown>)[row.key] ?? 0)} min={row.min} max={row.max} step={row.step} scale={row.scale} percent={row.percent} unit={row.unit} oninput={(v) => change(row.key, v, true)} onchange={(v) => change(row.key, v)} />
  {/each}
  <p class="note">Changes everything beneath it. Tick Clip to change only the layer just below.</p>
</div>

<style>
  .adjust { display: flex; flex-direction: column; gap: 4px; --slider-width: 110px; }
  .head { display: flex; align-items: center; gap: 6px; }
  .grow { flex: 1; }
  .note { margin: 2px 0 0; color: var(--text-dim); font-size: 11px; }
</style>
