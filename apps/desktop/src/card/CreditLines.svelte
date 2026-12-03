<script lang="ts">
  import { card, LINE_NAMES } from "../state/card.svelte";
  import { editLine } from "../state/card-panel.svelte";
</script>

<!-- Each credit line on the card (collector, set and artist), edited whole, with a Reset. Each is a
     long line, so its name goes above its box. -->
{#each card.creditLines as line (line.role)}
  <div class="line">
    <label for="line-{line.role}" title="The line as it shows on the card, edited whole. ✒ stands for the artist's brush.">{LINE_NAMES[line.role] ?? line.name}</label>
    <div class="row">
      <input id="line-{line.role}" class="grow" data-field="line:{line.role}" value={card.lines[line.role] ?? line.text} oninput={(e) => editLine(line.role, e.currentTarget.value)} />
      {#if card.lines[line.role] !== undefined}<button class="quiet" title="Go back to the line the card gives" onclick={() => editLine(line.role, null)}>Reset</button>{/if}
    </div>
  </div>
{/each}

<style>
  .line { display: flex; flex-direction: column; gap: 3px; }
  .line label { font-size: 12px; }
  .row { flex-wrap: nowrap; }
</style>
