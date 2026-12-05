/**
 * The card panel's work: choose a template, find a card (or write one), give it art, and the
 * card is built on the canvas and rebuilt as its fields change. The fill around the art is made
 * on the native side and arrives when ready. Also the template library (import, download,
 * settings) and opening and saving documents.
 *
 * Only used with the native side (the desktop app): the panel is not shown in a plain browser.
 */
import type { BuildReport } from "../lib/core";
import { importPsds } from "../lib/importing";
import { withCard } from "./cardpng";
import { native, type Printing } from "../lib/native";
import { card, fileName, TIER_NAMES } from "./card.svelte";
import { demoDraw, demoDrag, demoFill, demoHeal, demoPan, demoReorder, demoResize, demoUi, demoSelect, demoType } from "./demo";
import { cardChanged as changed, cardOpened as opened } from "./document";
import { ed, type Tool } from "./editor.svelte";

const core = () => ed.core!;
const say = (text: string) => (ed.status = text);
export const fail = (what: string) => (err: unknown) => say(`${what}: ${err instanceof Error ? err.message : err}`);

/** Read the settings, the fill tiers, the sets, fonts and templates; then run the demo, if one was asked for. */
export function startCardPanel() {
  native
    .settings()
    .then(async (saved) => {
      card.settings = saved;
      card.tiers = await native.fillTiers();
      native
        .sets()
        .then((all) => (card.sets = all))
        .catch(() => {});
      // Proxyshop's fonts arrive in the background on a first run: load them when they do.
      void native.onFontsChanged(async (count) => {
        card.settings = await native.settings();
        await loadFonts();
        say(`Downloaded ${count} of Proxyshop's card font${count === 1 ? "" : "s"}`);
      });
      await Promise.all([loadFonts(), listTemplates()]);
      await demo();
    })
    .catch(fail("The app's settings could not be read"));
}

/**
 * For trying the whole path without clicking, as the app's own check does:
 * VITE_CARDSMITH_DEMO='{"template":"…","card":"…","art":"/path.png","tier":"patchmatch"}' pnpm dev
 */
