<script lang="ts">
  import Popover from "../ui/Popover.svelte";
  import { card, fileName } from "../state/card.svelte";
  import { importTemplates } from "../state/card-panel.svelte";
  import { ed } from "../state/editor.svelte";

  // The template library's chores, behind one button beside the template: importing Proxyshop
  // PSDs, downloading Proxyshop's templates, and where templates and fonts are kept.
</script>

<Popover label="Library…" end title="Import or download templates, and where templates and fonts are kept">
  {#snippet children(close)}
    <p class="note">{card.templates.length} template{card.templates.length === 1 ? "" : "s"} in the library</p>
    <button onclick={() => (close(), importTemplates())} disabled={ed.busy || !!card.importing} title="Convert Proxyshop template PSDs into templates this app can use. Several can be chosen at once.">Import PSDs…</button>
    <button onclick={() => (close(), (card.showDownloads = true))} disabled={ed.busy || !!card.importing} title="Download templates from Proxyshop's list and import them, as many as you like at once">Download templates…</button>
    <button onclick={() => (close(), (card.showSettings = true))} title="Where templates are kept, and where fonts are read from">Settings…</button>
    <p class="note">{card.settings.fontsDir ? `${card.fontCount} fonts loaded from ${fileName(card.settings.fontsDir)}` : "No fonts folder chosen: see Settings"}</p>
  {/snippet}
</Popover>
