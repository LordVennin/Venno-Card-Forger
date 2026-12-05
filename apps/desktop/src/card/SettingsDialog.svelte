<script lang="ts">
  import Dialog from "../ui/Dialog.svelte";
  import ThemePicker from "../ui/ThemePicker.svelte";
  import { native } from "../lib/native";
  import { card } from "../state/card.svelte";
  import { chooseFonts, downloadFonts, fail, installFonts, moveLibrary, saveSettings } from "../state/card-panel.svelte";

  const close = () => (card.showSettings = false);
</script>

<!-- The colour theme, where the template library is kept, and where fonts are read from. -->
<Dialog label="Settings" onclose={close}>
  <h2 class="heading">Settings</h2>
  <h3>Colour theme</h3>
  <ThemePicker />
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
  <p class="note">Proxyshop's card fonts (Beleren, Plantin, Proxyglyph, Gotham…) are downloaded here by themselves. If they cannot be (no internet, or Proxyshop's copies are gone), install font files by hand.</p>
  <code class="where" title={card.settings.fontsOwn}>{card.settings.fontsOwn}</code>
  <p class="note">{card.settings.fontsOwnCount} {card.settings.fontsOwnCount === 1 ? "font" : "fonts"} there.</p>
  <div class="row">
    <button onclick={downloadFonts}>Download again</button>
    <button onclick={installFonts}>Install font files…</button>
    <button onclick={() => native.showFonts().catch(fail("The folder could not be opened"))}>Show folder</button>
  </div>
  <p class="note">Fonts are also read from a folder of your own, if you choose one; its fonts are used where the names are the same.</p>
  <code class="where" title={card.settings.fontsDir}>{card.settings.fontsDir || "none chosen"}</code>
  <div class="row">
    <button onclick={chooseFonts}>Choose folder…</button>
  </div>
  <h3>Drawing</h3>
  <label class="check"><input type="checkbox" checked={!!card.settings.safeDrawing} onchange={(e) => saveSettings({ safeDrawing: e.currentTarget.checked })} /> Safe drawing</label>
  <p class="note">Draws the window a slower way that some graphics drivers need. Turn it on only if parts of the window are sometimes left undrawn (bands of an old picture showing through). Takes effect the next time the app starts.</p>
  <div class="row end">
    <button onclick={close}>Done</button>
  </div>
</Dialog>

<style>
  h2 { margin: 0; }
  h3 { margin: 6px 0 0; font-size: 13px; color: var(--text-label); }
  .where { display: block; padding: 5px 8px; background: var(--bg-field); border: 1px solid var(--border); box-shadow: var(--bevel-in); border-radius: var(--radius); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 12px; }
  .row.end { justify-content: flex-end; }
  .check { display: flex; align-items: center; gap: 6px; font-size: 13px; }
</style>
