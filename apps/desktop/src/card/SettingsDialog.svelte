<script lang="ts">
  import { native } from "../lib/native";
  import { card } from "../state/card.svelte";
  import { chooseFonts, fail, moveLibrary } from "../state/card-panel.svelte";
</script>

<!-- Where the template library is kept, and where fonts are read from. -->
<div class="backdrop" role="presentation" onclick={(e) => e.target === e.currentTarget && (card.showSettings = false)}>
  <div class="dialog" role="dialog" aria-label="Settings">
    <h2>Settings</h2>
    <h3>Template library</h3>
    <p class="note">Imported templates are kept here. Changing this switches to another folder; nothing is moved.</p>
    <code class="where" title={card.settings.templatesIn}>{card.settings.templatesIn}</code>
    <div class="row">
      <button onclick={() => native.showTemplates().catch(fail("The folder could not be opened"))}>Show folder</button>
      <button onclick={() => moveLibrary(null)} disabled={!!card.importing}>Use another folder…</button>
      {#if card.settings.templatesFolder}
        <button onclick={() => moveLibrary("")} disabled={!!card.importing} title={card.settings.templatesDefault}>Use the default</button>
      {/if}
    </div>
    <h3>Fonts</h3>
    <p class="note">Card fonts (Beleren, Plantin, Proxyglyph…) are read from this folder.</p>
    <code class="where" title={card.settings.fontsDir}>{card.settings.fontsDir || "not chosen"}</code>
    <div class="row">
      <button onclick={chooseFonts}>Choose folder…</button>
    </div>
    <div class="row end">
      <button onclick={() => (card.showSettings = false)}>Done</button>
    </div>
  </div>
</div>

<style>
  .backdrop { position: fixed; inset: 0; background: rgba(0, 0, 0, 0.5); display: flex; align-items: center; justify-content: center; z-index: 50; }
  .dialog { background: #2b2d31; border: 1px solid #50545c; border-radius: 6px; padding: 16px; width: min(520px, 92vw); display: flex; flex-direction: column; gap: 8px; color: #dbdee1; }
  .dialog h2 { margin: 0; }
  .dialog h3 { margin: 6px 0 0; font-size: 13px; color: #b5b7bd; }
  .where { display: block; padding: 4px 6px; background: #1e1f22; border-radius: 4px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 12px; }
  .row.end { justify-content: flex-end; }
  h2 { font-size: 12px; text-transform: uppercase; letter-spacing: 0.08em; color: #9a9ca3; margin: 8px 0 0; }
  .row { display: flex; flex-wrap: wrap; gap: 6px; align-items: center; }
  button { background: #3a3d43; color: inherit; border: 1px solid #50545c; border-radius: 4px; padding: 4px 10px; font: inherit; white-space: nowrap; }
  button:disabled { opacity: 0.4; }
  .note { color: #9a9ca3; margin: 0; font-size: 12px; }
</style>
