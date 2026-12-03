<script lang="ts" module>
  // Colors used lately, shared by every picker in the window and kept between sessions.
  const KEY = "cardsmith.recentColors";
  function load(): string[] {
    try {
      const list = JSON.parse(localStorage.getItem(KEY) ?? "[]");
      return Array.isArray(list) ? list.filter((c) => typeof c === "string" && /^#[0-9a-f]{6}$/.test(c)).slice(0, 12) : [];
    } catch {
      return [];
    }
  }
  let recent = $state<string[]>(load());
  function remember(color: string) {
    recent = [color, ...recent.filter((c) => c !== color)].slice(0, 12);
    try {
      localStorage.setItem(KEY, JSON.stringify(recent));
    } catch {
      // Not kept: nothing else depends on it.
    }
  }

  /** "#rrggbb" to hue (0..360), saturation and value (0..1). */
  function toHsv(hex: string): [number, number, number] {
    const [r, g, b] = [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255) as [number, number, number];
    const max = Math.max(r, g, b);
    const d = max - Math.min(r, g, b);
    let h = 0;
    if (d > 0) h = max === r ? ((g - b) / d) % 6 : max === g ? (b - r) / d + 2 : (r - g) / d + 4;
    return [(h * 60 + 360) % 360, max === 0 ? 0 : d / max, max];
  }

  function toHex(h: number, s: number, v: number): string {
    const f = (n: number) => {
      const k = (n + h / 60) % 6;
      return v - v * s * Math.max(0, Math.min(k, 4 - k, 1));
    };
    return "#" + [f(5), f(3), f(1)].map((c) => Math.round(c * 255).toString(16).padStart(2, "0")).join("");
  }

  /** What was typed as a color, as "#rrggbb": six hex digits, or three, with or without "#". */
  function parseHex(text: string): string | null {
    const t = text.trim().replace(/^#/, "").toLowerCase();
    if (/^[0-9a-f]{6}$/.test(t)) return "#" + t;
    if (/^[0-9a-f]{3}$/.test(t)) return "#" + [...t].map((c) => c + c).join("");
    return null;
  }
</script>

<script lang="ts">
  import { untrack } from "svelte";
  // A color picker drawn by the app itself: the webview's own color input opens the
  // system's dialog, which is slow to reach and hard to use for painting.
  let {
    value,
    oninput,
    onchange,
    onpick,
    disabled = false,
    title = "Color",
    beside = false,
  }: {
    /** "#rrggbb". */
    value: string;
    /** While dragging in the picker: every change. */
    oninput?: (color: string) => void;
    /** A color settled on: the end of a drag, a hex typed, a recent color clicked. */
    onchange?: (color: string) => void;
    /** Offered when given: pick a color from the card (the picker closes meanwhile). */
    onpick?: () => void;
    disabled?: boolean;
    title?: string;
    /** Open beside the swatch (to its right) rather than below it: for a swatch at the bottom of a column. */
    beside?: boolean;
  } = $props();

  let open = $state(false);
  let at = $state({ left: 0, top: 0 });
  let swatch = $state<HTMLButtonElement>();
  let popover = $state<HTMLDivElement>();
  // Hue, saturation and value are kept here, so the hue does not jump while the color is gray.
  let hsv = $state<[number, number, number]>([0, 0, 0]);
  let typed = $state("");
  const shown = $derived(toHex(...hsv));

  // Follow a color set from outside (the eyedropper, another layer selected) unless it is the one shown.
  $effect(() => {
    const v = value;
    untrack(() => {
      if (parseHex(v) && v.toLowerCase() !== shown) hsv = toHsv(v.toLowerCase());
      typed = v;
    });
  });

  function toggle() {
    if (open) return close();
    const r = swatch!.getBoundingClientRect();
    // Below the swatch (or beside it), kept inside the window.
    at = beside
      ? { left: Math.min(r.right + 8, window.innerWidth - 248), top: Math.max(8, Math.min(r.bottom - 300, window.innerHeight - 330)) }
      : { left: Math.max(8, Math.min(r.left, window.innerWidth - 248)), top: Math.min(r.bottom + 6, window.innerHeight - 330) };
    hsv = parseHex(value) ? toHsv(value.toLowerCase()) : hsv;
    open = true;
  }

  function close() {
    open = false;
  }

  function set(color: string, settled: boolean) {
    oninput?.(color);
    if (settled) {
      remember(color);
      onchange?.(color);
    }
  }

  /** Drag in the square (saturation across, value up) or along the hue bar. */
  function drag(e: PointerEvent, area: "sv" | "hue") {
    const el = e.currentTarget as HTMLElement;
    try {
      el.setPointerCapture(e.pointerId);
    } catch {}
    const move = (p: PointerEvent) => {
      const r = el.getBoundingClientRect();
      const x = Math.min(1, Math.max(0, (p.clientX - r.left) / r.width));
      const y = Math.min(1, Math.max(0, (p.clientY - r.top) / r.height));
      hsv = area === "sv" ? [hsv[0], x, 1 - y] : [x * 359.9, hsv[1], hsv[2]];
      set(shown, false);
    };
    move(e);
    const up = () => {
      el.removeEventListener("pointermove", move);
      el.removeEventListener("pointerup", up);
      el.removeEventListener("pointercancel", up);
      set(shown, true);
    };
    el.addEventListener("pointermove", move);
    el.addEventListener("pointerup", up);
    el.addEventListener("pointercancel", up);
  }

  function hexTyped(text: string, settled: boolean) {
    typed = text;
    const color = parseHex(text);
    if (!color) return;
    hsv = toHsv(color);
    set(color, settled);
  }

  function choose(color: string) {
    hsv = toHsv(color);
    set(color, true);
  }

  function outside(e: PointerEvent) {
    if (open && !popover?.contains(e.target as Node) && !swatch?.contains(e.target as Node)) close();
  }
</script>

<svelte:window onpointerdown={outside} onkeydowncapture={(e) => open && e.key === "Escape" && (e.preventDefault(), close())} />

<button class="swatch" bind:this={swatch} style:background={disabled ? "transparent" : value} {disabled} {title} aria-label={title} onclick={toggle}></button>

{#if open}
  <div class="popover" bind:this={popover} style:left="{at.left}px" style:top="{at.top}px" role="dialog" aria-label={title}>
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="sv" style:background-color={toHex(hsv[0], 1, 1)} onpointerdown={(e) => drag(e, "sv")}>
      <div class="marker" style:left="{hsv[1] * 100}%" style:top="{(1 - hsv[2]) * 100}%" style:background={shown}></div>
    </div>
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="hue" onpointerdown={(e) => drag(e, "hue")}>
      <div class="bar" style:left="{(hsv[0] / 360) * 100}%"></div>
    </div>
    <div class="row">
      <span class="now" style:background={shown}></span>
      <label>
        Hex
        <input
          class="hex"
          value={typed}
          spellcheck="false"
          maxlength="7"
          oninput={(e) => hexTyped(e.currentTarget.value, false)}
          onchange={(e) => hexTyped(e.currentTarget.value, true)}
          onkeydown={(e) => e.key === "Enter" && (hexTyped(e.currentTarget.value, true), close())}
        />
      </label>
      {#if onpick}
        <button class="pick" title="Pick a color from the card (I)" onclick={() => (close(), onpick())}>Pick</button>
      {/if}
    </div>
    {#if recent.length}
      <div class="recent" title="Colors used lately">
        {#each recent as color (color)}
          <button class="chip" style:background={color} title={color} aria-label={color} onclick={() => choose(color)}></button>
        {/each}
      </div>
    {/if}
  </div>
{/if}

<style>
  .swatch, .swatch:hover:not(:disabled) { width: 34px; height: 24px; padding: 0; border: 1px solid var(--border); border-radius: var(--radius); box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.25); cursor: pointer; vertical-align: middle; background-image: none; }
  .swatch:disabled { cursor: default; background-image: linear-gradient(135deg, transparent 45%, var(--border-strong) 45%, var(--border-strong) 55%, transparent 55%) !important; }
  .popover { position: fixed; z-index: 60; width: 232px; padding: 10px; background: var(--bg-bar); border: 1px solid var(--edge); border-radius: var(--radius-lg); box-shadow: var(--bevel-out), var(--shadow-pop); display: flex; flex-direction: column; gap: 8px; color: var(--text-strong); }
  .sv { position: relative; height: 150px; border-radius: var(--radius); cursor: crosshair; touch-action: none; background-image: linear-gradient(to top, #000, transparent), linear-gradient(to right, #fff, transparent); }
  .marker { position: absolute; width: 12px; height: 12px; margin: -7px 0 0 -7px; border: 2px solid #fff; border-radius: 50%; box-shadow: 0 0 0 1px rgba(0, 0, 0, 0.6); pointer-events: none; }
  .hue { position: relative; height: 14px; border-radius: 7px; cursor: ew-resize; touch-action: none; background: linear-gradient(to right, #f00, #ff0, #0f0, #0ff, #00f, #f0f, #f00); }
  .bar { position: absolute; top: -2px; width: 6px; height: 18px; margin-left: -3px; border: 2px solid #fff; border-radius: 3px; box-shadow: 0 0 0 1px rgba(0, 0, 0, 0.6); pointer-events: none; }
  .row { display: flex; gap: 8px; align-items: center; }
  .now { width: 28px; height: 28px; border-radius: var(--radius); border: 1px solid var(--border-strong); flex: none; }
  label { display: flex; gap: 6px; align-items: center; font-size: 12px; color: var(--text-dim); }
  .hex { width: 76px; font-family: monospace; }
  .pick { margin-left: auto; }
  .recent { display: flex; flex-wrap: wrap; gap: 4px; }
  .chip, .chip:hover:not(:disabled) { width: 18px; height: 18px; padding: 0; border: 1px solid var(--border); border-radius: 3px; box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.2); cursor: pointer; background-image: none; }
</style>
