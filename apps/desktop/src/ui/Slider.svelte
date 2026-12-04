<script lang="ts">
  // A setting chosen on a slider: its name, the slider, and its value in a box that can also be
  // typed into. `percent` shows a value from 0 to 1 as 0 to 100 %; `unit` goes after the box.
  // Bind `value` to follow every move; or pass it and use `onchange` to act when the slider is
  // let go (or a value is typed), and `oninput` to show each move as it happens.
  let {
    label,
    value = $bindable(),
    min,
    max,
    step = 1,
    percent = false,
    scale: shownScale,
    unit = "",
    title,
    disabled = false,
    onchange,
    oninput,
  }: {
    label: string;
    value: number;
    min: number;
    max: number;
    step?: number;
    percent?: boolean;
    /** Show the value multiplied by this (`percent` is 100 with a % sign). */
    scale?: number;
    unit?: string;
    title?: string;
    disabled?: boolean;
    onchange?: (value: number) => void;
    oninput?: (value: number) => void;
  } = $props();

  const scale = $derived(shownScale ?? (percent ? 100 : 1));
  // As many decimals as a step of the slider needs (gamma moves in hundredths).
  const digits = $derived(Math.max(0, Math.min(3, -Math.floor(Math.log10(step * scale) + 1e-9))));
  const shown = $derived((value * scale).toFixed(digits));

  /** A value typed into the box: kept within the slider's range, or the box goes back to what it was. */
  function typed(box: HTMLInputElement) {
    const n = Number(box.value.replace(/[^\d.\-]/g, ""));
    if (!box.value.trim() || !Number.isFinite(n)) {
      box.value = shown;
      return;
    }
    value = Math.min(max, Math.max(min, n / scale));
    box.value = shown;
    onchange?.(value);
  }
</script>

<label {title}>
  {label}
  <input type="range" {min} {max} {step} {disabled} bind:value oninput={(e) => oninput?.(Number(e.currentTarget.value))} onchange={(e) => onchange?.(Number(e.currentTarget.value))} />
  <span class="amount">
    <input class="box" type="text" inputmode="decimal" value={shown} {disabled} aria-label={label} onchange={(e) => typed(e.currentTarget)} onkeydown={(e) => e.key === "Enter" && e.currentTarget.blur()} />{#if percent}%{:else if unit}{unit}{/if}
  </span>
</label>

<style>
  input[type="range"] { width: var(--slider-width, 70px); }
  .amount { display: inline-flex; align-items: center; gap: 2px; color: var(--text-dim); font-size: 11px; }
  .box { width: 3.2em; padding: 1px 4px; text-align: right; font-size: 12px; font-variant-numeric: tabular-nums; }
</style>
