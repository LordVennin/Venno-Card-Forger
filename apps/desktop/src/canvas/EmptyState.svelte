<script lang="ts">
  import { hasNative } from "../lib/native";
  import { card } from "../state/card.svelte";
  import { ed } from "../state/editor.svelte";
</script>

<!-- With nothing open, the canvas says how to begin. -->
<div class="empty">
  {#if !ed.core}
    <p>Starting…</p>
  {:else if hasNative}
    <p><strong>Nothing is open yet.</strong></p>
    <div class="start">
      <button class="primary" onclick={() => (card.showProxy = true)} title="A card by name, the set it is from, and the template to build it on (Ctrl+N)">Create a proxy…</button>
      <button onclick={() => (card.showCustom = true)} title="Write a card of your own, as a list to fill out">Custom card…</button>
    </div>
    <p>Or open a saved card with <em>File › Open…</em>. More templates: <em>Templates › Download templates…</em> or <em>Import PSDs…</em></p>
  {:else}
    <p>Templates and cards are opened in the desktop app.</p>
  {/if}
</div>

<style>
  .empty { position: absolute; inset: 0; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 4px; padding: 24px; text-align: center; color: var(--text-dim); pointer-events: none; z-index: 1; }
  .empty p { margin: 0; max-width: 420px; line-height: 1.5; }
  .empty strong { color: var(--text-strong); }
  .start { display: flex; gap: 8px; margin: 10px 0; pointer-events: auto; }
</style>
