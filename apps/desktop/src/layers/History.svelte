<script lang="ts">
  import { travel } from "../state/document";
  import { ed } from "../state/editor.svelte";
</script>

<!-- The history: a click goes back to just after a step, or does an undone step again. -->
{#if ed.history.labels.length || ed.history.redoLabels.length}
  <h2 class="heading">History</h2>
  <ol class="history">
    {#each ed.history.labels as label, i}
      <li class:now={i === ed.history.labels.length - 1}><button class="name" onclick={() => travel(i + 1 - ed.history.labels.length)} title="Go back to just after this step">{label}</button></li>
    {/each}
    {#each ed.history.redoLabels as label, i}
      <li class="undone"><button class="name" onclick={() => travel(i + 1)} title="Do this step again">{label}</button></li>
    {/each}
  </ol>
{/if}

<style>
  h2 { margin: 4px 0 8px; }
  ol { list-style: none; margin: 0 0 12px; padding: 0; font-size: 13px; max-height: 220px; overflow: auto; }
  li { display: flex; align-items: center; gap: 4px; padding-block: 1px; border-radius: var(--radius); }
  li.now { background: var(--selected); }
  .name { flex: 1; text-align: left; background: none; border: none; padding: 2px 4px; color: var(--text-soft); white-space: normal; }
  li.undone .name { color: #666; font-style: italic; }
</style>
