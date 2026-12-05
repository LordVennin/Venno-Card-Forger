/**
 * Batch processing: many cards from many pictures, as Proxyshop does it. Each picture is named
 * after its card (`Name (Artist) [SET] {number}`, Proxyshop's tags), is made into a card on the
 * chosen template and look, has the space around it filled, and is saved as a PNG (and, if asked,
 * an editable .cardsmith) in the chosen folder. With `stopEach` (Proxyshop's "manual editing"),
 * the batch waits at each card, built and filled in the editor, until it is saved, skipped or the
 * batch stopped. The template is opened afresh for each card, so nothing done to one card carries
 * into the next.
 */
import { native } from "../lib/native";
import { card } from "./card.svelte";
import { build, openTemplate } from "./card-panel.svelte";
import { ed } from "./editor.svelte";
import { withCard } from "./cardpng";

const core = () => ed.core!;
const say = (text: string) => (ed.status = text);

export type BatchItem = {
  path: string;
  /** What the file name says: the card's name, and its set and number when given. */
  name: string;
  set: string;
  number: string;
  state: "waiting" | "working" | "editing" | "saved" | "skipped" | "failed";
  /** Where it was saved, or why it failed. */
  note?: string;
};

export type BatchSetup = { folder: string; look: string; out: string; stopEach: boolean; alsoDocument: boolean };

class Batch {
  items = $state<BatchItem[]>([]);
  running = $state(false);
  /** The card in the editor is waiting to be saved, skipped or the batch stopped. */
  waiting = $state(false);
  at = $state(0);
  setup = $state<BatchSetup | null>(null);
  stopping = false;
  /** Given the person's answer when the batch is waiting at a card. */
  answer: ((choice: "save" | "skip" | "stop") => void) | null = null;

  readonly done = $derived(this.items.filter((i) => i.state === "saved").length);
  readonly failed = $derived(this.items.filter((i) => i.state === "failed").length);
  readonly current = $derived(this.running ? this.items[this.at] : undefined);
  readonly finished = $derived(!this.running && this.setup !== null && this.items.length > 0 && this.items.every((i) => i.state !== "waiting" && i.state !== "working"));

  /** The person's answer at a card the batch stopped at. */
  choose(choice: "save" | "skip" | "stop") {
    if (choice === "stop") this.stopping = true;
    this.answer?.(choice);
  }

  /** Put the finished batch away. */
  close() {
    if (this.running) return;
    this.items = [];
    this.setup = null;
  }
}

export const batch = new Batch();

/** Add pictures to the list, each read for its card. Pictures already there are left as they are. */
export async function addPictures(paths: string[]) {
  for (const path of paths) {
    if (batch.items.some((i) => i.path === path)) continue;
    const info = await native.artName(path).catch(() => ({ name: "", set: "", number: "" }));
    batch.items.push({ path, name: info.name.trim(), set: info.set.trim(), number: info.number.trim(), state: "waiting" });
  }
}

/** Run the batch over every picture still waiting. */
export async function runBatch(setup: BatchSetup) {
  if (batch.running) return;
  batch.setup = setup;
  batch.running = true;
  batch.stopping = false;
  try {
    for (let i = 0; i < batch.items.length; i++) {
      const item = batch.items[i]!;
      if (item.state !== "waiting") continue;
      if (batch.stopping) break;
      batch.at = i;
      item.state = "working";
      say(`Batch ${i + 1} of ${batch.items.length}: ${item.name || item.path}`);
      try {
        await makeCard(item, setup);
      } catch (err) {
        item.state = "failed";
        item.note = err instanceof Error ? err.message : String(err);
        continue;
      }
      let choice: "save" | "skip" | "stop" = "save";
      if (setup.stopEach) {
        item.state = "editing";
        batch.waiting = true;
        choice = await new Promise((resolve) => (batch.answer = resolve));
        batch.answer = null;
        batch.waiting = false;
      }
      if (choice === "save") {
        try {
          item.note = await saveCard(item, setup);
          item.state = "saved";
        } catch (err) {
          item.state = "failed";
          item.note = `Not saved: ${err instanceof Error ? err.message : String(err)}`;
        }
      } else {
        item.state = choice === "skip" ? "skipped" : "waiting";
      }
      if (choice === "stop") break;
    }
  } finally {
    batch.running = false;
    batch.waiting = false;
    say(`Batch done: ${batch.done} saved${batch.failed ? `, ${batch.failed} could not be made` : ""}${batch.stopping ? " (stopped)" : ""}`);
  }
}

/** One picture made into a card in the editor: its template opened afresh, the card looked up, the art set, built and filled. */
async function makeCard(item: BatchItem, setup: BatchSetup) {
  if (!item.name) throw new Error("The file name does not say which card it is (Proxyshop's form: Name (Artist) [SET] {number}).");
  // Looked up first, so a name Scryfall does not know leaves the editor as it was.
  const found = await native.card(item.name, item.set || undefined, item.set && item.number ? item.number : undefined);
  const art = await native.artFile(item.path);
  card.raw = null;
  card.folder = setup.folder;
  await openTemplate();
  card.look = setup.look;
  card.raw = found.scryfall;
  card.face = found.name;
  card.lines = {};
  card.ownSymbol = false;
  card.extras = found.extras;
  card.printing = `${found.scryfall.set}/${found.scryfall.collector_number}`;
  card.prints = [];
  card.search = item.name;
  await core().setArt(art);
  card.artPath = item.path;
  if (!(await build())) throw new Error("The card could not be built on this template.");
}

/** Save the card in the editor as the batch asks: a PNG, and an editable document if wanted. Says where. */
async function saveCard(item: BatchItem, setup: BatchSetup) {
  const name = String(card.side?.name ?? card.raw?.name ?? item.name);
  const png = await native.freePath(setup.out, name, "png");
  await native.writeFile(png, await withCard(await core().exportPng()));
  if (setup.alsoDocument) await native.writeFile(await native.freePath(setup.out, name, "cardsmith"), await core().saveAvailable());
  return png;
}
