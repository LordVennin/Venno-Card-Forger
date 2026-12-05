<script lang="ts">
  import { BLEND_MODES, type Color, type Effect, type EffectType, type Layer } from "@cardsmith/doc";
  import ColorPicker from "../ui/ColorPicker.svelte";
  import Menu from "../ui/Menu.svelte";
  import MenuItem from "../ui/MenuItem.svelte";
  import MenuSeparator from "../ui/MenuSeparator.svelte";
  import Popover from "../ui/Popover.svelte";
  import Slider from "../ui/Slider.svelte";
  import { copyEffects, pasteEffects, setEffects, setProp, tryEffects } from "../state/document";
  import { BUILT_IN, EFFECT_KINDS, EFFECT_NAMES, FIELDS, forgetLook, fx, getField, newEffect, saveLook, setField, type Look } from "../state/effects.svelte";
  import { hex, rgb } from "../state/editor.svelte";

  // The selected layer's effects: add one, switch each on or off, open it to change every setting
  // (sliders show each move on the card and become one step of history when let go), remove it;
  // copy and paste them between layers; save them as a look, or add a look.
  let { layer }: { layer: Layer } = $props();

  const effects = $derived(layer.effects ?? []);
  /** Which effects are open, by their place in the list. */
  let open = $state(new Set<number>());
  let adding = $state<{ x: number; y: number } | null>(null);
  let more = $state<{ x: number; y: number } | null>(null);
  let lookName = $state("");

  // Another layer, another list: start with everything closed.
  let was = "";
  $effect.pre(() => {
    if (layer.id !== was) {
      was = layer.id;
      open = new Set();
    }
  });

  const BLEND_NAMES: Record<string, string> = { normal: "Normal", multiply: "Multiply", screen: "Screen", overlay: "Overlay", softLight: "Soft light", linearLight: "Linear light", luminosity: "Luminosity" };

  function changed(i: number, key: string, value: unknown) {
    return effects.map((e, j) => (j === i ? setField(e, key, value) : e));
  }
  /** One setting changed: shown at once while `live`, and a step of history otherwise. */
  function change(i: number, key: string, value: unknown, live = false) {
    const next = changed(i, key, value);
    if (live) tryEffects(next);
    else void setEffects(next, `${EFFECT_NAMES[effects[i]!.type]}: ${key.split(".").pop()}`);
  }

  function add(type: EffectType) {
    adding = null;
    open = new Set([...open, effects.length]);
    void setEffects([...effects, newEffect(type)], `Add ${EFFECT_NAMES[type]!.toLowerCase()}`);
  }

  function remove(i: number) {
    open = new Set([...open].filter((k) => k !== i).map((k) => (k > i ? k - 1 : k)));
    void setEffects(effects.filter((_, j) => j !== i), `Remove ${EFFECT_NAMES[effects[i]!.type]!.toLowerCase()}`);
  }

  function useLook(look: Look, close: () => void) {
    close();
    void setEffects([...effects, ...(JSON.parse(JSON.stringify(look.effects)) as Effect[])], `Add look ${look.name}`);
  }

  function toggleOpen(i: number) {
    const next = new Set(open);
    if (!next.delete(i)) next.add(i);
    open = next;
  }

  const at = (e: MouseEvent) => {
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    return { x: r.left, y: r.bottom + 4 };
  };

  // ---- gradients -------------------------------------------------------------------------
  type Stop = { offset: number; color: Color };
  const css = (stops: Stop[]) =>
    `linear-gradient(to right, ${[...stops].sort((a, b) => a.offset - b.offset).map((s) => `rgba(${s.color.slice(0, 3).map((c) => Math.round(c * 255)).join(",")},${s.color[3]}) ${s.offset * 100}%`).join(", ")})`;
  function stops(i: number, next: Stop[], live = false) {
    change(i, "gradient", { stops: live ? next : [...next].sort((a, b) => a.offset - b.offset) }, live);
  }
</script>

