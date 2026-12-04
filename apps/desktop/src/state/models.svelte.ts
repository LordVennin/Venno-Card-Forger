/**
 * Downloading the LaMa model, the model-based fill tier, from the app: the first time it is
 * wanted, with the user's say-so (it is about 240 MB with ONNX Runtime). It lands in the cache
 * the command line's `cardsmith models` uses too.
 */
import { native } from "../lib/native";
import { card } from "./card.svelte";

export const lama = $state({ downloading: false, stopping: false, message: "", error: "" });

/** Whether the LaMa model and what runs it are on this machine. */
export const lamaReady = () => card.tiers.find((t) => t.id === "lama")?.ok ?? false;

/** Download it, saying how far it has got. True once it is ready. */
export async function installLama(): Promise<boolean> {
  if (lama.downloading) return false;
  Object.assign(lama, { downloading: true, stopping: false, message: "Starting…", error: "" });
  const mb = (bytes: number) => Math.round(bytes / 1e6);
  const stop = await native.onModelProgress((p) => {
    lama.message =
      p.part === "runtime"
        ? "Downloading ONNX Runtime, which runs it…"
        : `Downloading the model: ${mb(p.done)}${p.total ? ` of ${mb(p.total)}` : ""} MB`;
  });
  try {
    await native.installLama();
    card.tiers = await native.fillTiers();
    if (!lamaReady()) lama.error = card.tiers.find((t) => t.id === "lama")?.reason ?? "It still cannot run.";
  } catch (err) {
    lama.error = err instanceof Error ? err.message : String(err);
  } finally {
    stop();
    lama.downloading = false;
    lama.message = "";
  }
  return lamaReady();
}

export function stopLama() {
  lama.stopping = true;
  void native.cancelModelDownload();
}
