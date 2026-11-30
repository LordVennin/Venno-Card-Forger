/**
 * pnpm import:psd <psd> -o <template-dir>
 *
 * Converts a Proxyshop-style PSD into a template package (SPEC §3): doc.json,
 * assets/ and manifest.json. The PSD is only ever read here or by the app's
 * own import; rendering uses the package.
 */
import { createHash } from "node:crypto";
import { mkdir, readFile, rm, writeFile } from "node:fs/promises";
import { basename, dirname, join, resolve } from "node:path";
import { parseArgs } from "node:util";
import { deflateSync } from "node:zlib";
import { setDeflate } from "../png.js";
import { describeBindings } from "./bindings.js";
import { importTemplate } from "./package.js";

const { values, positionals } = parseArgs({ allowPositionals: true, options: { out: { type: "string", short: "o" } } });
const input = positionals[0];
if (!input || !values.out) {
  console.error("usage: pnpm import:psd <psd> -o <template-dir>");
  process.exit(2);
}

const started = performance.now();
const file = resolve(input);
const outDir = resolve(values.out);
// Node's zlib is quicker than the pure-JavaScript compressor the app uses.
setDeflate((data) => deflateSync(data, { level: 3 }));

const bytes = await readFile(file);
await rm(outDir, { recursive: true, force: true });
await mkdir(join(outDir, "assets"), { recursive: true });
const result = await importTemplate(bytes, basename(file), {
  sha256: createHash("sha256").update(bytes).digest("hex"),
  write: async (path, data) => {
    const target = join(outDir, path);
    await mkdir(dirname(target), { recursive: true });
    await writeFile(target, data);
  },
});

for (const warning of result.warnings) console.error(`warning: ${warning}`);
console.error(describeBindings(result.bindings));
console.error(
  `${basename(file)} -> ${outDir}: ${result.layers} layers, ${result.images} images (${(result.imageBytes / 1e6).toFixed(1)} MB), ` +
    `${result.warnings.length} warning${result.warnings.length === 1 ? "" : "s"}, ${((performance.now() - started) / 1000).toFixed(1)} s`,
);
