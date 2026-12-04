<script lang="ts">
  // Offers to download the LaMa model where it is chosen and missing, and shows how far the
  // download has got. Nothing is downloaded without the click.
  import { installLama, lama, stopLama } from "../state/models.svelte";

  let { compact = false, ready }: { /** One small button, for a toolbar. */ compact?: boolean; /** Called once it is downloaded and ready. */ ready?: () => void } = $props();

  async function start() {
    if (await installLama()) ready?.();
  }
</script>

{#if lama.downloading}
  <span class="note">{lama.message}</span>
  <button class="small" onclick={stopLama} disabled={lama.stopping}>{lama.stopping ? "Stopping…" : "Stop"}</button>
{:else if compact}
  <button class="small" onclick={start} title="The LaMa model is not on this computer yet. Download it (about 240 MB, once) to fill with it.">Download LaMa…</button>
  {#if lama.error}<span class="warning" title={lama.error}>Not downloaded</span>{/if}
{:else}
  <p class="note">The LaMa model is not on this computer yet. It is about 240 MB, downloaded once; until then PatchMatch fills instead.</p>
  <div class="row"><button class="download-lama" onclick={start}>Download the LaMa model</button></div>
  {#if lama.error}<p class="warning">{lama.error}</p>{/if}
{/if}

<style>
  .note { color: var(--text-dim, #9a9ca3); font-size: 12px; margin: 0; }
  .warning { color: var(--warning, #f0b232); font-size: 12px; margin: 0; }
</style>
