import { writePsd } from "ag-psd";
import { describe, expect, it } from "vitest";
import { initHeadlessPsd } from "../headless.js";
import { importTemplate, packageName } from "./package.js";

describe("importTemplate", () => {
  it("writes a whole package through the sink it is given, as the app's import does", async () => {
    initHeadlessPsd();
    const pixels = (w: number, h: number) => ({ width: w, height: h, data: new Uint8ClampedArray(w * h * 4).fill(200), colorSpace: "srgb" }) as ImageData;
    const psd = writePsd({ width: 8, height: 8, children: [{ name: "Layer 1", left: 0, top: 0, right: 8, bottom: 8, imageData: pixels(8, 8) }, { name: "Border", left: 2, top: 2, right: 6, bottom: 6, imageData: pixels(4, 4) }] }, { generateThumbnail: false });
    const files = new Map<string, Uint8Array>();
    let last = [0, 0];
    const result = await importTemplate(new Uint8Array(psd), "/somewhere/my-frame.psd", {
      sha256: "abc",
      write: (path, data) => void files.set(path, data),
      progress: (done, total) => (last = [done, total]),
    });
    expect(result.name).toBe("my-frame");
    expect([...files.keys()].filter((p) => p.endsWith(".png")).length).toBe(result.images);
    // Pictures first, then the document and the manifest.
    expect([...files.keys()].slice(-2)).toEqual(["doc.json", "manifest.json"]);
    const manifest = JSON.parse(new TextDecoder().decode(files.get("manifest.json")));
    expect(manifest).toMatchObject({ id: "my-frame", source: { file: "my-frame.psd", sha256: "abc" }, width: 8, height: 8 });
    expect(last).toEqual([2, 2]);
    // The pictures are real PNGs.
    expect([...files.get([...files.keys()].find((p) => p.endsWith(".png"))!)!.subarray(0, 4)]).toEqual([0x89, 0x50, 0x4e, 0x47]);
  });

  it("names a package after its file", () => {
    expect(packageName("C:\\Users\\me\\Downloads\\normal-extended.psd")).toBe("normal-extended");
    expect(packageName("pw-tf-front.PSB")).toBe("pw-tf-front");
  });
});
