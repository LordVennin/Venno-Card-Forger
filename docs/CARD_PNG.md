# The card inside an exported PNG

Every PNG that Cardsmith exports of a card carries that card's data inside the file. This covers
File › Export PNG, batch saves, custom cards and looked-up cards. The picture looks the same in
any viewer; the data sits in a standard PNG text chunk next to it.

- **Where:** an `iTXt` chunk (uncompressed UTF-8 text) with the keyword **`cardsmith-card`**,
  placed right after the `IHDR` chunk.
- **What:** one JSON object, indented for reading, described below.

## Reading it

Python (Pillow):

```python
from PIL import Image
import json

card = json.loads(Image.open("Grove Keeper.png").text["cardsmith-card"])
print(card["name"], card["faces"][0]["rules_text"])
```

JavaScript (any PNG chunk reader; Cardsmith's own is `apps/desktop/src/lib/pngtext.ts`, `readText(png, "cardsmith-card")`).

Command line: `exiftool -b -Cardsmith-card "Grove Keeper.png"`.

A PNG with no `cardsmith-card` chunk was not exported by Cardsmith, or shows no card.

### Without libraries

Python, standard library only:

```python
import json, struct

def read_card(path):
    """Return the card saved in a Cardsmith PNG as a dict, or None if it has none."""
    with open(path, "rb") as f:
        data = f.read()
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise ValueError("not a PNG")
    pos = 8
    while pos + 8 <= len(data):
        length, kind = struct.unpack(">I4s", data[pos:pos + 8])
        body = data[pos + 8:pos + 8 + length]
        if kind == b"iTXt" and body.startswith(b"cardsmith-card\x00"):
            # keyword \0, compression flag, compression method, language \0, translated keyword \0, text
            rest = body[len(b"cardsmith-card\x00") + 2:]
            rest = rest[rest.index(b"\x00") + 1:]
            text = rest[rest.index(b"\x00") + 1:]
            return json.loads(text.decode("utf-8"))
        if kind == b"IEND":
            break
        pos += 12 + length
    return None
```

JavaScript (browser or Node), no dependencies:

```js
// bytes: a Uint8Array of the PNG file. Returns the card object, or null if it has none.
export function readCard(bytes) {
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  const ascii = (a, b) => String.fromCharCode(...bytes.subarray(a, b));
  if (ascii(1, 4) !== "PNG") throw new Error("not a PNG");
  const key = "cardsmith-card";
  for (let pos = 8; pos + 8 <= bytes.length; ) {
    const length = view.getUint32(pos);
    const kind = ascii(pos + 4, pos + 8);
    const body = bytes.subarray(pos + 8, pos + 8 + length);
    if (kind === "iTXt" && ascii(pos + 8, pos + 8 + key.length) === key && body[key.length] === 0) {
      // keyword \0, compression flag, compression method, language \0, translated keyword \0, text
      let i = key.length + 3;
      i = body.indexOf(0, i) + 1;
      i = body.indexOf(0, i) + 1;
      return JSON.parse(new TextDecoder().decode(body.subarray(i)));
    }
    if (kind === "IEND") break;
    pos += 12 + length;
  }
  return null;
}
```

## An example

A custom card, as exported:

```json
{
  "format": "cardsmith-card",
  "version": 1,
  "about": "A Magic: The Gathering card (a proxy or a custom card) as shown in this picture, saved by Cardsmith. ...",
  "name": "Grove Keeper",
  "custom": true,
  "layout": "normal",
  "shown_face": "Grove Keeper",
  "faces": [
    {
      "name": "Grove Keeper",
      "mana_cost": "{1}{G}",
      "type_line": "Legendary Creature — Elf Druid",
      "supertypes": ["Legendary"],
      "types": ["Creature"],
      "subtypes": ["Elf", "Druid"],
      "rules_text": "Reach\n{T}: Add {G}.",
      "flavor_text": "\"The roots remember.\"\n—Old saying",
      "power": "1",
      "toughness": "3",
      "loyalty": "",
      "defense": "",
      "colors": ["G"]
    }
  ],
  "colors": ["G"],
  "color_identity": ["G"],
  "rarity": "rare",
  "artist": "Me",
  "set": "",
  "collector_number": "",
  "language": "en",
  "scryfall_id": "",
  "template": "cardsmith-normal",
  "look": "",
  "made_with": "Cardsmith 0.2.0"
}
```

## The fields

Every field is always there. Text that does not apply is an empty string (`""`), and a list that
does not apply is empty (`[]`). Nothing is `null` and nothing is left out. Names follow Scryfall's
where Scryfall has one.

| Field | Type | Meaning |
|---|---|---|
| `format` | string | Always `"cardsmith-card"`. |
| `version` | number | `1`. It goes up only if a field changes meaning or is removed; new fields can appear without it changing. |
| `about` | string | One sentence saying what the record is, for a reader that has not seen this page. |
| `name` | string | The card's name. A two-faced card is `"Front // Back"`. |
| `custom` | boolean | `true` for a card written in Cardsmith (File › Custom card…), `false` for a real card looked up on Scryfall. |
| `layout` | string | Scryfall's layout: `normal`, `transform`, `modal_dfc`, `split`, `adventure`, `saga`, `class`, `planeswalker`, `battle`, `token`, … |
| `shown_face` | string | The name of the face this picture shows. For a one-faced card it is the card's name. |
| `faces` | list | One entry per face, in order (front first). Most cards have exactly one. See below. |
| `colors` | list | The card's colors as letters: `W` white, `U` blue, `B` black, `R` red, `G` green. Empty when colorless. |
| `color_identity` | list | The same letters, for the card's color identity. |
| `rarity` | string | `common`, `uncommon`, `rare` or `mythic` (sometimes `special` or `bonus`). |
| `artist` | string | Who made the art, as credited. |
| `set` | string | The set's code in capitals (`M10`). Empty for most custom cards. |
| `collector_number` | string | As printed (`146`, `12a`). Empty for most custom cards. |
| `language` | string | Two letters; `en` for English. |
| `scryfall_id` | string | Scryfall's id for the printing, for a looked-up card. Empty for a custom card. |
| `template` | string | The Cardsmith template the card was made on (its folder name). |
| `look` | string | The template's look, if one was chosen (such as `Extended Art`). Empty for the template's own. |
| `made_with` | string | The program and its version, such as `Cardsmith 0.2.0`. |

### A face

| Field | Type | Meaning |
|---|---|---|
| `name` | string | The face's name. |
| `mana_cost` | string | As printed, with each symbol in braces: `{2}{G}{G}`, `{X}{R}`, `{W/U}`. Empty when it has none (lands). |
| `type_line` | string | The whole type line as printed: `Legendary Creature — Elf Druid`. |
| `supertypes` | list | From the type line: `Legendary`, `Basic`, `Snow`, `World`. |
| `types` | list | `Creature`, `Instant`, `Sorcery`, `Artifact`, `Enchantment`, `Land`, `Planeswalker`, `Battle`, `Kindred`. |
| `subtypes` | list | The words after the dash: `["Elf", "Druid"]`. |
| `rules_text` | string | The rules, one ability per line with `\n` between them. Symbols are in braces (`{T}`, `{1}{G}`), and reminder text is in parentheses. |
| `flavor_text` | string | The flavor text as printed. Who said it is on its own line, starting `—`. |
| `power`, `toughness` | string | As printed (`2`, `*`, `1+*`). Empty for non-creatures. |
| `loyalty` | string | A planeswalker's starting loyalty. Empty otherwise. |
| `defense` | string | A battle's defense. Empty otherwise. |
| `colors` | list | This face's colors (letters as above). |

### Symbols in text

Costs and rules use Scryfall's notation: `{W}` `{U}` `{B}` `{R}` `{G}` for colored mana, `{C}`
for colorless, `{1}`…`{20}` and `{X}` for generic mana, and `{W/U}` and friends for hybrid. `{2/W}`
means two generic or one white, and `{W/P}` is Phyrexian. `{T}` is tap and `{Q}` is untap; `{E}`
is energy and `{S}` is snow.
