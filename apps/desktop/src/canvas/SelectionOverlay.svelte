<script lang="ts">
  import type { Selection } from "../lib/core";
  import { ed } from "../state/editor.svelte";
  import { onScreen, pointOnScreen } from "../state/view";

  // The selection drawn over the card: tinted inside, its edge marked.
  function drawSelection(node: HTMLCanvasElement, s: Selection) {
    const draw = (s: Selection) => {
      [node.width, node.height] = [s.w, s.h];
      const image = new ImageData(s.w, s.h);
      const m = s.mask;
      for (let y = 0; y < s.h; y++) {
        for (let x = 0; x < s.w; x++) {
          const i = y * s.w + x;
          const v = m[i]!;
          if (!v) continue;
          const on = v >= 128;
          const edge = on && (x === 0 || y === 0 || x === s.w - 1 || y === s.h - 1 || m[i - 1]! < 128 || m[i + 1]! < 128 || m[i - s.w]! < 128 || m[i + s.w]! < 128);
          const o = i * 4;
          if (edge) image.data.set([255, 255, 255, 255], o);
          else image.data.set([70, 140, 255, Math.round(v * 0.3)], o);
        }
      }
      node.getContext("2d")!.putImageData(image, 0, 0);
    };
    draw(s);
    return { update: draw };
  }
</script>

<!-- The selection there is, and the rectangle or lasso being drawn. -->
{#if ed.sel && ed.selBox}
  {@const at = onScreen(ed.selBox)}
  <canvas class="selection" style:left="{at.left}px" style:top="{at.top}px" style:width="{at.width}px" style:height="{at.height}px" use:drawSelection={ed.sel}></canvas>
{/if}
{#if ed.selection && ed.outline && ed.outline.length > 2}
  <svg class="lasso"><polygon points={ed.outline.map(pointOnScreen).join(" ")} /></svg>
{:else if ed.selection}
  {@const at = onScreen(ed.selection)}
  <div class="marquee" style:left="{at.left}px" style:top="{at.top}px" style:width="{at.width}px" style:height="{at.height}px"></div>
{/if}

<style>
  /* As the canvas rule in the app's stylesheet had it, before the canvas was a component of its own. */
  canvas { position: absolute; inset: 0; width: 100%; height: 100%; touch-action: none; cursor: crosshair; user-select: none; -webkit-user-select: none; -webkit-user-drag: none; }
  .selection { position: absolute; pointer-events: none; image-rendering: pixelated; z-index: 1; }
  .lasso { position: absolute; inset: 0; width: 100%; height: 100%; pointer-events: none; }
  .lasso polygon { fill: rgba(91, 157, 255, 0.12); stroke: #fff; stroke-width: 1; stroke-dasharray: 4 3; paint-order: stroke; filter: drop-shadow(0 0 1px #000); }
  .marquee { position: absolute; border: 1px dashed #fff; outline: 1px dashed #000; pointer-events: none; box-sizing: border-box; }
</style>
