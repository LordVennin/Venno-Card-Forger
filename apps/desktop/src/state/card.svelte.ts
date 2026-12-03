/**
 * The card panel's state: the template library and the chosen template, the card being built
 * (Scryfall's JSON, edited in place by the form), its art and fill. What is done with it is in
 * `card.ts`.
 */
import type { CreditLine } from "../lib/core";
import type { Extras, Printing, SetEntry, SettingsView, TemplateEntry, TierState } from "../lib/native";
import type { ImportStatus } from "../lib/importing";
import { SYMBOL_GROUPS } from "../lib/symbols";

class CardState {
  settings = $state<SettingsView>({ templatesFolder: "", fontsDir: "", templatesIn: "", templatesDefault: "" });
  showSettings = $state(false);
  /** The download dialog, and (for the app's own check) templates to download without clicking. */
  showDownloads = $state(false);
  downloadNow = $state<string[] | undefined>(undefined);
  /** The import under way, if any. */
  importing = $state<ImportStatus | null>(null);
  templates = $state<TemplateEntry[]>([]);
  fontCount = $state(0);
  folder = $state("");
  // The template folder the open document's images come from: the chosen template's, or
  // for a reopened card, the template it was built on, when that is in the templates folder.
  assetFolder = $state("");
  filePath = $state("");
  tiers = $state<TierState[]>([]);

  // The card: Scryfall's JSON, edited in place by the form.
  raw = $state<Record<string, any> | null>(null);
  face = $state("");
  extras = $state<Extras>({ setSize: null, symbolSvg: null, watermarkSvg: null });
  search = $state("");
  names = $state<string[]>([]);
  prints = $state<Printing[]>([]);
  printing = $state("");

  artPath = $state("");
  tier = $state("auto");
  seed = $state(1);
  prompt = $state("");
  filling = $state("");
  warnings = $state<string[]>([]);
  /** The credit lines the card shows, and those written by hand (by role), which the card keeps until another card, set or template is chosen. */
  creditLines = $state<CreditLine[]>([]);
  lines = $state<Record<string, string>>({});
  // Whether the card's text casts a shadow: the template's own choice, or the user's.
  shadows = $state<"template" | "on" | "off">("template");
  /** The template's looks, and the one chosen ("" for the first that draws the card). */
  styles = $state<string[]>([]);
  look = $state("");

  // Sets to choose from by name, and a symbol of the user's own in place of the set's.
  sets = $state.raw<SetEntry[]>([]);
  setName = $state("");
  ownSymbol = $state(false);

  // The symbol palette: open under the field it types into, narrowed by what follows a "{".
  palette = $state<{ field: "mana_cost" | "oracle_text"; filter: string } | null>(null);

  /** What was typed in the power and toughness box, kept as typed (so "2" does not become "2/"), until another card or face is shown. */
  ptTyped = $state<string | null>(null);

  /** The part of Scryfall's JSON the form edits: the card, or the wanted face of a two-faced one. */
  readonly side = $derived.by(() => {
    if (!this.raw) return null;
    const faces: Record<string, any>[] = Array.isArray(this.raw.card_faces) ? this.raw.card_faces : [];
    return faces.find((f) => String(f.name).toLowerCase() === this.face.toLowerCase()) ?? this.raw;
  });

  /** The sets whose name or code has what was typed, newest first; the real sets before their token and promo sets. */
  readonly setChoices = $derived.by(() => {
    const typed = this.setName.trim().toLowerCase();
    if (typed.length < 2) return [];
    const main = (s: SetEntry) => ["core", "expansion", "masters", "draft_innovation", "commander", "funny"].includes(s.kind);
    const hits = this.sets.filter((s) => s.name.toLowerCase().includes(typed) || s.code === typed);
    return [...hits.filter(main), ...hits.filter((s) => !main(s))].slice(0, 30);
  });

  readonly currentSet = $derived(this.sets.find((s) => s.code === String(this.raw?.set ?? "").toLowerCase()));

  readonly offered = $derived(
    SYMBOL_GROUPS.map((g) => ({ name: g.name, symbols: g.symbols.filter((s) => !this.palette?.filter || s.slice(1).startsWith(this.palette.filter)) })).filter((g) => g.symbols.length),
  );
}

export const card = new CardState();

export const LINE_NAMES: Record<string, string> = { "card.collector": "Collector line", "card.legal": "Set and artist line", "card.artist": "Artist line", "card.set": "Set line" };
export const RARITIES = ["common", "uncommon", "rare", "mythic", "special"];
export const TIER_NAMES: Record<string, string> = { sd: "Stable Diffusion", lama: "LaMa model", patchmatch: "PatchMatch" };
export const fileName = (path: string) => path.split(/[\\/]/).pop() ?? path;
