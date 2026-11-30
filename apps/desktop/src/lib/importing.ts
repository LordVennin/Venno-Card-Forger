/**
 * Import Proxyshop templates from the app: each PSD is read by the native
 * side, converted in a worker by the same importer the command line uses, and
 * written back into the template library as a package.
 *
 * A package is written into a hidden folder and only takes its name once it
 * is complete, so a failed import leaves the library as it was. Importing a
 * template again replaces the package made before.
 */
import { packageName } from "@cardsmith/importer/import";
import type { ImportMessage, ImportRequest } from "./import.worker";
import { native } from "./native";

export type ImportStatus = { file: string; index: number; count: number; phase: "reading" | "converting" | "finishing"; percent: number };
export type Imported = { name: string; warnings: number; /** Seconds spent reading the file, converting it, and writing the last of it. */ seconds: { read: number; convert: number; write: number } };
export type ImportOutcome = { imported: Imported[]; failed: { file: string; error: string }[] };

const baseName = (path: string) => path.replace(/^.*[\\/]/, "");

/** Import one PSD into the library under its own name. */
async function importOne(path: string, onProgress: (phase: ImportStatus["phase"], percent: number) => void): Promise<Imported> {
  const name = packageName(path);
  onProgress("reading", 0);
  const started = performance.now();
  const bytes = await native.psdInParts(path, 16 << 20, (done, total) => onProgress("reading", Math.round((100 * done) / total)));
  const read = performance.now();
  await native.importBegin(name);
  const worker = new Worker(new URL("./import.worker.ts", import.meta.url), { type: "module" });
  try {
    // Files are written one at a time, in the order they come.
    let writing: Promise<void> = Promise.resolve();
    let failedWrite: unknown = null;
    const outcome = await new Promise<{ warnings: string[] }>((resolve, reject) => {
      worker.onerror = (event) => reject(new Error(event.message || "The importer stopped."));
      worker.onmessage = (event: MessageEvent<ImportMessage>) => {
        const message = event.data;
        if (message.type === "write") {
          writing = writing.then(() => native.importWrite(name, message.path, message.data)).catch((err) => void (failedWrite ??= err));
        } else if (message.type === "progress") {
          onProgress("converting", Math.round((100 * message.done) / Math.max(message.total, 1)));
        } else if (message.type === "done") {
          resolve({ warnings: message.warnings });
        } else {
          reject(new Error(message.error));
        }
      };
      const request: ImportRequest = { name, fileName: baseName(path), bytes: bytes.buffer as ArrayBuffer };
      worker.postMessage(request, [request.bytes]);
    });
    onProgress("finishing", 100);
    const converted = performance.now();
    await writing;
    if (failedWrite) throw failedWrite;
    await native.importFinish(name);
    const s = (ms: number) => Math.round(ms / 100) / 10;
    return { name, warnings: outcome.warnings.length, seconds: { read: s(read - started), convert: s(converted - read), write: s(performance.now() - converted) } };
  } catch (err) {
    await native.importAbort(name).catch(() => {});
    throw err;
  } finally {
    worker.terminate();
  }
}

/** Import PSDs one after another. One that fails does not stop the others. */
export async function importPsds(paths: string[], onStatus: (status: ImportStatus) => void, onImported?: (one: Imported) => void | Promise<void>): Promise<ImportOutcome> {
  const outcome: ImportOutcome = { imported: [], failed: [] };
  for (const [i, path] of paths.entries()) {
    const file = baseName(path);
    try {
      const one = await importOne(path, (phase, percent) => onStatus({ file, index: i, count: paths.length, phase, percent }));
      outcome.imported.push(one);
      await onImported?.(one);
    } catch (err) {
      outcome.failed.push({ file, error: err instanceof Error ? err.message : String(err) });
    }
  }
  return outcome;
}
