<script lang="ts">
  import { panels } from "../state/panels.svelte";

  // The folder tab on the layers panel's left edge (on the window's right edge while the panel is
  // hidden): a click, or L, hides and shows the panel.
</script>

<button class="tab" class:open={panels.layersOpen} onclick={() => panels.toggleLayers()} title={panels.layersOpen ? "Hide the layers (L)" : "Show the layers (L)"} aria-expanded={panels.layersOpen}>
  <span>Layers</span><kbd>L</kbd>
</button>

<style>
  .tab {
    position: absolute;
    right: 100%;
    top: 48px;
    z-index: 5;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
    width: 24px;
    padding: 12px 0;
    background: linear-gradient(90deg, #262a30, var(--bg-panel));
    border: 1px solid var(--edge);
    border-right: none;
    border-radius: 9px 0 0 9px;
    color: var(--text-dim);
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    box-shadow: inset 1px 1px 0 var(--hi), -3px 2px 8px rgba(0, 0, 0, 0.4);
  }
  .tab:hover:not(:disabled) { background: linear-gradient(90deg, #2e3239, var(--bg-panel)); color: var(--text); }
  .tab.open { color: var(--accent-hi); }
  span { writing-mode: vertical-rl; transform: rotate(180deg); }
  kbd { padding: 0 3px; border: 1px solid var(--border); border-radius: 3px; letter-spacing: 0; }
</style>