async function demo() {
  const text = import.meta.env.VITE_CARDSMITH_DEMO as string | undefined;
  if (!text) return;
  const want = JSON.parse(text) as { select?: { at: [number, number]; then: string[] }; heal?: { path: [number, number][]; size: number }; click?: string[]; focus?: string; dragCheck?: string; download?: string[]; settings?: boolean; symbols?: string; panCheck?: string; resizeCheck?: boolean; uiTiming?: boolean; customCard?: Record<string, unknown>; batch?: { files: string[]; template: string; out: string; look?: string; stopEach?: boolean; wait?: number }; import?: string[]; open?: string; rename?: string; template: string; card: string; art?: string; tier?: string; export?: string; save?: string; fillSelection?: [number, number, number, number]; reorder?: boolean; type?: { layer: string; keys: string; keep?: boolean; newText?: boolean }; custom?: boolean; proxy?: { name: string; template?: string; wait?: number }; draw?: { tool: Tool; from: [number, number]; to: [number, number]; layer?: string }[]; set?: Record<string, unknown> };
  card.tier = want.tier ?? card.tier;
  const proxy = want.proxy;
  if (proxy) {
    // File › Create a proxy…, filled in as a person would, then (after `wait` ms) created.
    card.showProxy = true;
    await new Promise((r) => setTimeout(r, 600));
    const box = document.querySelector<HTMLInputElement>("#px-name");
    if (!box) return;
    box.value = proxy.name;
    box.dispatchEvent(new Event("input", { bubbles: true }));
    await new Promise((r) => setTimeout(r, 2500));
    const pick = document.querySelector<HTMLSelectElement>("#px-template");
    if (pick && proxy.template) {
      pick.value = proxy.template;
      pick.dispatchEvent(new Event("change", { bubbles: true }));
    }
    await new Promise((r) => setTimeout(r, proxy.wait ?? 0));
    document.querySelector<HTMLButtonElement>("[aria-label='Create a proxy'] .primary")?.click();
    return;
  }
  if (want.settings) {
    card.showSettings = true;
    return;
  }
  if (want.customCard) {
    // A custom card written as File › Custom card… would, on `template`, then exported if asked.
    await useCustomCard({ ...emptyCard(), ...want.customCard }, want.template);
    if (want.export) {
      await native.writeFile(want.export, await withCard(await core().exportPng()));
      say(`Exported to ${want.export}`);
    }
    return;
  }
  if (want.batch) {
    // A batch run as from File › Batch…; at a card it stops at, Save and continue after `wait` ms.
    const b = want.batch;
    const { addPictures, batch, runBatch } = await import("./batch.svelte");
    await addPictures(b.files);
    const running = runBatch({ folder: b.template, look: b.look ?? "", out: b.out, stopEach: !!b.stopEach, alsoDocument: false });
    while (batch.running) {
      await new Promise((r) => setTimeout(r, 200));
      if (batch.waiting) {
        await new Promise((r) => setTimeout(r, b.wait ?? 1000));
        batch.choose("save");
      }
    }
    await running;
    return;
  }
  if (want.download) {
    card.downloadNow = want.download;
    card.showDownloads = true;
    return;
  }
  if (want.import) {
    // PSDs imported into the library first, as Import PSDs… does.
    const outcome = await importTemplates(want.import);
    // The app's own check reads how long each step took.
    if (want.export) await native.writeFile(`${want.export}.import.json`, new TextEncoder().encode(JSON.stringify(outcome)));
    if (!want.template) return;
  }
  if (want.open) {
    // A saved card, reopened and changed through its form.
    await openDocument(want.open);
    if (want.rename) {
      edit("name", want.rename);
      await build();
    }
    if (want.export) await native.writeFile(want.export, await withCard(await core().exportPng()));
    say(`Reopened ${want.open}: form ${card.raw ? "restored" : "not restored"}`);
    return;
  }
  card.folder = want.template;
  await openTemplate();
  if (want.art) {
    await core().setArt(await native.artFile(want.art));
    card.artPath = want.art;
  }
  card.search = want.card;
  await find();
  if (want.reorder) say(await demoReorder());
  if (want.custom) {
    card.showCustom = true;
    await new Promise((r) => setTimeout(r, 800));
  }
  if (want.symbols !== undefined) {
    // The symbol browser, open on what `symbols` finds.
    card.showSymbols = true;
    await new Promise((r) => setTimeout(r, 400));
    const box = document.querySelector<HTMLInputElement>("[aria-label='Find a set']");
    if (box && want.symbols) {
      box.value = want.symbols;
      box.dispatchEvent(new Event("input", { bubbles: true }));
    }
    for (let i = 0; i < 50 && !document.querySelector(".grid .tile img"); i++) await new Promise((r) => setTimeout(r, 100));
  }
  // Click these, one after another, as a person would (CSS selectors; the first match of each).
  for (const selector of want.click ?? []) {
    (document.querySelector(selector) as HTMLElement | null)?.click();
    await new Promise((r) => setTimeout(r, 300));
  }
  if (want.focus) {
    ed.focusField = want.focus;
    say(`Credit lines: ${card.creditLines.map((l) => `${l.role} "${l.text}"`).join(", ") || "none"}`);
  }
  if (want.resizeCheck) say(`Folding the layers panel: ${await demoResize()}`);
  if (want.uiTiming) say(await demoUi(() => build()));
  if (want.panCheck) {
    const [withCopy, without] = await demoPan();
    await native.writeFile(`${want.panCheck}-copy.png`, withCopy!);
    await native.writeFile(`${want.panCheck}-empty.png`, without!);
    say("Pan check written");
  }
  if (want.dragCheck) {
    const result = await demoDrag();
    say(result);
    await native.writeFile(want.dragCheck, new TextEncoder().encode(result));
  }
  if (want.fillSelection) await demoFill(want.fillSelection);
  if (want.heal) await demoHeal(want.heal.path, want.heal.size);
  if (want.select) await demoSelect(want.select.at, want.select.then);
  if (want.type) await demoType(want.type);
  // Tool settings for what follows (e.g. { "shapeKind": "ellipse", "color": "#2060ff" }).
  if (want.set) Object.assign(ed, want.set);
  if (want.draw) await demoDraw(want.draw);
  if (want.save) await native.writeFile(want.save, await core().saveAvailable());
  if (want.export) {
    await native.writeFile(want.export, await withCard(await core().exportPng()));
    say(`Exported to ${want.export}`);
  }
}

