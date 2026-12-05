/**
 * Text saved inside a PNG, in an `iTXt` chunk (UTF-8 text under a keyword), as image programs
 * keep a description or a source: viewers show the picture as before, and the text can be read back
 * (Python: `PIL.Image.open(path).text[keyword]`; `exiftool -b -<keyword> file.png`).
 */

const CRC = (() => {
  const table = new Uint32Array(256);
  for (let n = 0; n < 256; n++) {
    let c = n;
    for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    table[n] = c >>> 0;
  }
  return table;
})();

function crc32(bytes: Uint8Array): number {
  let c = 0xffffffff;
  for (const b of bytes) c = CRC[(c ^ b) & 0xff]! ^ (c >>> 8);
  return (c ^ 0xffffffff) >>> 0;
}

const SIGNATURE = [137, 80, 78, 71, 13, 10, 26, 10];
const latin = (s: string) => Uint8Array.from(s, (ch) => ch.charCodeAt(0) & 0xff);

/** The PNG with `text` saved under `keyword` (1 to 79 plain letters), just after its header chunk. Any text already there under that keyword is replaced. */
export function withText(png: Uint8Array, keyword: string, text: string): Uint8Array {
  if (!SIGNATURE.every((b, i) => png[i] === b)) throw new Error("Not a PNG");
  const body = new Uint8Array([...latin(keyword), 0, 0, 0, 0, 0, ...new TextEncoder().encode(text)]);
  const chunk = new Uint8Array(12 + body.length);
  const view = new DataView(chunk.buffer);
  view.setUint32(0, body.length);
  chunk.set(latin("iTXt"), 4);
  chunk.set(body, 8);
  view.setUint32(8 + body.length, crc32(chunk.subarray(4, 8 + body.length)));
  // Kept: every chunk but an earlier text of ours; the new one goes after IHDR (the first chunk).
  const parts: Uint8Array[] = [png.subarray(0, 8)];
  let at = 8;
  let first = true;
  while (at + 12 <= png.length) {
    const len = new DataView(png.buffer, png.byteOffset + at, 4).getUint32(0);
    const end = at + 12 + len;
    const type = String.fromCharCode(...png.subarray(at + 4, at + 8));
    const ours = type === "iTXt" && readChunkKeyword(png.subarray(at + 8, at + 8 + len)) === keyword;
    if (!ours) parts.push(png.subarray(at, end));
    if (first) parts.push(chunk);
    first = false;
    at = end;
  }
  const out = new Uint8Array(parts.reduce((n, p) => n + p.length, 0));
  let o = 0;
  for (const p of parts) {
    out.set(p, o);
    o += p.length;
  }
  return out;
}

function readChunkKeyword(data: Uint8Array): string {
  const zero = data.indexOf(0);
  return zero < 0 ? "" : String.fromCharCode(...data.subarray(0, zero));
}

/** The text saved under `keyword` in a PNG's uncompressed `iTXt` chunk, or null. */
export function readText(png: Uint8Array, keyword: string): string | null {
  let at = 8;
  while (at + 12 <= png.length) {
    const len = new DataView(png.buffer, png.byteOffset + at, 4).getUint32(0);
    const type = String.fromCharCode(...png.subarray(at + 4, at + 8));
    const data = png.subarray(at + 8, at + 8 + len);
    if (type === "iTXt" && readChunkKeyword(data) === keyword && data[keyword.length + 1] === 0) {
      // keyword \0, compression flag, method, language \0, translated keyword \0, text
      let i = keyword.length + 3;
      i = data.indexOf(0, i) + 1;
      i = data.indexOf(0, i) + 1;
      return new TextDecoder().decode(data.subarray(i));
    }
    at += 12 + len;
  }
  return null;
}
