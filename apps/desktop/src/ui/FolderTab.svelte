<script lang="ts">
  // A folder tab on a side panel's edge, toward the canvas (on the window's edge while the panel is
  // hidden): a click, or its key, hides and shows the panel. The panel it is in is `position: relative`
  // and lets it show past its edge.
  let { label, keys, open, side, ontoggle }: { label: string; keys: string; open: boolean; side: "left" | "right"; ontoggle: () => void } = $props();
</script>

<button class="tab {side}" class:open onclick={ontoggle} title={open ? `Hide the ${label.toLowerCase()} (${keys})` : `Show the ${label.toLowerCase()} (${keys})`} aria-expanded={open}>
  <span>{label}</span><kbd>{keys}</kbd>
</button>

<style>
  .tab {
    position: absolute;
    top: 48px;
    z-index: 5;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
    width: 24px;
    padding: 12px 0;
    border: 1px solid var(--edge);
    color: var(--text-dim);
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.08em;
    text-transform: uppercase;
  }
  /* A panel on the right has its tab on its left edge, and the other way round. */
  .tab.right { right: 100%; border-right: none; border-radius: 9px 0 0 9px; background: linear-gradient(90deg, #262a30, var(--bg-panel)); box-shadow: inset 1px 1px 0 var(--hi), -3px 2px 8px rgba(0, 0, 0, 0.4); }
  .tab.left { left: 100%; border-left: none; border-radius: 0 9px 9px 0; background: linear-gradient(270deg, #262a30, var(--bg-panel)); box-shadow: inset -1px 1px 0 var(--hi), 3px 2px 8px rgba(0, 0, 0, 0.4); }
  .tab.right:hover:not(:disabled) { background: linear-gradient(90deg, #2e3239, var(--bg-panel)); color: var(--text); }
  .tab.left:hover:not(:disabled) { background: linear-gradient(270deg, #2e3239, var(--bg-panel)); color: var(--text); }
  .tab.open { color: var(--accent-hi); }
  .right span { writing-mode: vertical-rl; transform: rotate(180deg); }
  .left span { writing-mode: vertical-rl; }
  kbd { padding: 0 3px; border: 1px solid var(--border); border-radius: 3px; letter-spacing: 0; }
</style>