// ---- folders ---------------------------------------------------------------------

/** Settings: where fonts are read from, and where the template library is kept (a fresh folder chosen, or "" for the default). */
export async function chooseFonts() {
  const picked = await native.chooseFolder("Choose the folder your fonts are in");
  if (!picked) return;
  await saveSettings({ fontsDir: picked });
  await loadFonts();
}

/** Settings › Download again: fetch Proxyshop's fonts that are missing, and say how it went. */
export async function downloadFonts() {
  say("Downloading Proxyshop's fonts…");
  const result = await native.downloadFonts();
  card.settings = await native.settings();
  if (result.got.length) await loadFonts();
  say(
    result.failed.length
      ? `${result.got.length} font${result.got.length === 1 ? "" : "s"} downloaded; ${result.failed.length} could not be (${result.failed.join(", ")}). Add them with Install font files….`
      : result.got.length
        ? `Downloaded ${result.got.length} font${result.got.length === 1 ? "" : "s"}`
        : "All of Proxyshop's fonts are already there",
  );
}

/** Settings › Install font files…: copy picked fonts into the app's own folder and load them. */
export async function installFonts() {
  const copied = await native.installFonts().catch(fail("The fonts could not be installed"));
  if (copied === null || copied === undefined) return;
  card.settings = await native.settings();
  await loadFonts();
  say(copied ? `Installed ${copied} font${copied === 1 ? "" : "s"}` : "None of those were font files");
}

export async function moveLibrary(to: string | null) {
  const picked = to ?? (await native.chooseFolder("Choose a folder to keep imported templates in"));
  if (picked === null) return;
  await saveSettings({ templatesFolder: picked });
  await listTemplates();
  say(`Templates are now kept in ${card.settings.templatesIn}`);
}

export async function saveSettings(change: Partial<{ templatesFolder: string; fontsDir: string; safeDrawing: boolean }>) {
  await native.saveSettings({ templatesFolder: card.settings.templatesFolder, fontsDir: card.settings.fontsDir, safeDrawing: !!card.settings.safeDrawing, ...change });
  card.settings = await native.settings();
}

/** Import Proxyshop PSDs into the template library, several at once if wanted. */
export async function importTemplates(paths?: string[]) {
  const chosen = paths ?? (await native.choosePsds());
  if (!chosen.length) return null;
  const before = new Set(card.templates.map((t) => t.folder));
  // The list shows each template as soon as it is in.
  const outcome = await importPsds(chosen, (status) => (card.importing = status), () => listTemplates()).finally(() => (card.importing = null));
  await listTemplates();
  const done = outcome.imported.map((t) => `${t.name} in ${Math.round(t.seconds.read + t.seconds.convert + t.seconds.write)} s${t.warnings ? ` (${t.warnings} warning${t.warnings === 1 ? "" : "s"})` : ""}`);
  const failed = outcome.failed.map((f) => `${f.file}: ${f.error}`);
  say([done.length ? `Imported ${done.join(", ")}` : "", failed.length ? `Not imported: ${failed.join("; ")}` : ""].filter(Boolean).join(". "));
  // With nothing open yet, open the first new template.
  const first = outcome.imported.find((t) => !before.has(t.name)) ?? outcome.imported[0];
  if (!card.folder && first && card.templates.some((t) => t.folder === first.name)) {
    card.folder = first.name;
    await openTemplate();
  }
  return outcome;
}

async function loadFonts() {
  const files = await native.fonts();
  let loaded = 0;
  for (const name of files) {
    try {
      await core().addFont(await native.font(name));
      loaded++;
    } catch {
      // Not a font this app can read; the status line says how many were.
    }
  }
  card.fontCount = loaded;
  if (!files.length) say("No card fonts yet: they download by themselves when the internet is there, or add them in Settings.");
  if (files.length) {
    changed();
    say(`Loaded ${loaded} of ${files.length} font files`);
    if (card.raw) rebuild();
  }
}

