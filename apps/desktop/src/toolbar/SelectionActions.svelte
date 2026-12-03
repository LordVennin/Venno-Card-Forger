<script lang="ts">
  import Popover from "../ui/Popover.svelte";
  import { hasNative } from "../lib/native";
  import { ed } from "../state/editor.svelte";
  import { fillSelected } from "../state/pictures";
  import { copySelection, deselect, eraseSelection, featherSelection, invertSelection } from "../state/selecting";
  import TierChoice from "./TierChoice.svelte";

  // What can be done with the selection, shown while there is one, on the right of the options
  // bar. With too little room it folds into one "Selection" button that opens them as a list.
  let { folded = false }: { folded?: boolean } = $props();
</script>

{#snippet fill(close: () => void)}
  <label>How <TierChoice title="How to make the fill" bind:value={ed.fillTier} /></label>
  <button class="primary" onclick={() => (close(), fillSelected())} disabled={ed.busy || !ed.active} title="Paint over the selection on the selected image layer, made up from what is around it. The result is its own layer.">Fill selection</button>
{/snippet}

{#snippet feather(close: () => void)}
  <label title="Soften the selection's edge by this many pixels">By <input class="number" type="number" min="1" max="200" bind:value={ed.featherBy} /> px</label>
  <button class="primary" onclick={() => (close(), featherSelection())}>Feather</button>
{/snippet}

{#snippet actions(stacked: boolean, close: () => void)}
  <button onclick={() => (close(), eraseSelection(false))} disabled={ed.busy || !ed.active} title="Erase the selected layer inside the selection (Delete). Nothing is lost: the eraser's Restore brings it back.">Erase inside</button>
  <button onclick={() => (close(), eraseSelection(true))} disabled={ed.busy || !ed.active} title="Erase everything of the selected layer outside the selection: select a figure, then this cuts it out.">Erase outside</button>
  <button onclick={() => (close(), copySelection())} disabled={ed.busy || !ed.active} title="Copy what of the selected layer is selected onto a layer of its own just above it (Ctrl+J)">Copy to layer</button>
  {#if hasNative}
    {#if stacked}{@render fill(close)}{:else}<Popover label="Fill…" end title="Paint over the selection, made up from what is around it">{#snippet children(close)}{@render fill(close)}{/snippet}</Popover>{/if}
  {/if}
  {#if !stacked}<span class="divider"></span>{/if}
  <button class:quiet={!stacked} onclick={() => (close(), invertSelection())} title="Select everything else instead (Ctrl+Shift+I)">Invert</button>
  {#if stacked}{@render feather(close)}{:else}<Popover label="Feather…" end quiet title="Soften the selection's edge">{#snippet children(close)}{@render feather(close)}{/snippet}</Popover>{/if}
  <button class:quiet={!stacked} onclick={() => (close(), deselect())} title="Let go of the selection (Ctrl+D, Esc)">Deselect</button>
{/snippet}

{#if folded}
  <Popover label="Selection ▾" end title="What to do with the selection">
    {#snippet children(close)}{@render actions(true, close)}{/snippet}
  </Popover>
{:else}
  <div class="group" role="group" aria-label="Selection">
    <span class="label">Selection</span>
    {@render actions(false, () => {})}
  </div>
{/if}

<style>
  .group { display: flex; align-items: center; gap: 6px; padding: 2px 4px 2px 10px; background: var(--accent-soft); border: 1px solid var(--accent); border-radius: var(--radius-lg); box-shadow: var(--bevel-out); flex: none; }
  .label { color: var(--accent-hi); font-size: 12px; font-weight: 600; margin-right: 2px; }
  .group :global(button.quiet) { padding: 4px 6px; color: var(--text-label); }
  .number { width: 4.5em; }
</style>
