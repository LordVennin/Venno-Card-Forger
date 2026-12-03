<script lang="ts">
  import { symbolColor } from "../lib/symbols";
  import { card } from "../state/card.svelte";
  import { insertSymbol } from "../state/card-panel.svelte";
</script>

<!-- The symbols that can be typed into the cost or the rules, narrowed by what follows a "{". -->
<div class="palette">
  {#each card.offered as group}
    <div class="row">
      {#each group.symbols as symbol}
        <button class="sym" style:background={symbolColor(symbol)} onclick={() => insertSymbol(symbol)} title={symbol}>{symbol.slice(1, -1)}</button>
      {/each}
    </div>
  {:else}
    <span class="path">No symbol starts with that.</span>
  {/each}
</div>

<style>
  .row { display: flex; flex-wrap: wrap; gap: 6px; align-items: center; }
  .path { color: #9a9ca3; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  button { background: #3a3d43; color: inherit; border: 1px solid #50545c; border-radius: 4px; padding: 4px 10px; font: inherit; white-space: nowrap; }
  .palette { display: flex; flex-direction: column; gap: 4px; padding: 6px; background: #1e1f22; border: 1px solid #50545c; border-radius: 4px; }
  .palette .row { gap: 3px; }
  .sym { min-width: 24px; height: 24px; padding: 0 4px; border-radius: 12px; border: 1px solid #111; color: #111; font-size: 11px; font-weight: 600; }
</style>
