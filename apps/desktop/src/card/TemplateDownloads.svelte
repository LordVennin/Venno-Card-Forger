<script lang="ts">
  // Download templates from Proxyshop's own list: tick the ones wanted, and
  // each is downloaded, unpacked, imported into the library and its download
  // thrown away, one after another. One that fails does not stop the rest.
  import { onDestroy } from "svelte";
  import Dialog from "../ui/Dialog.svelte";
  import { importPsds, type ImportStatus } from "../lib/importing";
  import { native, type Downloadable, type DownloadProgress } from "../lib/native";

  let {
    close,
    imported,
    say,
    start,
  }: {
    close: () => void;
    /** For the app's own check: download these at once, without clicking. */
    start?: string[];
    /** A template is in the library: show it in the list. */
    imported: (name: string) => void | Promise<void>;
    say: (text: string) => void;
  } = $props();

  let catalog = $state<Downloadable[]>([]);
  let chosen = $state<Record<string, boolean>>({});
  let running = $state(false);
  let stopping = $state(false);
  /** What is happening now: which template, at which step, how far. */
  let current = $state<{ file: string; index: number; count: number; step: string; percent: number | null } | null>(null);
  let results = $state<{ file: string; ok: boolean; note: string }[]>([]);
  let failure = $state("");

  const mb = (bytes: number) => (bytes >= 1e9 ? `${(bytes / 1e9).toFixed(1)} GB` : `${Math.round(bytes / 1e6)} MB`);
  const picked = $derived(catalog.filter((t) => chosen[t.file]));
  const total = $derived(picked.reduce((n, t) => n + t.bytes, 0));

  async function refresh() {
    try {
      catalog = await native.templateCatalog();
    } catch (err) {
      failure = `The list could not be read: ${err instanceof Error ? err.message : err}`;
    }
  }
  refresh().then(() => {
    // Start with everything not yet in the library ticked.
    chosen = Object.fromEntries(catalog.map((t) => [t.file, start ? start.includes(t.file) : !t.installed]));
    if (start?.length) run();
  });

  // Bring each template into view as its download starts (once: progress updates come many times
  // a second, and scrolling back each time would fight the user scrolling the list meanwhile).
  let list = $state<HTMLElement>();
  let shown = "";
  $effect(() => {
    const file = current?.file;
    if (!file || file === shown) return;
    shown = file;
    list?.querySelector(`[data-file="${CSS.escape(file)}"]`)?.scrollIntoView({ block: "nearest" });
  });

  let unlisten: (() => void) | null = null;
  native.onDownloadProgress((p: DownloadProgress) => {
    if (current && p.file === current.file) current = { ...current, step: p.phase === "downloading" ? "downloading" : "unpacking", percent: p.total ? Math.round((100 * p.done) / p.total) : null };
  }).then((stop) => (unlisten = stop));
  onDestroy(() => unlisten?.());

  function tickAll(on: boolean, onlyMissing = false) {
    chosen = Object.fromEntries(catalog.map((t) => [t.file, on && !(onlyMissing && t.installed)]));
  }

  async function run() {
    const queue = picked.map((t) => t.file);
    if (!queue.length) return;
    running = true;
    stopping = false;
    results = [];
    for (const [index, file] of queue.entries()) {
      if (stopping) break;
      current = { file, index, count: queue.length, step: "downloading", percent: 0 };
      try {
        const psd = await native.downloadTemplate(file);
        if (stopping) throw new Error("Stopped.");
        const outcome = await importPsds([psd], (s: ImportStatus) => {
          current = { file, index, count: queue.length, step: s.phase === "reading" ? "reading" : s.phase === "converting" ? "importing" : "writing", percent: s.percent };
        });
        if (outcome.failed.length) throw new Error(outcome.failed[0]!.error);
        const one = outcome.imported[0]!;
        results = [...results, { file, ok: true, note: one.warnings ? `${one.warnings} import warning${one.warnings === 1 ? "" : "s"}` : "" }];
        await imported(one.name);
      } catch (err) {
        results = [...results, { file, ok: false, note: err instanceof Error ? err.message : String(err) }];
      } finally {
        await native.discardDownload(file).catch(() => {});
      }
    }
    current = null;
    running = false;
    await refresh();
    const ok = results.filter((r) => r.ok).length;
    const bad = results.length - ok;
    say(`Downloaded and imported ${ok} template${ok === 1 ? "" : "s"}${bad ? `; ${bad} did not come in (see Download templates)` : ""}${stopping ? "; stopped" : ""}`);
  }

  function stop() {
    stopping = true;
    native.cancelDownload().catch(() => {});
  }
