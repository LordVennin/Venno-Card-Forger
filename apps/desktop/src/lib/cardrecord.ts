/**
 * The card a picture shows, as a plain record saved inside every PNG Cardsmith exports (see
 * `pngtext.ts` and docs/CARD_PNG.md), so other programs can read the card back from the image.
 * Kept simple on purpose: plain names in snake_case as Scryfall uses them, text as printed with
 * symbols in braces ({T}, {2}{G}), and every field always present (empty rather than missing).
 */
import { readTypeLine } from "./typeline";

/** One face of a card. Most cards have one; two-faced cards (transform, modal, split, adventure) have two. */
export type CardFace = {
  name: string;
  /** As printed, symbols in braces: "{2}{G}{G}". Empty for lands. */
  mana_cost: string;
  type_line: string;
  /** The type line in parts: "Legendary", "Creature", ["Elf", "Druid"]. */
  supertypes: string[];
  types: string[];
  subtypes: string[];
  /** The rules, one ability per line ("\n" between), symbols in braces, reminder text in parentheses. */
  rules_text: string;
  /** The flavor text, as printed; who said it on its own line after "—". */
  flavor_text: string;
  power: string;
  toughness: string;
  loyalty: string;
  defense: string;
  /** "W", "U", "B", "R", "G"; empty for colorless. */
  colors: string[];
};

export type CardRecord = {
  /** Always "cardsmith-card": what this record is. */
  format: "cardsmith-card";
  /** Goes up only if a field changes meaning or is removed. */
  version: 1;
  /** A sentence saying what this is, for whoever (or whatever) reads the file without these notes. */
  about: string;
  /** The card's name; two-faced cards are "Front // Back". */
  name: string;
  /** True for a card written in Cardsmith (File › Custom card…), false for a real card looked up on Scryfall. */
  custom: boolean;
  /** Scryfall's layout name: "normal", "transform", "modal_dfc", "split", "adventure", "saga", "planeswalker", "token"... */
  layout: string;
  /** Which face this picture shows, by name (the front unless another was chosen). */
  shown_face: string;
  faces: CardFace[];
  colors: string[];
  color_identity: string[];
  /** "common", "uncommon", "rare", "mythic" (or "special", "bonus"). */
  rarity: string;
  artist: string;
  /** The set's code, upper case ("M10"), and the collector number as printed ("146"). Empty when not set. */
  set: string;
  collector_number: string;
  /** Two letters, "en" for English. */
  language: string;
  /** Scryfall's id for the printing, for a looked-up card; empty for a custom one. */
  scryfall_id: string;
  /** The template it was made on (its folder in the library) and the look chosen, empty for the template's own. */
  template: string;
  look: string;
  /** The program and version that made the picture. */
  made_with: string;
};

const ABOUT =
  "A Magic: The Gathering card (a proxy or a custom card) as shown in this picture, saved by Cardsmith. Text is as printed, with mana and tap symbols in braces like {2}{G} and {T}. Each face has its own name, cost, types, rules text, flavor text and numbers; most cards have one face.";

const text = (v: unknown) => (v === undefined || v === null ? "" : String(v));
const list = (v: unknown) => (Array.isArray(v) ? v.map(String) : []);

function face(f: Record<string, unknown>, fallbackColors: string[]): CardFace {
  const typeLine = text(f.type_line);
  const parts = readTypeLine(typeLine);
  return {
    name: text(f.name),
    mana_cost: text(f.mana_cost),
    type_line: typeLine,
    supertypes: parts.supertypes,
    types: parts.types,
    subtypes: parts.subtypes ? parts.subtypes.split(/\s+/).filter(Boolean) : [],
    rules_text: text(f.oracle_text ?? f.printed_text),
    flavor_text: text(f.flavor_text),
    power: text(f.power),
    toughness: text(f.toughness),
    loyalty: text(f.loyalty),
    defense: text(f.defense),
    colors: Array.isArray(f.colors) ? list(f.colors) : fallbackColors,
  };
}

/**
 * The record for a card: `raw` is the card as the app holds it (Scryfall's JSON, or the custom
 * card's fields), `shown` the name of the face on show ("" for the front), `template` and `look`
 * what it was made on, `madeWith` the program and its version.
 */
export function cardRecord(raw: Record<string, unknown>, shown: string, template: string, look: string, madeWith: string): CardRecord {
  const colors = list(raw.colors);
  const faces = Array.isArray(raw.card_faces) && raw.card_faces.length ? (raw.card_faces as Record<string, unknown>[]).map((f) => face(f, colors)) : [face(raw, colors)];
  const custom = raw.custom === true;
  return {
    format: "cardsmith-card",
    version: 1,
    about: ABOUT,
    name: text(raw.name) || faces.map((f) => f.name).join(" // "),
    custom,
    layout: text(raw.layout) || "normal",
    shown_face: faces.find((f) => f.name.toLowerCase() === shown.toLowerCase())?.name ?? faces[0]!.name,
    faces,
    colors: colors.length ? colors : [...new Set(faces.flatMap((f) => f.colors))],
    color_identity: list(raw.color_identity),
    rarity: text(raw.rarity),
    artist: text(raw.artist) || text((raw.card_faces as Record<string, unknown>[] | undefined)?.[0]?.artist),
    set: text(raw.set).toUpperCase(),
    collector_number: text(raw.collector_number),
    language: text(raw.lang) || "en",
    scryfall_id: custom ? "" : text(raw.id),
    template,
    look,
    made_with: madeWith,
  };
}
