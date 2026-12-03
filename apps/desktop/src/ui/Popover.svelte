<script lang="ts">
  import type { Snippet } from "svelte";

  // A button that opens a small panel under it, for a choice that needs a setting first (how to
  // fill, how far to feather). A click anywhere else or Escape closes it. The panel is handed a
  // function that closes it, for its own buttons.
  let {
    label,
    title,
    disabled = false,
    end = false,
    quiet = false,
    small = false,
    children,
  }: {
    label: string;
    title?: string;
    disabled?: boolean;
    /** Line the panel up with the button's right edge (for a button near the window's right side). */
    end?: boolean;
    /** Show the button as a quiet one, like a link. */
    quiet?: boolean;
    /** A small button, as beside other small buttons. */
    small?: boolean;
    children: Snippet<[() => void]>;
  } = $props();

  let open = $state(false);
  let button = $state<HTMLButtonElement>();
  let panel = $state<HTMLElement>();
  let at = $state({ left: "auto", right: "auto", top: "0px" });

  function toggle() {
    if (open) return close();
    const r = button!.getBoundingClientRect();
    at = end ? { left: "auto", right: `${Math.max(8, window.innerWidth - r.right)}px`, top: `${r.bottom + 6}px` } : { left: `${Math.max(8, r.left)}px`, right: "auto", top: `${r.bottom + 6}px` };
    open = true;
  }

  /** Under the button if there is room, above it if not. */
  function place(node: HTMLElement) {
    const r = button!.getBoundingClientRect();
    if (r.bottom + 6 + node.offsetHeight > window.innerHeight - 8) at = { ...at, top: `${Math.max(8, r.top - 6 - node.offsetHeight)}px` };
  }

  function close() {
    open = false;
  }

  function outside(e: PointerEvent) {
    if (open && !panel?.contains(e.target as Node) && !button?.contains(e.target as Node)) close();
  }
</script>

<svelte:window onpointerdown={outside} onkeydowncapture={(e) => open && e.key === "Escape" && (e.preventDefault(), close())} />

<button bind:this={button} {title} {disabled} class:active={open} class:quiet class:small aria-expanded={open} onclick={toggle}>{label}</button>
{#if open}
  <div class="panel" bind:this={panel} use:place style:left={at.left} style:right={at.right} style:top={at.top} role="dialog" aria-label={label}>
    {@render children(close)}
  </div>
{/if}

<style>
  .panel { position: fixed; z-index: 60; display: flex; flex-direction: column; gap: 8px; padding: 10px; background: var(--bg-bar); border: 1px solid var(--edge); border-radius: var(--radius-lg); box-shadow: var(--bevel-out), var(--shadow-pop); font-size: 13px; }
</style>