export async function listTemplates() {
  card.templates = await native.templates();
  if (!card.templates.length) say("No templates yet: use Templates › Import PSDs… or Download templates… to add Proxyshop templates.");
}

/** A template came in from the download dialog. With nothing open yet, the first one is opened. */
export async function downloaded(name: string) {
  await listTemplates();
  if (!card.folder && card.templates.some((t) => t.folder === name)) {
    card.folder = name;
    await openTemplate();
  }
}

// ---- template --------------------------------------------------------------------

export async function openTemplate() {
  if (!card.folder) return;
  // Another template draws its credit lines its own way.
  if (card.folder !== card.assetFolder) linesAfresh();
  ed.busy = true;
  say(`Opening ${card.folder}…`);
  try {
    const pack = await native.template(card.folder);
    await core().openTemplate(pack.doc, pack.manifest);
    card.styles = await core().templateStyles();
    if (!card.styles.includes(card.look)) card.look = "";
    card.assetFolder = card.folder;
    card.filePath = "";
    await opened();
    await loadImages();
    if (card.raw) await build();
    else say("Template open. Find a card, or write your own, to build it.");
  } catch (err) {
    fail("The template could not be opened")(err);
  } finally {
    ed.busy = false;
  }
}

/**
 * Fetch the images that layers now showing need. A template's other images are never
 * loaded. Called after anything that can show a layer: a build, an undo, a tick in the list.
 */
export async function loadImages() {
  if (!card.assetFolder) return;
  const missing = await core().missingAssets();
  if (!missing.length) return;
  const started = performance.now();
  const files = await Promise.all(missing.map((m) => native.templateAsset(card.assetFolder, m.path).catch(() => null)));
  const got = missing.map((m, i) => ({ id: m.id, data: files[i] })).filter((f): f is { id: string; data: Uint8Array<ArrayBuffer> } => f.data !== null);
  if (!got.length) return;
  await core().addAssets(got);
  card.imagesLoaded = `${got.length} template ${got.length === 1 ? "image" : "images"} in ${Math.round(performance.now() - started)} ms`;
  await changed();
}

// ---- files -----------------------------------------------------------------------

