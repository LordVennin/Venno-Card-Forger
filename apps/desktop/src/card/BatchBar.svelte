<script lang="ts">
  import { native } from "../lib/native";
  import { batch } from "../state/batch.svelte";
  import { card } from "../state/card.svelte";

  // Over the canvas while a batch runs: how far it is, and at a card it stopped at (Proxyshop's
  // manual editing), the buttons to save it and go on, skip it, or stop. Then what was made.
  const total = $derived(batch.items.length);
</script>

{#if batch.running || batch.finished}
  <div class="bar" role="status" aria-label="Batch">
    {#if batch.running}
      <strong>Batch {batch.at + 1} of {total}</strong>
      <span class="what">{batch.current?.name ?? ""}</span>
      {#if batch.waiting}
        <span class="hint">Edit this card, then:</span>
        <button class="primary" onclick={() => batch.choose("save")} title="Save this card as it is now and make the next">Save and continue</button>
        <button onclick={() => batch.choose("skip")} title="Leave this card out and make the next">Skip</button>
        <button onclick={() => batch.choose("stop")} title="Stop the batch here; the cards saved so far stay">Stop</button>
      {:else}
        <span class="hint">{card.filling || "Making the card…"}</span>
        <button onclick={() => (batch.stopping = true)} title="Stop after this card">Stop</button>
      {/if}
    {:else}
      <strong>Batch done</strong>
      <span class="what">{batch.done} saved{batch.failed ? `, ${batch.failed} could not be made` : ""}</span>
      {#if batch.failed}<span class="hint" title={batch.items.filter((i) => i.state === "failed").map((i) => `${i.name || i.path}: ${i.note}`).join("\n")}>(hover for why)</span>{/if}
      {#if batch.setup?.out}<button onclick={() => native.openFolder(batch.setup!.out).catch(() => {})}>Show folder</button>{/if}
      <button onclick={() => (card.showBatch = true)} title="See the list">List…</button>
      <button class="quiet" onclick={() => batch.close()} title="Close">×</button>
    {/if}
  </div>
{/if}

<style>
  .bar { position: fixed; top: 84px; left: 50%; transform: translateX(-50%); z-index: 40; display: flex; align-items: center; gap: 10px; padding: 6px 10px 6px 14px; background: var(--bg-panel); border: 1px solid var(--edge); border-radius: 8px; box-shadow: var(--bevel-out), 0 8px 24px rgba(0, 0, 0, 0.5); font-size: 13px; max-width: calc(100vw - 40px); }
  .what { max-width: 260px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .hint { color: var(--text-dim); font-size: 12px; white-space: nowrap; }
</style>
