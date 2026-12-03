<script lang="ts">
  import type { Snippet } from "svelte";

  // One line of a Menu: what it does, and its shortcut if it has one.
  let { onclick, keys, danger = false, children }: { onclick: () => void; keys?: string; danger?: boolean; children: Snippet } = $props();
</script>

<button role="menuitem" class:danger {onclick}>{@render children()}{#if keys} <kbd>{keys}</kbd>{/if}</button>

<style>
  button { display: flex; justify-content: space-between; gap: 16px; background: none; border: none; border-radius: var(--radius); padding: 5px 8px; text-align: left; }
  button:hover { background: var(--selected); }
  button.danger:hover { background: var(--danger); }
</style>
