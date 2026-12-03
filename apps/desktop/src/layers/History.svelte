<script lang="ts">
  import { travel } from "../state/document";
  import { ed } from "../state/editor.svelte";
</script>

<!-- The history: a click goes back to just after a step, or does an undone step again. -->
{#if ed.history.labels.length || ed.history.redoLabels.length}
  <h2>History</h2>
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
  button {
    background: #3a3d43;
    color: inherit;
    border: 1px solid #50545c;
    border-radius: 4px;
    padding: 4px 10px;
    font: inherit;
  }
  .history { max-height: 220px; overflow: auto; }
  .history li.now { background: #3d4270; }
  .history li.undone .name { color: #666; font-style: italic; }
  ol.history li .name { color: #c8c9cd; }
  h2 {
    display: flex;
    justify-content: space-between;
    align-items: center;
    font-size: 12px;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    color: #9a9ca3;
    margin: 4px 0 8px;
  }
  ol { list-style: none; margin: 0 0 12px; padding: 0; font-size: 13px; }
  li { display: flex; align-items: center; gap: 4px; padding-block: 1px; border-radius: 4px; }
  ol li { color: #777; }
  .name { flex: 1; text-align: left; background: none; border: none; padding: 2px 4px; }
</style>
