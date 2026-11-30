/**
 * A minimal PNG writer. The importer writes hundreds of layer images, some of
 * them card-sized, so it compresses at a fast setting.
 *
 * It runs in Node (the command line) and in the app's webview (importing from
 * the app), so it uses plain byte arrays. Compression is pure JavaScript by
 * default; the command line hands it Node's own zlib, which is quicker.
 */
import { zlibSync } from "fflate";

/** zlib-format compression (what a PNG's image data is). */
export type Deflate = (data: Uint8Array) => Uint8Array;

let deflate: Deflate = (data) => zlibSync(data, { level: 3 });

/** Use another zlib compressor, such as Node's `deflateSync`. */
export function setDeflate(fn: Deflate): void {
  deflate = fn;
}

const CRC_TABLE = (() => {
  const table = new Uint32Array(256);
  for (let n = 0; n < 256; n++) {
    let c = n;
    for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    table[n] = c >>> 0;
  }
  return table;
})();

function crc32(data: Uint8Array): number {
  let c = 0xffffffff;
  for (let i = 0; i < data.length; i++) c = CRC_TABLE[(c ^ data[i]!) & 0xff]! ^ (c >>> 8);
  return (c ^ 0xffffffff) >>> 0;
}

function chunk(type: string, data: Uint8Array): Uint8Array {
  const out = new Uint8Array(12 + data.length);
  const view = new DataView(out.buffer);
  view.setUint32(0, data.length);
  for (let i = 0; i < 4; i++) out[4 + i] = type.charCodeAt(i);
  out.set(data, 8);
  view.setUint32(8 + data.length, crc32(out.subarray(4, 8 + data.length)));
  return out;
}

function concat(parts: Uint8Array[]): Uint8Array {
  const out = new Uint8Array(parts.reduce((n, p) => n + p.length, 0));
  let at = 0;
  for (const part of parts) {
    out.set(part, at);
    at += part.length;
  }
  return out;
}

/**
 * Encode 8-bit pixels as PNG. `channels` is 4 for straight-alpha RGBA or 1 for
 * grayscale; `pixels` is row-major with no padding.
 */
export function encodePng(width: number, height: number, pixels: Uint8Array, channels: 1 | 4 = 4): Uint8Array {
  const stride = width * channels;
  if (pixels.length !== stride * height) throw new Error(`PNG: expected ${stride * height} bytes, got ${pixels.length}`);
  // Each scanline is prefixed with its filter type; 0 (none) keeps this simple and fast.
  const raw = new Uint8Array((stride + 1) * height);
  for (let y = 0; y < height; y++) {
    raw.set(pixels.subarray(y * stride, (y + 1) * stride), y * (stride + 1) + 1);
  }
  const header = new Uint8Array(13);
  const view = new DataView(header.buffer);
  view.setUint32(0, width);
  view.setUint32(4, height);
  header[8] = 8; // bits per channel
  header[9] = channels === 4 ? 6 : 0; // color type: RGBA or grayscale
  return concat([new Uint8Array([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]), chunk("IHDR", header), chunk("IDAT", deflate(raw)), chunk("IEND", new Uint8Array(0))]);
}
