/**
 * The app's native side (src-tauri): folders the user chose, Scryfall and
 * hexproof.io lookups, and fills. Only commands and files cross this bridge;
 * frames stay in the WebAssembly core.
 */
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { open, save } from "@tauri-apps/plugin-dialog";
import type { FillInfo } from "./core";

/** False in a plain browser (the parity tests, `vite` on its own), where there is no native side. */
export const hasNative = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

/** What is saved. `templatesFolder` is empty while the template library is in its default place. */
export type Settings = { templatesFolder: string; fontsDir: string; /** WebKitGTK's DMA-BUF renderer off (from the next start): slower, for drivers that leave the window half drawn. */ safeDrawing?: boolean };
/** The settings, and where the template library is now and by default. */
export type SettingsView = Settings & { templatesIn: string; templatesDefault: string; /** The app's own fonts folder (Proxyshop's fonts, downloaded, and fonts added by hand) and how many are in it. */ fontsOwn: string; fontsOwnCount: number };
export type FontFetch = { got: string[]; failed: string[]; had: number };
export type TemplateEntry = { folder: string; id: string; name: string; buildable: boolean };
export type Printing = { set: string; setName: string; number: string; year: string; rarity: string; artist: string; thumbnail: string | null };
export type Extras = { setSize: number | null; symbolSvg: string | null; watermarkSvg: string | null };
/** Scryfall's JSON for a card with its layout settled, the face wanted, and what goes with its set. */
export type Found = { scryfall: Record<string, any>; name: string; extras: Extras };
export type SetEntry = { code: string; name: string; released: string; kind: string };
/** A symbol of the symbols package (its folder) and the sets that use it, newest first. */
export type SymbolEntry = { symbol: string; sets: SetEntry[] };
export type TierState = { id: "sd" | "lama" | "patchmatch"; ok: boolean; reason: string | null };
/** A patch for a picture: where it goes in the picture's pixels, and how many of them one of its pixels covers. */
export type PatchResult = { ticket: number; provider: string; notices: string[]; ms: number; x: number; y: number; width: number; height: number; scale: number };
/** A template in Proxyshop's downloader. `draws` lists its looks and their layouts. */
export type Downloadable = { file: string; about: string; bytes: number; draws: string[]; installed: boolean };
export type DownloadProgress = { file: string; phase: "downloading" | "unpacking"; done: number; total: number | null };
export type FillResult = { ticket: number | null; provider: string; notices: string[]; ms: number; workWidth: number };

const bytes = async (command: string, args: Record<string, unknown>) => new Uint8Array(await invoke<ArrayBuffer>(command, args));

