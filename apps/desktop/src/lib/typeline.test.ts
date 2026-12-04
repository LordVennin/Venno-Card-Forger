import { describe, expect, it } from "vitest";
import { readTypeLine, writeTypeLine } from "./typeline";

describe("type lines", () => {
  it("are read into supertypes, types and subtypes", () => {
    expect(readTypeLine("Legendary Creature — Elf Druid")).toEqual({ supertypes: ["Legendary"], types: ["Creature"], subtypes: "Elf Druid", other: [] });
    expect(readTypeLine("Instant")).toEqual({ supertypes: [], types: ["Instant"], subtypes: "", other: [] });
    // A plain hyphen, as people type it, works too; Tribal is now Kindred.
    expect(readTypeLine("Tribal Sorcery - Goblin").types).toEqual(["Kindred", "Sorcery"]);
  });

  it("are written in the order cards print them, with a proper dash", () => {
    expect(writeTypeLine({ supertypes: ["Legendary"], types: ["Creature", "Artifact"], subtypes: "Golem", other: [] })).toBe("Legendary Artifact Creature — Golem");
    expect(writeTypeLine({ supertypes: ["Snow", "Basic"], types: ["Land"], subtypes: "Forest", other: [] })).toBe("Basic Snow Land — Forest");
    expect(writeTypeLine({ supertypes: [], types: ["Enchantment"], subtypes: "  ", other: [] })).toBe("Enchantment");
  });
});
