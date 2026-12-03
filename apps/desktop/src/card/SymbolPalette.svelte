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
  .palette { display: flex; flex-direction: column; gap: 4px; padding: 6px; background: var(--bg-app); border: 1px solid var(--border); border-radius: var(--radius); }
  .palette .row { gap: 3px; }
  .sym { min-width: 24px; height: 24px; padding: 0 4px; border-radius: 12px; border: 1px solid #111; color: #111; font-size: 11px; font-weight: 600; }
</style>