export const native = {
  settings: () => invoke<SettingsView>("settings"),
  saveSettings: (settings: Settings) => invoke<void>("save_settings", { settings }),
  templates: () => invoke<TemplateEntry[]>("templates"),
  template: (folder: string) => invoke<{ doc: string; manifest: string }>("template", { folder }),
  templateAsset: (folder: string, path: string) => bytes("template_asset", { folder, path }),
  fonts: () => invoke<string[]>("fonts"),
  font: (name: string) => bytes("font", { name }),
  /** Download whichever of Proxyshop's fonts the app's own folder lacks. */
  downloadFonts: () => invoke<FontFetch>("download_fonts"),
  /** Pick font files and copy them into the app's own fonts folder; how many were copied, or null if none were picked. */
  installFonts: async () => {
    const picked = await open({ title: "Choose font files to install", multiple: true, filters: [{ name: "Fonts", extensions: ["ttf", "otf", "ttc", "TTF", "OTF", "TTC"] }] });
    const paths = picked === null ? [] : Array.isArray(picked) ? picked : [picked];
    return paths.length ? invoke<number>("install_fonts", { paths }) : null;
  },
  showFonts: () => invoke<void>("show_fonts"),
  /** The looks a library template offers (none when only one). */
  templateLooks: (folder: string) => invoke<string[]>("template_looks", { folder }),
  /** What an art file's name says about its card: `Name (Artist) [SET] {number}`. */
  artName: (file: string) => invoke<{ name: string; set: string; number: string; artist: string }>("art_name", { file }),
  picturesIn: (folder: string) => invoke<string[]>("pictures_in", { folder }),
  /** A path in `folder` for `stem.ext` that is not taken yet. */
  freePath: (folder: string, stem: string, ext: string) => invoke<string>("free_path", { folder, stem, ext }),
  /** Pick several pictures (art for a batch). */
  choosePictures: async () => {
    const picked = await open({ title: "Choose the art for the cards", multiple: true, filters: [{ name: "Pictures", extensions: ["png", "jpg", "jpeg", "webp"] }] });
    return picked === null ? [] : Array.isArray(picked) ? picked : [picked];
  },
  /** Proxyshop's fonts finished downloading in the background (the number that came). */
  onFontsChanged: (handler: (count: number) => void): Promise<UnlistenFn> => listen<number>("fonts-changed", (event) => handler(event.payload)),
  artFile: (path: string) => bytes("art_file", { path }),
  autocomplete: (typed: string) => invoke<string[]>("autocomplete", { typed }),
  printings: (name: string) => invoke<Printing[]>("printings", { name }),
  card: (name: string, set?: string, number?: string) => invoke<Found>("card", { name, set, number }),
  setSymbol: (set: string, rarity: string, typeLine: string) => invoke<Extras>("set_symbol", { set, rarity, typeLine }),
  sets: () => invoke<SetEntry[]>("sets"),
  /** Every symbol of the downloaded symbols package with the sets that use it; `downloaded` is when (seconds since 1970), or null. */
  symbolCatalog: () => invoke<{ downloaded: number | null; symbols: SymbolEntry[] }>("symbol_catalog"),
  /** Some symbols' drawings (SVG text) in a rarity letter (C, U, R, M, T, S); null where there is none. */
  symbolSvgs: (symbols: string[], rarity: string) => invoke<(string | null)[]>("symbol_svgs", { symbols, rarity }),
  /** Download the symbols package and set data from hexproof.io again. */
  downloadSymbols: () => invoke<void>("download_symbols"),
  fillTiers: () => invoke<TierState[]>("fill_tiers"),
  /** Download the LaMa model and ONNX Runtime (about 240 MB), unless they are there. Progress as `onModelProgress`. */
  installLama: () => invoke<void>("install_lama"),
  cancelModelDownload: () => invoke<void>("cancel_model_download"),
  onModelProgress: (handler: (progress: { part: "model" | "runtime"; done: number; total: number | null }) => void): Promise<UnlistenFn> =>
    listen<{ part: "model" | "runtime"; done: number; total: number | null }>("model-download", (event) => handler(event.payload)),
  /** Fill around the card's art: `art` is the art's file bytes, as the card holds it. */
  fill: (art: Uint8Array, info: FillInfo, tier: string, seed: number, prompt: string) => invoke<FillResult>("fill", art, { headers: { "x-args": encodeURIComponent(JSON.stringify({ info, tier, seed, prompt })) } }),
  fillImage: (ticket: number) => bytes("fill_image", { ticket }),
  /** Paint over a rectangle (left, top, right, bottom, in the picture's pixels) of a picture from its surroundings. */
  fillSelection: (picture: Uint8Array, hole: [number, number, number, number], tier: string, seed: number, prompt = "") =>
    invoke<PatchResult>("fill_selection", picture, { headers: { "x-args": encodeURIComponent(JSON.stringify({ hole, tier, seed, prompt })) } }),

  /** Which upscaling models are downloaded. */
  upscaleModels: () => invoke<Record<string, boolean>>("upscale_models"),
  /** Upscale a picture four times with "fast" or "best" (downloading the model the first time). */
  upscale: (picture: Uint8Array, model: string) => invoke<{ ticket: number; width: number; height: number; model: string; ms: number }>("upscale", picture, { headers: { "x-model": model } }),
  cancelUpscale: () => invoke<void>("cancel_upscale"),
  onUpscaleProgress: (handler: (progress: { phase: "downloading" | "upscaling"; done: number; total: number }) => void): Promise<UnlistenFn> =>
    listen<{ phase: "downloading" | "upscaling"; done: number; total: number }>("upscale-progress", (event) => handler(event.payload)),
  /** Spot healing: fill a brushed shape of a picture (`mask`, one byte a pixel, `size` across from `at` in the picture's pixels) from around it. */
  healSpot: (picture: Uint8Array, mask: Uint8Array, at: [number, number], size: [number, number], tier: string, seed: number) => {
    const body = new Uint8Array(4 + picture.length + mask.length);
    new DataView(body.buffer).setUint32(0, picture.length, true);
    body.set(picture, 4);
    body.set(mask, 4 + picture.length);
    return invoke<PatchResult>("heal_spot", body, { headers: { "x-args": encodeURIComponent(JSON.stringify({ at, size, tier, seed })) } });
  },

  /** Ask where to save a picture, then write it there. Returns the path, or null if the user backed out. */
  async savePng(suggested: string, data: () => Uint8Array | Promise<Uint8Array>): Promise<string | null> {
    const path = await save({ title: "Export the card as a picture", defaultPath: suggested, filters: [{ name: "PNG picture", extensions: ["png"] }] });
    if (!path) return null;
    await native.writeFile(path, await data());
    return path;
  },

  /** Ask where to save the document, then write it there. Returns the path, or null if the user backed out. */
  async saveDocument(suggested: string, data: () => Uint8Array | Promise<Uint8Array>): Promise<string | null> {
    const path = await save({ title: "Save the card", defaultPath: suggested, filters: [{ name: "Cardsmith document", extensions: ["cardsmith"] }] });
    if (!path) return null;
    await native.writeFile(path, await data());
    return path;
  },

  documentFile: (path: string) => bytes("document_file", { path }),
  /** Ask for a saved document and read it. Null if the user backed out. */
  async openDocument(): Promise<{ path: string; data: Uint8Array } | null> {
    const path = await open({ title: "Open a card", filters: [{ name: "Cardsmith document", extensions: ["cardsmith"] }] });
    return typeof path === "string" ? { path, data: await native.documentFile(path) } : null;
  },

  // ---- importing templates: the conversion runs in a worker here, the files are read and written there

  /** A PSD read in parts, which crosses the bridge much faster than in one piece. */
  async psdInParts(path: string, part = 16 << 20, onRead?: (done: number, total: number) => void): Promise<Uint8Array> {
    const size = await invoke<number>("file_size", { path });
    const out = new Uint8Array(size);
    for (let offset = 0; offset < size; offset += part) {
      out.set(await bytes("psd_part", { path, offset, length: Math.min(part, size - offset) }), offset);
      onRead?.(Math.min(offset + part, size), size);
    }
    return out;
  },
  importBegin: (name: string) => invoke<void>("import_begin", { name }),
  importWrite: (name: string, path: string, data: Uint8Array) =>
    invoke<void>("import_write", data, { headers: { "x-name": encodeURIComponent(name), "x-path": encodeURIComponent(path) } }),
  importFinish: (name: string) => invoke<void>("import_finish", { name }),
  importAbort: (name: string) => invoke<void>("import_abort", { name }),
  showTemplates: () => invoke<void>("show_templates"),
  /** Show a folder in the file manager. */
  openFolder: (path: string) => invoke<void>("show_folder", { path }),

  // ---- downloading Proxyshop's templates

  templateCatalog: () => invoke<Downloadable[]>("template_catalog"),
  /** Download a template and take its PSD out of the archive; answers with the PSD's path. */
  downloadTemplate: (file: string) => invoke<string>("download_template", { file }),
  cancelDownload: () => invoke<void>("cancel_download"),
  discardDownload: (file: string) => invoke<void>("discard_download", { file }),
  onDownloadProgress: (handler: (progress: DownloadProgress) => void): Promise<UnlistenFn> => listen<DownloadProgress>("template-download", (event) => handler(event.payload)),
  /** Ask for PSD files to import; several can be picked at once. */
  async choosePsds(): Promise<string[]> {
    const picked = await open({ title: "Choose Proxyshop templates (PSD files) to import", multiple: true, filters: [{ name: "Photoshop templates", extensions: ["psd", "psb"] }] });
    return Array.isArray(picked) ? picked : typeof picked === "string" ? [picked] : [];
  },

  /** Write bytes to a file. The bytes go as the request's body, not as JSON. */
  writeFile: (path: string, data: Uint8Array) => invoke<void>("write_file", data, { headers: { "x-path": encodeURIComponent(path) } }),

  async chooseFolder(title: string): Promise<string | null> {
    const picked = await open({ directory: true, title });
    return typeof picked === "string" ? picked : null;
  },
  async chooseArt(): Promise<string | null> {
    const picked = await open({ title: "Choose the card's art", filters: [{ name: "Pictures", extensions: ["png", "jpg", "jpeg", "webp"] }] });
    return typeof picked === "string" ? picked : null;
  },
};
