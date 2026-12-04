<script lang="ts">
  import { dpr, ed } from "../state/editor.svelte";
  import { dragBox } from "../lib/shapes";

  // The shape or gradient being dragged out: its outline, or the line the gradient runs along.
  const d = $derived(ed.drawing!);
  const at = (p: { x: number; y: number }) => [((p.x - ed.view.x) * ed.view.scale) / dpr(), ((p.y - ed.view.y) * ed.view.scale) / dpr()] as const;
  const box = $derived(dragBox(d.from, d.to, !!d.square));
  const [x0, y0] = $derived(at({ x: box.x, y: box.y }));
  const k = $derived(ed.view.scale / dpr());
  const [ax, ay] = $derived(at(d.from));
  const [bx, by] = $derived(at(d.to));
</script>

<svg class="drawing" aria-hidden="true">
  {#if ed.tool === "shape"}
    {#if ed.shapeKind === "ellipse"}
      <ellipse cx={x0 + (box.width * k) / 2} cy={y0 + (box.height * k) / 2} rx={(box.width * k) / 2} ry={(box.height * k) / 2} />
    {:else}
      <rect x={x0} y={y0} width={box.width * k} height={box.height * k} rx={Math.min(ed.corner, box.width / 2, box.height / 2) * k} />
    {/if}
  {:else}
    <line x1={ax} y1={ay} x2={bx} y2={by} />
    <circle cx={ax} cy={ay} r="4" />
    <circle class="end" cx={bx} cy={by} r="4" />
  {/if}
</svg>

<style>
  .drawing { position: absolute; inset: 0; width: 100%; height: 100%; pointer-events: none; z-index: 2; overflow: visible; }
  rect, ellipse, line, circle { fill: none; stroke: #fff; stroke-width: 1.5; mix-blend-mode: difference; }
  rect, ellipse { stroke-dasharray: 5 4; }
  .end { fill: #fff; }
</style>