<div class="effects">
  <div class="head">
    <label title="Show or hide all of this layer's effects"><input type="checkbox" checked={layer.effectsEnabled !== false} disabled={!effects.length} onchange={(e) => setProp({ effectsEnabled: e.currentTarget.checked }, "Layer effects")} /> Effects</label>
    <span class="grow"></span>
    <button class="small add-effect" onclick={(e) => (adding = at(e))} title="Add a shadow, glow, stroke, overlay or bevel to this layer">Add ▾</button>
    <Popover label="Looks" small end title="Saved sets of effects: add one to this layer, or save this layer's effects as one">
      {#snippet children(close)}
        <div class="looks">
          {#each [...BUILT_IN, ...fx.looks] as look (look.name + (look.builtIn ? "*" : ""))}
            <div class="look">
              <button class="quiet" onclick={() => useLook(look, close)} title="Add these effects to the layer">{look.name}</button>
              <span class="note">{look.effects.map((e) => EFFECT_NAMES[e.type]?.toLowerCase()).join(", ")}</span>
              {#if !look.builtIn}<button class="quiet x" title="Forget this look" onclick={() => forgetLook(look.name)}>×</button>{/if}
            </div>
          {/each}
          <form class="save" onsubmit={(e) => (e.preventDefault(), saveLook(lookName, effects), (lookName = ""))}>
            <input class="text" placeholder="Name" bind:value={lookName} disabled={!effects.length} />
            <button class="small" disabled={!effects.length || !lookName.trim()} title="Save this layer's effects as a look">Save these</button>
          </form>
        </div>
      {/snippet}
    </Popover>
    <button class="small" onclick={(e) => (more = at(e))} title="Copy, paste or remove effects">⋯</button>
  </div>

  {#if effects.length}
    <p class="area note">
      {#if layer.effectsMask}
        Shown only in a painted area (Effect area tool, K).
        <button class="quiet" onclick={() => setProp({ effectsMask: null }, "Remove effect area")} title="Show this layer's effects everywhere again">Show everywhere</button>
      {:else}
        To show them on only part of the layer, paint the area with the Effect area tool (K).
      {/if}
    </p>
  {/if}
  {#each effects as effect, i (i)}
    <div class="effect" class:off={!effect.enabled}>
      <div class="row">
        <button class="twisty quiet" aria-expanded={open.has(i)} title={open.has(i) ? "Close its settings" : "Open its settings"} onclick={() => toggleOpen(i)}>{open.has(i) ? "▾" : "▸"}</button>
        <label><input type="checkbox" checked={effect.enabled} onchange={(e) => change(i, "enabled", e.currentTarget.checked)} /> {EFFECT_NAMES[effect.type] ?? effect.type}</label>
        <span class="grow"></span>
        {#if "color" in effect}<span class="chip" style:background={hex(effect.color)}></span>{/if}
        <button class="quiet x" title="Remove this effect" onclick={() => remove(i)}>×</button>
      </div>
      {#if open.has(i)}
        <div class="fields">
          {#each FIELDS[effect.type] ?? [] as field (field.key)}
            {@const value = getField(effect, field.key)}
            {#if field.kind === "slider"}
              <Slider label={field.label} title={field.title} value={Number(value ?? 0)} min={field.min} max={field.max} step={field.step ?? 1} percent={field.percent} unit={field.unit} oninput={(v) => change(i, field.key, v, true)} onchange={(v) => change(i, field.key, v)} />
            {:else if field.kind === "color"}
              {@const c = (value as Color) ?? [0, 0, 0, 1]}
              <label>{field.label} <ColorPicker value={hex(c)} title={field.label} oninput={(h) => change(i, field.key, rgb(h, c[3]), true)} onchange={(h) => change(i, field.key, rgb(h, c[3]))} /></label>
            {:else if field.kind === "blend"}
              <label>{field.label}
                <select value={value} onchange={(e) => change(i, field.key, e.currentTarget.value)}>
                  {#each BLEND_MODES as mode}<option value={mode}>{BLEND_NAMES[mode] ?? mode}</option>{/each}
                </select>
              </label>
            {:else if field.kind === "choice"}
              <label>{field.label}
                <select value={value ?? field.empty} onchange={(e) => change(i, field.key, e.currentTarget.value === field.empty ? undefined : e.currentTarget.value)}>
                  {#each field.options as [v, name]}<option value={v}>{name}</option>{/each}
                </select>
              </label>
            {:else if field.kind === "check"}
              <label><input type="checkbox" checked={!!value} onchange={(e) => change(i, field.key, e.currentTarget.checked || undefined)} /> {field.label}</label>
            {:else if field.kind === "gradient"}
              {@const list = ((value as { stops: Stop[] } | undefined)?.stops ?? []) as Stop[]}
              <div class="gradient">
                <div class="bar" style:background={css(list)}></div>
                {#each list as stop, k}
                  <div class="stop">
                    <ColorPicker value={hex(stop.color)} title="Stop color" onchange={(h) => stops(i, list.map((s, n) => (n === k ? { ...s, color: rgb(h, s.color[3]) as Color } : s)))} />
                    <Slider label="At" value={stop.offset} min={0} max={1} step={0.01} percent oninput={(v) => stops(i, list.map((s, n) => (n === k ? { ...s, offset: v } : s)), true)} onchange={(v) => stops(i, list.map((s, n) => (n === k ? { ...s, offset: v } : s)))} />
                    <Slider label="Opacity" value={stop.color[3]} min={0} max={1} step={0.01} percent oninput={(v) => stops(i, list.map((s, n) => (n === k ? { ...s, color: [s.color[0], s.color[1], s.color[2], v] as Color } : s)), true)} onchange={(v) => stops(i, list.map((s, n) => (n === k ? { ...s, color: [s.color[0], s.color[1], s.color[2], v] as Color } : s)))} />
                    {#if list.length > 2}<button class="quiet x" title="Remove this stop" onclick={() => stops(i, list.filter((_, n) => n !== k))}>×</button>{/if}
                  </div>
                {/each}
                <button class="small" title="Add a stop halfway along the widest gap" onclick={() => {
                  const sorted = [...list].sort((a, b) => a.offset - b.offset);
                  let g = 0;
                  for (let n = 1; n < sorted.length; n++) if (sorted[n]!.offset - sorted[n - 1]!.offset > sorted[g + 1]!.offset - sorted[g]!.offset) g = n - 1;
                  const [a, b] = [sorted[g]!, sorted[g + 1] ?? sorted[g]!];
                  const mid = a.color.map((c, n) => (c + b.color[n]!) / 2) as Color;
                  stops(i, [...sorted, { offset: (a.offset + b.offset) / 2, color: mid }]);
                }}>Add a stop</button>
              </div>
            {/if}
          {/each}
        </div>
      {/if}
    </div>
  {/each}
</div>

{#if adding}
  <Menu x={adding.x} y={adding.y} onclose={() => (adding = null)}>
    {#each EFFECT_KINDS as [type, name]}<MenuItem onclick={() => add(type)}>{name}</MenuItem>{/each}
  </Menu>
{/if}
{#if more}
  <Menu x={more.x} y={more.y} onclose={() => (more = null)}>
    <MenuItem disabled={!effects.length} onclick={() => ((more = null), copyEffects())}>Copy effects</MenuItem>
    <MenuItem disabled={!fx.copied} onclick={() => ((more = null), pasteEffects())} title="Put the copied effects on this layer, in place of its own">Paste effects</MenuItem>
    <MenuSeparator />
    <MenuItem disabled={!effects.length} danger onclick={() => ((more = null), void setEffects([], "Remove effects"))}>Remove all effects</MenuItem>
  </Menu>
{/if}

<style>
  .effects { display: flex; flex-direction: column; gap: 2px; }
  .head, .row, .look, .stop { display: flex; align-items: center; gap: 6px; }
  .grow { flex: 1; }
  .effect { border-left: 2px solid var(--edge); padding-left: 4px; }
  .effect.off .row label { color: var(--text-dim); }
  .twisty { width: 16px; padding: 0; }
  .x { padding: 0 4px; color: var(--text-dim); }
  .chip { width: 12px; height: 12px; border: 1px solid var(--edge); border-radius: 2px; }
  .fields { display: flex; flex-direction: column; gap: 4px; padding: 4px 0 6px 20px; --slider-width: 90px; }
  .fields label { display: flex; align-items: center; gap: 6px; }
  .fields select { flex: 1; }
  .gradient { display: flex; flex-direction: column; gap: 4px; }
  .bar { height: 14px; border: 1px solid var(--edge); border-radius: 2px; }
  .stop { flex-wrap: wrap; --slider-width: 60px; }
  .looks { display: flex; flex-direction: column; gap: 4px; min-width: 260px; }
  .look .note { flex: 1; color: var(--text-dim); font-size: 11px; }
  .save { display: flex; gap: 6px; margin-top: 4px; }
  .save input { flex: 1; }
  .area { margin: 0; font-size: 12px; color: var(--text-dim); }
</style>
