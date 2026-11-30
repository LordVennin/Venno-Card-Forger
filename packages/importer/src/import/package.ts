/**
 * PSD -> template package (SPEC §3): doc.json, assets/ and manifest.json.
 *
 * Shared by the command line (`pnpm import:psd`) and the app, which runs it in
 * a worker. Where the files go is the caller's business: they are handed to
 * `write` one by one, images first, doc.json and manifest.json last.
 */
import { decodeLayerPixels, readPsd } from "ag-psd";
import type { Layer as PsdLayer } from "ag-psd";
import { initHeadlessPsd } from "../headless.js";
import { generateBindings, type Bindings } from "./bindings.js";
import { convertPsd } from "./convert.js";

export type ImportResult = {
  /** The package's name: the file's name without .psd. */
  name: string;
  layers: number;
  images: number;
  imageBytes: number;
  warnings: string[];
  bindings: Bindings;
};

export type ImportOptions = {
  /** Receives every file of the package, by its path inside the package. */
  write: (path: string, data: Uint8Array) => void | Promise<void>;
  /** The PSD's SHA-256 as hex, recorded in the manifest when given. */
  sha256?: string;
  /** Told how far the conversion has got, in layers. */
  progress?: (done: number, total: number) => void;
};

const encoder = new TextEncoder();

/** The name a template package gets from its file: "normal-extended.psd" -> "normal-extended". */
export function packageName(fileName: string): string {
  return fileName.replace(/^.*[\\/]/, "").replace(/\.ps[db]$/i, "");
}

/** Convert a PSD's bytes into a template package, written through `options.write`. */
export async function importTemplate(bytes: Uint8Array, fileName: string, options: ImportOptions): Promise<ImportResult> {
  initHeadlessPsd();
  const name = packageName(fileName);
  // Layer pixels stay compressed until each layer is converted, so memory use follows the largest layer, not the file.
  const psd = readPsd(bytes, { useRawData: true, useImageData: true, skipCompositeImageData: true, skipThumbnail: true, skipLinkedFilesData: true });

  let total = 0;
  const countPsd = (list: PsdLayer[] | undefined) => {
    for (const layer of list ?? []) {
      total++;
      countPsd(layer.children);
    }
  };
  countPsd(psd.children);

  const writes: Promise<void>[] = [];
  let images = 0;
  let imageBytes = 0;
  let done = 0;
  const { doc, warnings, textInk } = convertPsd(psd, {
    emit(path, png) {
      images++;
      imageBytes += png.length;
      const written = options.write(path, png);
      if (written) writes.push(written);
    },
    decode(layer) {
      if (layer.rawData || layer.mask) decodeLayerPixels(layer, true);
      options.progress?.(++done, total);
    },
    release(layer) {
      layer.imageData = undefined;
      layer.rawData = undefined;
      if (layer.mask) layer.mask.imageData = undefined;
    },
  });
  await Promise.all(writes);

  let layers = 0;
  const count = (list: { kind: string; children?: unknown[] }[]) => {
    for (const layer of list) {
      layers++;
      if (layer.kind === "group") count(layer.children as { kind: string }[]);
    }
  };
  count(doc.root.children);

  const bindings = generateBindings(doc);
  await options.write("doc.json", encoder.encode(JSON.stringify(doc, null, 1) + "\n"));
  const manifest = {
    id: name,
    name,
    source: { file: fileName.replace(/^.*[\\/]/, ""), ...(options.sha256 ? { sha256: options.sha256 } : {}), bytes: bytes.length },
    width: doc.width,
    height: doc.height,
    dpi: doc.dpi,
    layers,
    warnings,
    bindings,
    textInk,
  };
  await options.write("manifest.json", encoder.encode(JSON.stringify(manifest, null, 2) + "\n"));
  return { name, layers, images, imageBytes, warnings, bindings };
}
