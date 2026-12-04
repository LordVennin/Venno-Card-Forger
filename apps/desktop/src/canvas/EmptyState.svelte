<script lang="ts">
  import { hasNative } from "../lib/native";
  import { ed } from "../state/editor.svelte";
</script>

<!-- With nothing open, the canvas says how to begin. -->
<div class="empty">
  {#if !ed.core}
    <p>Starting…</p>
  {:else if hasNative}
    <p><strong>Nothing is open yet.</strong></p>
    <p>Choose a template and find a card with the buttons in the middle of the top bar to start one, open a saved card with <em>File › Open…</em>, or bring in Proxyshop templates with <em>Templates › Import PSDs…</em> or <em>Download templates…</em></p>
  {:else}
    <p>Templates and cards are opened in the desktop app.</p>
  {/if}
</div>

<style>
  .empty { position: absolute; inset: 0; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 4px; padding: 24px; text-align: center; color: var(--text-dim); pointer-events: none; z-index: 1; }
  .empty p { margin: 0; max-width: 420px; line-height: 1.5; }
  .empty strong { color: var(--text-strong); }
</style>