export async function saveDocument() {
  try {
    const name = String(card.side?.name ?? card.raw?.name ?? "card").replace(/[\\/:*?"<>|]/g, "") || "card";
    const path = await native.saveDocument(card.filePath || `${name}.cardsmith`, () => core().saveAvailable());
    if (!path) return;
    card.filePath = path;
    say(`Saved ${fileName(path)}`);
  } catch (err) {
    fail("The card could not be saved")(err);
  }
}

export async function openDocument(path?: string) {
  try {
    const file = path ? { path, data: await native.documentFile(path) } : await native.openDocument();
    if (!file) return;
    ed.busy = true;
    await core().openCardsmith(file.data);
    card.filePath = file.path;
    // Its other images are in the template it was built on, if that is still in the templates folder.
    const template = (await core().doc()).templateId;
    card.assetFolder = card.templates.find((t) => t.id === template)?.folder ?? "";
    card.folder = "";
    card.raw = null;
    card.prints = [];
    card.warnings = [];
    card.artPath = "";
    await opened();
    await loadImages();
    // With its template at hand, the card's form works again.
    if (card.assetFolder) {
      try {
        const pack = await native.template(card.assetFolder);
        const request = await core().resumeCard(pack.doc, pack.manifest);
        card.styles = await core().templateStyles();
        card.look = request.style ?? "";
        if (request.scryfall) {
          card.raw = request.scryfall;
          card.face = request.name ?? "";
          card.extras = { setSize: request.setSize ?? null, symbolSvg: request.symbolSvg ?? null, watermarkSvg: request.watermarkSvg ?? null };
          card.shadows = request.textShadows == null ? "template" : request.textShadows ? "on" : "off";
          card.artPath = request.artPath ?? "";
          card.lines = request.lines ?? {};
          card.creditLines = request.creditLines ?? [];
          card.search = String(card.raw.name ?? "");
          card.folder = card.assetFolder;
          symbolFor = `${card.raw.set}/${card.raw.rarity}/${card.side?.type_line}`;
        }
      } catch {
        // Not a card built here, or saved before cards recorded how they were built: it opens as plain layers.
      }
    }
    say(`Opened ${fileName(file.path)}` + (template && !card.assetFolder ? `. Its template (${template}) is not in the templates folder, so layers that were hidden when it was saved have no picture.` : ""));
  } catch (err) {
    fail("That file could not be opened")(err);
  } finally {
    ed.busy = false;
  }
}

// ---- finding a card ----------------------------------------------------------------

let typing: ReturnType<typeof setTimeout> | undefined;
export function typed() {
  clearTimeout(typing);
  const text = card.search;
  // Not while typing every letter: Scryfall asks apps to be sparing.
  // The card just shown: no more suggestions (they would keep the list open).
  if (card.raw && text.trim().toLowerCase() === String(card.raw.name ?? "").toLowerCase()) {
    card.names = [];
    return;
  }
  typing = setTimeout(async () => {
    const names = await native.autocomplete(text).catch(() => []);
    const exact = names.some((n) => n.toLowerCase() === text.trim().toLowerCase());
    // A whole name chosen from the list: look it up, and let the list close.
    card.names = exact ? [] : names;
    if (exact) find();
  }, 250);
}

export async function find(set?: string, number?: string) {
  const name = card.search.trim();
  if (!name) return;
  try {
    say(`Looking up ${name}…`);
    const found = await native.card(name, set, number);
    card.raw = found.scryfall;
    const raw = card.raw!;
    card.face = found.name;
    card.lines = {};
    card.extras = found.extras;
    card.printing = `${raw.set}/${raw.collector_number}`;
    if (!set) card.prints = await native.printings(String(raw.name).split(" // ")[0]!).catch(() => []);
    say(`${raw.name} · ${String(raw.set).toUpperCase()} ${raw.collector_number}`);
    await build();
  } catch (err) {
    fail("Not found")(err);
  }
}

export function pickPrinting() {
  const [set, number] = card.printing.split("/");
  find(set, number);
}

/** An empty card, as File › Custom card… starts one (marked as written here, so it is edited there again). */
export function emptyCard(): Record<string, any> {
  return { object: "card", layout: "normal", lang: "en", custom: true, name: "", mana_cost: "", colors: [], color_identity: [], type_line: "Creature", oracle_text: "", flavor_text: "", power: "", toughness: "", loyalty: "", defense: "", artist: "", set: "", collector_number: "", rarity: "common" };
}

/**
 * Build a card written in File › Custom card…: a new one in place of what was open, or the custom
 * card that is open, changed. Its colors are those of its cost.
 */
export async function useCustomCard(written: Record<string, any>, folder = card.folder) {
  await useTemplate(folder);
  const colors = [..."WUBRG"].filter((c) => String(written.mana_cost ?? "").toUpperCase().includes(c));
  const fresh = !card.raw?.custom;
  card.raw = { ...written, custom: true, colors, color_identity: colors };
  card.face = "";
  card.ptTyped = null;
  if (fresh) {
    card.prints = [];
    card.lines = {};
    card.extras = { setSize: null, symbolSvg: null, watermarkSvg: null };
  }
  return build();
}

export function blank() {
  card.showCustom = true;
}

/**
 * Open a template for the card about to be made, if it is not the one open: what was being built
 * on the old one is let go first, so it is not built again on the new one for nothing.
 */
async function useTemplate(folder: string) {
  if (!folder || (folder === card.folder && card.assetFolder === folder)) return;
  card.raw = null;
  card.folder = folder;
  await openTemplate();
}

/**
 * File › Create a proxy…: a card looked up by name, in the printing chosen (its set and number,
 * or the newest when none is), built on the template chosen. `prints` are its printings, for the
 * card panel's choice of printing afterwards.
 */
export async function createProxy(name: string, printing: string, folder: string, prints: Printing[]) {
  await useTemplate(folder);
  card.search = name;
  const [set, number] = printing ? printing.split("/") : [undefined, undefined];
  await find(set, number);
  if (prints.length) card.prints = prints;
}

// ---- the form --------------------------------------------------------------------

let pending: ReturnType<typeof setTimeout> | undefined;
function rebuild() {
  clearTimeout(pending);
  pending = setTimeout(() => build(), 300);
}

// Builds while words are typed on the card: at once, one at a time, the newest text next.
let building: Promise<void> | null = null;
let again = false;
/** Build the card with what has been typed, as soon as the build under way (if any) is done. */
export async function buildTyped(): Promise<void> {
  if (building) {
    again = true;
    return building;
  }
  building = (async () => {
    do {
      again = false;
      await build();
    } while (again);
  })();
  try {
    await building;
  } finally {
    building = null;
  }
}

/** Power and toughness typed as one line: what comes before the first slash is the power, the rest the toughness. */
export function editPt(text: string) {
  const side = card.side;
  if (!side) return;
  card.ptTyped = text;
  const at = text.indexOf("/");
  side.power = (at < 0 ? text : text.slice(0, at)).trim();
  side.toughness = at < 0 ? "" : text.slice(at + 1).trim();
  rebuild();
}

export function edit(field: string, value: string, on: "side" | "card" = "side") {
  const raw = card.raw;
  const target = on === "side" ? card.side : raw;
  if (!target || !raw) return;
  target[field] = value;
  if (field === "name" && target !== raw) card.face = value;
  if (field === "mana_cost") {
    // The frame follows the card's colors, which for a card being written are those of its cost.
    const colors = [..."WUBRG"].filter((c) => value.toUpperCase().includes(c));
    target.colors = colors;
    raw.colors = colors;
    raw.color_identity = colors;
  }
  rebuild();
}

/** A credit line edited whole; empty goes back to the line the card gives. */
export function editLine(role: string, text: string | null) {
  if (text === null) delete card.lines[role];
  else card.lines[role] = text;
  rebuild();
}

/** The set, the rarity or the template changed: the credit lines are worked out afresh. */
export function linesAfresh() {
  card.lines = {};
}

let symbolFor = "";
export async function setChanged() {
  const raw = card.raw;
  if (!raw) return;
  const key = `${raw.set}/${raw.rarity}/${card.side?.type_line}`;
  if (key === symbolFor) return;
  symbolFor = key;
  const found = await native.setSymbol(String(raw.set ?? ""), String(raw.rarity ?? ""), String(card.side?.type_line ?? "")).catch(() => card.extras);
  card.extras = card.ownSymbol ? { ...found, symbolSvg: card.extras.symbolSvg } : found;
  rebuild();
}

export function setPicked() {
  const typed = card.setName.trim().toLowerCase();
  const set = card.sets.find((s) => s.name.toLowerCase() === typed) ?? card.sets.find((s) => s.code === typed);
  if (!set || !card.raw) return;
  card.raw.set = set.code;
  linesAfresh();
  setChanged();
}

export async function ownSymbolChosen(event: Event) {
  const input = event.currentTarget as HTMLInputElement;
  const file = input.files?.[0];
  input.value = "";
  if (!file) return;
  card.extras = { ...card.extras, symbolSvg: await file.text() };
  card.ownSymbol = true;
  rebuild();
}

/** A symbol from the symbol browser, as the card's own (its set stays as it is). */
export function useSymbol(svg: string) {
  card.extras = { ...card.extras, symbolSvg: svg };
  card.ownSymbol = true;
  rebuild();
}

/** A set chosen in the symbol browser: the card is from it, with its symbol and its line. */
export function useSet(code: string) {
  if (!card.raw) return;
  card.raw.set = code;
  card.setName = card.sets.find((s) => s.code === code)?.name ?? "";
  card.ownSymbol = false;
  symbolFor = "";
  linesAfresh();
  setChanged();
}

export function setsSymbolAgain() {
  card.ownSymbol = false;
  symbolFor = "";
  setChanged();
}

// ---- art and building ------------------------------------------------------------------

export async function chooseArt() {
  const picked = await native.chooseArt();
  if (!picked) return;
  try {
    const size = await core().setArt(await native.artFile(picked));
    card.artPath = picked;
    say(`Art: ${fileName(picked)}, ${size.width}×${size.height}`);
    if (card.raw && card.folder) await build();
  } catch (err) {
    fail("That picture could not be used")(err);
  }
}

/** Build the card. `refill` asks for a new fill even when the one there still suits the art. False if it could not be built. */
export async function build(refill = false): Promise<boolean> {
  clearTimeout(pending);
  const raw = card.raw;
  if (!raw || !card.folder) {
    if (raw && !card.folder) say("Choose a template to build the card on.");
    return false;
  }
  let report: BuildReport;
  try {
    const started = performance.now();
    report = await core().buildCard({ scryfall: $state.snapshot(raw), name: card.face, ...card.extras, artPath: card.artPath || null, textShadows: card.shadows === "template" ? null : card.shadows === "on", style: card.look || null, lines: $state.snapshot(card.lines) });
    card.warnings = report.warnings;
    card.creditLines = report.lines;
    card.texts = report.texts ?? [];
    await changed();
    await loadImages();
    say(`Built ${card.side?.name ?? raw.name} in ${Math.round(performance.now() - started)} ms`);
  } catch (err) {
    fail("The card could not be built")(err);
    return false;
  }
  // Editing the card's text leaves the art, and so its fill, alone.
  if (report.fill && card.tier !== "none" && (refill || !report.fillKept)) await fill(report);
  return true;
}

// One fill is made at a time. If the art has moved again before it is done, one more is
// made afterwards for where the art is now; requests in between are dropped.
let fillRunning = false;
let fillWanted: BuildReport | null = null;

async function fill(report: BuildReport) {
  if (!report.fill) return;
  if (fillRunning) {
    fillWanted = report;
    return;
  }
  fillRunning = true;
  card.filling = `Filling around the art…`;
  try {
    const made = await native.fill(await core().assetBytes(report.fill.artAsset), report.fill, card.tier, card.seed, card.prompt);
    if (made.ticket !== null) {
      // Still right if the card was rebuilt meanwhile with its art in the same place; turned away otherwise.
      const added = await core().addFill(report.build, await native.fillImage(made.ticket), made.provider, { seed: card.seed, workWidth: made.workWidth, ...(card.prompt ? { prompt: card.prompt } : {}) });
      if (added) {
        await changed();
        await loadImages();
        const fell = (card.tier === "sd" || card.tier === "lama") && made.notices.length ? ` (${made.notices.join("; ")})` : "";
        say(`Filled around the art with ${TIER_NAMES[made.provider === "sdcpp" ? "sd" : made.provider] ?? made.provider} in ${(made.ms / 1000).toFixed(1)} s${fell}`);
      }
    }
  } catch (err) {
    fail("The fill could not be made")(err);
  } finally {
    fillRunning = false;
    card.filling = "";
  }
  const next = fillWanted;
  fillWanted = null;
  if (next) await fill(next);
}

/**
 * The art was moved or scaled by hand: fill whatever of its space it now leaves uncovered,
 * on any template, or take the fill away if it covers everything again. Asked once a run
 * of moves (arrow keys) has paused.
 */
let refitting: ReturnType<typeof setTimeout> | undefined;
export function artMoved() {
  clearTimeout(refitting);
  refitting = setTimeout(async () => {
    try {
      const report = await core().fitFill();
      if (!report) return;
      if (!report.fill) await changed();
      else if (card.tier !== "none" && !report.fillKept) await fill(report);
    } catch (err) {
      fail("The space around the art could not be worked out")(err);
    }
  }, 300);
}

/** A different way of filling was chosen: make the fill again that way, or take it away. */
export async function tierChanged() {
  if (card.tier !== "none") return build(true);
  try {
    await core().execute({ type: "removeLayer", id: "card-fill" }, "Remove the fill");
    await changed();
  } catch {
    // There was no fill to remove.
  }
}

export function variation() {
  card.seed += 1;
  build(true);
}
