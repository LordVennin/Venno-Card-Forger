/**
 * Importing a Proxyshop template, in a worker of its own.
 *
 * The importer is the same code `pnpm import:psd` runs (packages/importer):
 * it reads the PSD with ag-psd and writes a template package. Converting a
 * large PSD takes from seconds to a minute, so it runs here, beside the
 * window, which stays usable. Every file of the package is handed back to the
 * window to be written by the app's native side; this worker cannot reach it.
 */
import { importTemplate } from "@cardsmith/importer/import";

export type ImportRequest = { name: string; fileName: string; bytes: ArrayBuffer };
export type ImportMessage =
  | { type: "write"; path: string; data: Uint8Array }
  | { type: "progress"; done: number; total: number }
  | { type: "done"; layers: number; images: number; warnings: string[] }
  | { type: "failed"; error: string };

const post = (message: ImportMessage, transfer: Transferable[] = []) => (self as unknown as Worker).postMessage(message, transfer);

/** The file's SHA-256, for the manifest; left out where the browser has no digest. */
async function sha256(bytes: Uint8Array): Promise<string | undefined> {
  try {
    const digest = await crypto.subtle.digest("SHA-256", bytes as Uint8Array<ArrayBuffer>);
    return [...new Uint8Array(digest)].map((b) => b.toString(16).padStart(2, "0")).join("");
  } catch {
    return undefined;
  }
}

self.onmessage = async (event: MessageEvent<ImportRequest>) => {
  const { fileName, bytes } = event.data;
  try {
    const data = new Uint8Array(bytes);
    let shown = -1;
    const result = await importTemplate(data, fileName, {
      sha256: await sha256(data),
      // Each file is handed over, not copied.
      write: (path, file) => post({ type: "write", path, data: file }, [file.buffer]),
      progress: (done, total) => {
        const percent = Math.floor((100 * done) / Math.max(total, 1));
        if (percent !== shown) {
          shown = percent;
          post({ type: "progress", done, total });
        }
      },
    });
    post({ type: "done", layers: result.layers, images: result.images, warnings: result.warnings });
  } catch (err) {
    post({ type: "failed", error: err instanceof Error ? err.message : String(err) });
  }
};
