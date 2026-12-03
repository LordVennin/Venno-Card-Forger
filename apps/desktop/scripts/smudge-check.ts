/**
 * Smudges across a built card's art in the WebAssembly core, as the app does (on a paint layer
 * just above the art, picking up the art beneath it), with timings, and writes the card to a PNG.
 * With "mixer" last, uses the mixer brush instead, loaded with a patch from the top of the art.
 *   tsx scripts/smudge-check.ts <template-dir> <fonts-dir> <card.json> <art> <out.png> [zoom] [brush size] [strength] [mixer]
 */
import { readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { Core } from "../src/lib/core";

const [templateDir, fontsDir, cardFile, art, out, zoom, size, strength, mode] = process.argv.slice(2);
const mixer = mode === "mixer";
if (!out) {
  console.error("usage: tsx scripts/smudge-check.ts <template-dir> <fonts-dir> <card.json> <art> <out.png> [zoom] [brush size] [strength]");
  process.exit(2);
}
const core = await Core.load(readFileSync(new URL("../src/wasm/cardsmith.wasm", import.meta.url)));
const images = () => {
  const missing = core.missingAssets();
  missing.forEach((m, i) => core.addAsset(m.id, readFileSync(join(templateDir!, m.path)), i === missing.length - 1));
};
for (const name of readdirSync(fontsDir!)) {
  try {
    core.addFont(readFileSync(join(fontsDir!, name)));
  } catch {}
}
core.setDirect(true);
core.openTemplate(readFileSync(join(templateDir!, "doc.json"), "utf8"), readFileSync(join(templateDir!, "manifest.json"), "utf8"));
core.setView({ scale: Number(zoom ?? 0.25), x: 0, y: 0, width: 1200, height: 900 });
images();
core.setArt(readFileSync(art!));
core.buildCard({ scryfall: JSON.parse(readFileSync(cardFile!, "utf8")) });
images();
const find = (layers: any[], test: (l: any) => boolean): any => layers.flatMap((l) => (test(l) ? [l] : l.children ? [find(l.children, test)].filter(Boolean) : []))[0];
const doc = core.doc();
const artLayer = find(doc.root.children, (l) => l.role === "card.art");
const box = core.layerBox(artLayer.id)!;

let started = performance.now();
const layer = core.addPaintLayerAbove(mixer ? "Mixer" : "Smudge", artLayer.id);
if (mixer) {
  const patch = core.loadMixer(box.x + box.width * 0.3, box.y + box.height * 0.15, Number(size ?? 120));
  console.log(`loaded a ${patch.side} px patch`);
}
const brush = mixer
  ? { size: Number(size ?? 120), hardness: 0.6, opacity: 0.8, erase: false, color: [0, 0, 0] as [number, number, number], mixer: true, wet: Number(strength ?? 0.5), load: 0.6, mix: 0.4 }
  : { size: Number(size ?? 120), hardness: 0.6, opacity: 1, erase: false, color: [0, 0, 0] as [number, number, number], smudge: true, strength: Number(strength ?? 0.6) };
core.strokeBegin(layer, brush);
console.log(`paint layer and stroke start: ${(performance.now() - started).toFixed(0)} ms`);
// A zigzag across the middle of the art, sent four pointer positions a frame, as a quick hand gives them.
const points: [number, number, number][] = [];
for (let i = 0; i <= 80; i++) {
  const t = i / 80;
  points.push([box.x + box.width * (0.15 + 0.7 * t), box.y + box.height * (0.5 + 0.25 * Math.sin(t * Math.PI * 4)), 1]);
}
const times: number[] = [];
for (let i = 0; i < points.length; i += 4) {
  started = performance.now();
  core.strokeThrough(points.slice(i, i + 4));
  core.display();
  times.push(performance.now() - started);
}
started = performance.now();
core.strokeEnd(mixer ? "Mixer brush" : "Smudge");
const end = performance.now() - started;
const sorted = [...times].sort((a, b) => a - b);
console.log(`${mixer ? "mixer brush" : "smudge"}, per frame of pointer moves: first ${times[0]!.toFixed(0)} ms, median ${sorted[Math.floor(sorted.length / 2)]!.toFixed(0)} ms, worst ${sorted[sorted.length - 1]!.toFixed(0)} ms; ending the stroke ${end.toFixed(0)} ms`);
const after = core.doc();
const order = (find(after.root.children, (l) => l.id === layer) ? "found" : "missing") + "; layers: " + JSON.stringify(after.root.children.map((l: any) => l.name).slice(0, 12));
console.log(`the smudge layer is ${order}`);
writeFileSync(out!, core.exportPng());
console.log(`wrote ${out}`);
