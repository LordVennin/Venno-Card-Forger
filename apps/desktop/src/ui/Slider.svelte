<script lang="ts">
  // A setting chosen on a slider: its name, the slider and its value as a readout.
  // Bind `value` to follow every move; or pass it and use `onchange` to act when the slider is let go.
  let {
    label,
    value = $bindable(),
    min,
    max,
    step = 1,
    format = (v: number) => String(v),
    title,
    disabled = false,
    onchange,
  }: {
    label: string;
    value: number;
    min: number;
    max: number;
    step?: number;
    /** How the readout shows the value, e.g. as a percentage. */
    format?: (value: number) => string;
    title?: string;
    disabled?: boolean;
    onchange?: (value: number) => void;
  } = $props();
</script>

<label {title}>{label} <input type="range" {min} {max} {step} {disabled} bind:value onchange={(e) => onchange?.(Number(e.currentTarget.value))} /> <output>{format(value)}</output></label>

<style>
  input { width: var(--slider-width, 70px); }
</style>