</script>

<Dialog label="Download templates" width="min(640px, 94vw)" closable={!running} onclose={close}>
  <h2>Download templates</h2>
  <p class="note">The templates in Proxyshop's downloader (and its plugins' and WarpDandy's), from the same places Proxyshop gets them. Each is downloaded, unpacked and imported into your library, then the download is thrown away.</p>
  {#if failure}<p class="warning">{failure}</p>{/if}

  {#if !running}
    <div class="row ticks">
      <button class="small" onclick={() => tickAll(true, true)} title="Tick every template that is not in your library yet">Tick the missing ones</button>
      <button class="small" onclick={() => tickAll(true)}>Tick all</button>
      <button class="small" onclick={() => tickAll(false)}>Untick all</button>
    </div>
  {/if}
  <ul class="list" bind:this={list}>
    {#each catalog as t (t.file)}
      {@const result = results.find((r) => r.file === t.file)}
      <li data-file={t.file} class:done={result?.ok} class:failed={result && !result.ok}>
        <label>
          <input type="checkbox" bind:checked={chosen[t.file]} disabled={running} />
          <span class="name">{t.file}</span>
          <span class="size" title={t.bytes ? undefined : "A plugin template: its size is known once it is downloaded"}>{t.bytes ? mb(t.bytes) : "?"}</span>
          {#if t.installed}<span class="badge">in library</span>{/if}
        </label>
        <div class="about">{t.draws.join(" · ")}{t.about ? ` — ${t.about}` : ""}</div>
        {#if current?.file === t.file}
          <div class="about">{current.step}{current.percent !== null ? `, ${current.percent}%` : "…"}</div>
          <progress max="100" value={current.percent ?? undefined}></progress>
        {:else if result}
          <div class="about">{result.ok ? "imported" : "not imported"}{result.note ? `: ${result.note}` : ""}</div>
        {/if}
      </li>
    {/each}
  </ul>

  <div class="row end">
    {#if running}
      <span class="note grow">{current ? `${current.index + 1} of ${current.count}: ${current.file}, ${current.step}${current.percent !== null ? ` ${current.percent}%` : "…"}` : ""}</span>
      <button onclick={stop} disabled={stopping}>{stopping ? "Stopping…" : "Stop"}</button>
    {:else}
      <span class="note grow">{picked.length} chosen, about {mb(total)} to download</span>
      <button onclick={close}>Close</button>
      <button class="primary" onclick={run} disabled={!picked.length}>Download {picked.length || ""}</button>
    {/if}
  </div>
</Dialog>

<style>
  h2 { margin: 0; }
  .row.end { justify-content: flex-end; }
  .list { list-style: none; margin: 0; padding: 0; overflow-y: auto; flex: 1; min-height: 120px; border: 1px solid var(--border-soft); border-radius: var(--radius); }
  .list li { padding: 6px 8px; border-bottom: 1px solid var(--border-soft); }
  .list li.done { background: var(--good-bg); }
  .list li.failed { background: var(--bad-bg); }
  label { gap: 8px; color: inherit; }
  .name { font-weight: 600; }
  .size { color: var(--text-dim); font-size: 12px; }
  .badge { font-size: 11px; color: var(--good-soft); border: 1px solid var(--good-line); border-radius: 3px; padding: 0 4px; }
  .about { color: var(--text-dim); font-size: 12px; margin-left: 24px; }
  progress { width: calc(100% - 24px); margin-left: 24px; }
  .ticks { gap: 6px; }
</style>
