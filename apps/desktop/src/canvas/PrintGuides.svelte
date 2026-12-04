<script lang="ts">
  import { dpr, ed } from "../state/editor.svelte";
  import { guidesFor } from "../lib/guides";

  // Where the card is cut (a solid line with its rounded corners), and the area an eighth of an
  // inch inside it that text and symbols should stay in (dashed). View › Print guides, or G.
  const g = $derived(ed.doc ? guidesFor(ed.doc.width, ed.doc.height) : null);
  const at = (x: number, y: number) => [((x - ed.view.x) * ed.view.scale) / dpr(), ((y - ed.view.y) * ed.view.scale) / dpr()];
  const k = $derived(ed.view.scale / dpr());
</script>

{#if g}
  {@const [cx, cy] = at(g.cut.x, g.cut.y)}
  {@const [sx, sy] = at(g.safe.x, g.safe.y)}
  <svg class="guides" aria-hidden="true">
    <rect class="cut" x={cx} y={cy} width={g.cut.width * k} height={g.cut.height * k} rx={g.cut.radius * k} />
    <rect class="safe" x={sx} y={sy} width={g.safe.width * k} height={g.safe.height * k} />
  </svg>
{/if}

<style>
  .guides { position: absolute; inset: 0; width: 100%; height: 100%; pointer-events: none; z-index: 1; overflow: visible; }
  rect { fill: none; vector-effect: non-scaling-stroke; }
  .cut { stroke: #ff3fa4; stroke-width: 1.5; }
  .safe { stroke: #3fd2ff; stroke-width: 1; stroke-dasharray: 6 4; }
</style>
