/**
 * Exported pictures carry the card they show: the record of `lib/cardrecord.ts`, as indented JSON,
 * in the PNG under the keyword `cardsmith-card` (docs/CARD_PNG.md). Pictures of no card are left as they are.
 */
import { getVersion } from "@tauri-apps/api/app";
import { cardRecord } from "../lib/cardrecord";
import { hasNative } from "../lib/native";
import { withText } from "../lib/pngtext";
import { card } from "./card.svelte";

export const CARD_KEYWORD = "cardsmith-card";
let version: Promise<string> | null = null;

/** The PNG with the open card's record in it, when a card is open. */
export async function withCard(png: Uint8Array): Promise<Uint8Array> {
  const raw = card.raw;
  if (!raw) return png;
  version ??= hasNative ? getVersion().then((v) => `Cardsmith ${v}`).catch(() => "Cardsmith") : Promise.resolve("Cardsmith");
  const record = cardRecord(JSON.parse(JSON.stringify(raw)), card.face, card.folder, card.look, await version);
  return withText(png, CARD_KEYWORD, JSON.stringify(record, null, 2));
}
