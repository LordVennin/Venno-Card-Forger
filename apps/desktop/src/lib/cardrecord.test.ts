import { describe, expect, it } from "vitest";
import { cardRecord } from "./cardrecord";
import { readText, withText } from "./pngtext";

describe("the card record saved in exported pictures", () => {
  it("has a custom card's fields, with the type line in parts and every field present", () => {
    const custom = { object: "card", layout: "normal", lang: "en", custom: true, name: "Grove Keeper", mana_cost: "{1}{G}", colors: ["G"], color_identity: ["G"], type_line: "Legendary Creature — Elf Druid", oracle_text: "{T}: Add {G}.\nReach", flavor_text: "", power: "1", toughness: "2", loyalty: "", defense: "", artist: "Me", set: "", collector_number: "", rarity: "rare" };
    const r = cardRecord(custom, "", "cardsmith-normal", "", "Cardsmith 0.2.0");
    expect(r).toMatchObject({ format: "cardsmith-card", version: 1, name: "Grove Keeper", custom: true, layout: "normal", shown_face: "Grove Keeper", rarity: "rare", artist: "Me", set: "", scryfall_id: "", template: "cardsmith-normal" });
    expect(r.faces).toEqual([
      { name: "Grove Keeper", mana_cost: "{1}{G}", type_line: "Legendary Creature — Elf Druid", supertypes: ["Legendary"], types: ["Creature"], subtypes: ["Elf", "Druid"], rules_text: "{T}: Add {G}.\nReach", flavor_text: "", power: "1", toughness: "2", loyalty: "", defense: "", colors: ["G"] },
    ]);
  });

  it("lists both faces of a two-faced card and which one is shown", () => {
    const dfc = { id: "abc", layout: "transform", name: "Delver of Secrets // Insectile Aberration", set: "isd", collector_number: "51", rarity: "common", lang: "en", color_identity: ["U"], card_faces: [
      { name: "Delver of Secrets", mana_cost: "{U}", type_line: "Creature — Human Wizard", oracle_text: "At the beginning…", colors: ["U"], power: "1", toughness: "1", artist: "Nils Hamm" },
      { name: "Insectile Aberration", mana_cost: "", type_line: "Creature — Human Insect", oracle_text: "Flying", colors: ["U"], power: "3", toughness: "2" },
    ] };
    const r = cardRecord(dfc, "insectile aberration", "tf-back", "", "Cardsmith");
    expect(r.faces.map((f) => f.name)).toEqual(["Delver of Secrets", "Insectile Aberration"]);
    expect([r.shown_face, r.custom, r.scryfall_id, r.set, r.artist, r.colors]).toEqual(["Insectile Aberration", false, "abc", "ISD", "Nils Hamm", ["U"]]);
  });

  it("goes into a PNG and comes back out, replacing what was there before", async () => {
    const { deflateSync } = await import("node:zlib");
    // A 1×1 PNG made here.
    const chunk = (type: string, data: Uint8Array) => {
      const { crc32 } = require("node:zlib") as { crc32: (d: Uint8Array) => number };
      const out = Buffer.alloc(12 + data.length);
      out.writeUInt32BE(data.length, 0);
      out.write(type, 4, "latin1");
      Buffer.from(data).copy(out, 8);
      out.writeUInt32BE(crc32(out.subarray(4, 8 + data.length)), 8 + data.length);
      return out;
    };
    const ihdr = Buffer.alloc(13);
    ihdr.writeUInt32BE(1, 0);
    ihdr.writeUInt32BE(1, 4);
    ihdr[8] = 8;
    ihdr[9] = 6;
    const png = new Uint8Array(Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk("IHDR", ihdr), chunk("IDAT", deflateSync(Buffer.from([0, 255, 0, 0, 255]))), chunk("IEND", new Uint8Array())]));
    const once = withText(png, "cardsmith-card", '{"name":"Ærøskøbing — {T}"}');
    expect(readText(once, "cardsmith-card")).toBe('{"name":"Ærøskøbing — {T}"}');
    const twice = withText(once, "cardsmith-card", "again");
    expect(readText(twice, "cardsmith-card")).toBe("again");
    expect(twice.length).toBe(png.length + 12 + "cardsmith-card".length + 5 + 5);
    expect(readText(png, "cardsmith-card")).toBeNull();
  });
});
