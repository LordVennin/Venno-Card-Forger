<script lang="ts">
  import { card, fileName } from "../state/card.svelte";
  import { importTemplates } from "../state/card-panel.svelte";
  import { ed } from "../state/editor.svelte";
</script>

<!-- The template library: importing PSDs, downloading Proxyshop's templates, settings, fonts. -->
<h2>Templates</h2>
<div class="row">
  <button onclick={() => importTemplates()} disabled={ed.busy || !!card.importing} title="Convert Proxyshop template PSDs into templates this app can use. Several can be chosen at once.">Import PSDs…</button>
  <span class="path">{card.templates.length} in the library</span>
  <button class="quiet push" onclick={() => (card.showSettings = true)} title="Where templates are kept, and where fonts are read from">Settings…</button>
</div>
<div class="row">
  <button onclick={() => (card.showDownloads = true)} disabled={ed.busy || !!card.importing} title="Download templates from Proxyshop's list and import them, as many as you like at once">Download templates…</button>
</div>
{#if card.importing}
  {@const importing = card.importing}
  <p class="note">
    {importing.count > 1 ? `${importing.index + 1} of ${importing.count}: ` : ""}{importing.file}:
    {importing.phase === "reading" ? `reading, ${importing.percent}%` : importing.phase === "converting" ? `converting, ${importing.percent}%` : "writing…"}
  </p>
  <progress max="100" value={importing.phase === "finishing" ? 100 : importing.percent}></progress>
{/if}
<div class="row">
  <span class="path">{card.settings.fontsDir ? `${card.fontCount} fonts loaded from ${fileName(card.settings.fontsDir)}` : "No fonts folder chosen: see Settings"}</span>
</div>

<style>
  .push { margin-left: auto; }
  progress { width: 100%; }
  h2 { font-size: 12px; text-transform: uppercase; letter-spacing: 0.08em; color: #9a9ca3; margin: 8px 0 0; }
  .row { display: flex; flex-wrap: wrap; gap: 6px; align-items: center; }
  .path { color: #9a9ca3; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  button { background: #3a3d43; color: inherit; border: 1px solid #50545c; border-radius: 4px; padding: 4px 10px; font: inherit; white-space: nowrap; }
  button:disabled { opacity: 0.4; }
  .quiet { background: none; border: none; color: #8ea1e1; text-align: left; padding: 0; }
  .note { color: #9a9ca3; margin: 0; font-size: 12px; }
</style>
