/**
 * A card's type line in parts, for writing a card from nothing: supertypes, types and subtypes,
 * put together as Magic writes them ("Legendary Artifact Creature — Elf Druid").
 */
export const SUPERTYPES = ["Legendary", "Basic", "Snow", "World"] as const;
export const TYPES = ["Artifact", "Battle", "Creature", "Enchantment", "Instant", "Kindred", "Land", "Planeswalker", "Sorcery"] as const;

/** The order types are written in on cards: Kindred, then Artifact, Enchantment, Land, and so on. */
const ORDER = ["Kindred", "Enchantment", "Artifact", "Land", "Creature", "Planeswalker", "Battle", "Instant", "Sorcery"];
const DASH = " — ";

export type TypeParts = { supertypes: string[]; types: string[]; subtypes: string; other: string[] };

/** A type line read into its parts. Words that are neither a supertype nor a type are kept, in order. */
export function readTypeLine(line: string): TypeParts {
  const at = line.search(/\s+[—-]\s+/);
  const [left, right] = at < 0 ? [line, ""] : [line.slice(0, at), line.slice(at).replace(/^\s+[—-]\s+/, "")];
  const words = left.trim().split(/\s+/).filter(Boolean);
  const supertypes = words.filter((w) => (SUPERTYPES as readonly string[]).includes(w));
  const types = words.filter((w) => (TYPES as readonly string[]).includes(w) || w === "Tribal");
  const other = words.filter((w) => !supertypes.includes(w) && !types.includes(w));
  return { supertypes, types: types.map((t) => (t === "Tribal" ? "Kindred" : t)), subtypes: right.trim(), other };
}

/** The parts put together as a type line, in the order cards print them. */
export function writeTypeLine(parts: TypeParts): string {
  const supers = SUPERTYPES.filter((s) => parts.supertypes.includes(s));
  const types = [...parts.types].sort((a, b) => ORDER.indexOf(a) - ORDER.indexOf(b));
  const left = [...supers, ...parts.other, ...types].join(" ");
  const sub = parts.subtypes.trim();
  return sub ? `${left}${DASH}${sub}` : left;
}
