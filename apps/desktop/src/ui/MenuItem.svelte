<script lang="ts">
  import type { Snippet } from "svelte";

  // One line of a Menu: what it does, and its shortcut if it has one.
  let { onclick, keys, danger = false, disabled = false, title, children }: { onclick: () => void; keys?: string; danger?: boolean; disabled?: boolean; title?: string; children: Snippet } = $props();
</script>

<button role="menuitem" class:danger {disabled} {title} {onclick}>{@render children()}{#if keys} <kbd>{keys}</kbd>{/if}</button>

<style>
  button { display: flex; justify-content: space-between; gap: 24px; background: none; border: none; border-radius: var(--radius); padding: 5px 8px; text-align: left; }
  button:hover:not(:disabled) { background: var(--selected); }
  button.danger:hover:not(:disabled) { background: var(--danger); }
</style>
