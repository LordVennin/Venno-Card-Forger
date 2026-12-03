<script lang="ts">
  import { card, LINE_NAMES } from "../state/card.svelte";
  import { editLine } from "../state/card-panel.svelte";
</script>

<!-- Each credit line on the card (collector, set and artist), edited whole, with a Reset. -->
{#each card.creditLines as line (line.role)}
  <label title="The line as it shows on the card, edited whole. ✒ stands for the artist's brush.">
    {LINE_NAMES[line.role] ?? line.name}
    <span class="row">
      <input data-field="line:{line.role}" value={card.lines[line.role] ?? line.text} oninput={(e) => editLine(line.role, e.currentTarget.value)} />
      {#if card.lines[line.role] !== undefined}<button class="quiet" title="Go back to the line the card gives" onclick={() => editLine(line.role, null)}>Reset</button>{/if}
    </span>
  </label>
{/each}
