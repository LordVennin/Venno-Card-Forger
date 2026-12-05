<script lang="ts">
  import Dialog from "../ui/Dialog.svelte";
  import TemplatePicker from "./TemplatePicker.svelte";
  import { native } from "../lib/native";
  import { card, fileName, TIER_NAMES } from "../state/card.svelte";
  import { addPictures, batch, runBatch } from "../state/batch.svelte";

  // File › Batch…: many cards at once, from pictures named after their cards, as Proxyshop does it.
  // Each is made on the template chosen, filled, and saved in the folder chosen; with "stop at each
  // card" the batch waits in the editor until each one is saved (Proxyshop's manual editing).

  let folder = $state(card.folder || card.templates.find((t) => t.folder === "cardsmith-normal")?.folder || card.templates.find((t) => t.buildable)?.folder || "");
  let looks = $state<string[]>([]);
  let look = $state("");
  let out = $state(localStorage.getItem("cardsmith.batchOut") ?? "");
  let stopEach = $state(localStorage.getItem("cardsmith.batchStop") === "1");
  let alsoDocument = $state(localStorage.getItem("cardsmith.batchDoc") === "1");
  let problem = $state("");

  $effect(() => {
    const chosen = folder;
    look = "";
    void native.templateLooks(chosen).then((l) => chosen === folder && (looks = l)).catch(() => (looks = []));
  });

  const waiting = $derived(batch.items.filter((i) => i.state === "waiting"));
  const unnamed = $derived(waiting.filter((i) => !i.name).length);

  async function addFolder() {
    const dir = await native.chooseFolder("Choose a folder of art");
    if (dir) await addPictures(await native.picturesIn(dir).catch(() => []));
  }
  async function chooseOut() {
    const dir = await native.chooseFolder("Choose where the cards are saved");
    if (dir) out = dir;
  }
  function start() {
    if (!out) return void (problem = "Choose where the cards are saved.");
    try {
      localStorage.setItem("cardsmith.batchOut", out);
      localStorage.setItem("cardsmith.batchStop", stopEach ? "1" : "0");
      localStorage.setItem("cardsmith.batchDoc", alsoDocument ? "1" : "0");
    } catch {
      // Remembering the choices is a convenience.
    }
    card.showBatch = false;
    void runBatch({ folder, look, out, stopEach, alsoDocument });
  }
  const describe = (i: (typeof batch.items)[number]) => (i.name ? `${i.name}${i.set ? ` · ${i.set.toUpperCase()}${i.number ? ` ${i.number}` : ""}` : ""}` : "Not a card name");
</script>

<Dialog label="Batch" width="min(620px, 94vw)" onclose={() => (card.showBatch = false)}>
  <div class="batch">
    <h3>Make many cards at once</h3>
    <p class="note">Name each picture after its card, as Proxyshop does: <code>Llanowar Elves (Kev Walker) [M10] {"{"}190{"}"}.png</code>. The artist, set and number are optional; without a set, Scryfall's usual printing of the card is used.</p>

    <div class="row">
      <button onclick={async () => addPictures(await native.choosePictures())}>Add pictures…</button>
      <button onclick={addFolder}>Add a folder…</button>
      <span class="grow"></span>
      {#if batch.items.length && !batch.running}<button class="small" onclick={() => (batch.items = [])}>Clear the list</button>{/if}
    </div>
    <ul class="list" aria-label="Pictures">
      {#each batch.items as item, n (item.path)}
        <li class:bad={!item.name} class:done={item.state === "saved"} class:failed={item.state === "failed"}>
          <span class="file" title={item.path}>{fileName(item.path)}</span>
          <span class="card" title={item.note ?? ""}>{item.state === "waiting" ? describe(item) : `${item.state === "saved" ? "Saved" : item.state === "failed" ? "Failed" : item.state === "skipped" ? "Skipped" : "…"}${item.note && item.state === "failed" ? `: ${item.note}` : ""}`}</span>
          <button class="quiet x" title="Take it off the list" onclick={() => batch.items.splice(n, 1)}>×</button>
        </li>
      {:else}
        <li class="empty">No pictures yet.</li>
      {/each}
    </ul>

    <div class="form">
      <label for="b-template">Template</label>
      <TemplatePicker id="b-template" bind:value={folder} />
      {#if looks.length}
        <label for="b-look">Look</label>
        <select id="b-look" bind:value={look}>
          <option value="">{looks[0]}</option>
          {#each looks.slice(1) as l}<option value={l}>{l}</option>{/each}
        </select>
      {/if}
      <label for="b-fill">Fill around</label>
      <select id="b-fill" bind:value={card.tier} title="How the space the art leaves is filled">
        <option value="auto">Automatic</option>
        {#each card.tiers as t}<option value={t.id}>{TIER_NAMES[t.id]}{t.ok ? "" : " (not installed)"}</option>{/each}
        <option value="none">No fill</option>
      </select>
      <label for="b-out">Save in</label>
      <div class="row nowrap">
        <input id="b-out" class="grow" readonly value={out} placeholder="Choose a folder" title={out} />
        <button onclick={chooseOut}>Choose…</button>
      </div>
      <span></span>
      <label class="check"><input type="checkbox" bind:checked={stopEach} /> Stop at each card so I can edit it before it is saved</label>
      <span></span>
      <label class="check"><input type="checkbox" bind:checked={alsoDocument} /> Also save each as an editable .cardsmith</label>
    </div>

    {#if problem}<p class="warning">{problem}</p>{/if}
    <div class="row end">
      <span class="note grow">{waiting.length} {waiting.length === 1 ? "card" : "cards"} to make{unnamed ? `; ${unnamed} not named after a card, which will be skipped` : ""}</span>
      <button onclick={() => (card.showBatch = false)}>Cancel</button>
      <button class="primary" disabled={!waiting.length || !folder || batch.running} onclick={start}>Start</button>
    </div>
  </div>
</Dialog>

<style>
  .batch { display: flex; flex-direction: column; gap: 10px; min-height: 0; }
  h3 { margin: 0; }
  .note { margin: 0; font-size: 12px; color: var(--text-dim); }
  code { font-size: 11px; }
  .list { list-style: none; margin: 0; padding: 0; max-height: 34vh; overflow: auto; border: 1px solid var(--border); border-radius: var(--radius); background: var(--bg-field); box-shadow: var(--bevel-in); }
  .list li { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr) auto; gap: 10px; align-items: center; padding: 4px 8px; border-bottom: 1px solid var(--edge); font-size: 12px; }
  .list li.empty { display: block; color: var(--text-dim); }
  .file, .card { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .card { color: var(--text-dim); }
  li.bad .card, li.failed .card { color: var(--warning); }
  li.done .card { color: var(--accent-hi); }
  .x { padding: 0 4px; }
  .check { display: flex; align-items: center; gap: 6px; text-align: left; justify-self: start; }
  .row.end { justify-content: flex-end; align-items: center; }
</style>
