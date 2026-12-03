<script lang="ts">
  import Dialog from "../ui/Dialog.svelte";
  import ThemePicker from "../ui/ThemePicker.svelte";
  import { native } from "../lib/native";
  import { card } from "../state/card.svelte";
  import { chooseFonts, fail, moveLibrary } from "../state/card-panel.svelte";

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
  <p class="note">Card fonts (Beleren, Plantin, Proxyglyph…) are read from this folder.</p>
  <code class="where" title={card.settings.fontsDir}>{card.settings.fontsDir || "not chosen"}</code>
  <div class="row">
    <button onclick={chooseFonts}>Choose folder…</button>
  </div>
  <div class="row end">
    <button onclick={close}>Done</button>
  </div>
</Dialog>

<style>
  h2 { margin: 0; }
  h3 { margin: 6px 0 0; font-size: 13px; color: var(--text-label); }
  .where { display: block; padding: 5px 8px; background: var(--bg-field); border: 1px solid var(--border); box-shadow: var(--bevel-in); border-radius: var(--radius); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 12px; }
  .row.end { justify-content: flex-end; }
</style>
