<script lang="ts">
  import { dpr, ed } from "../state/editor.svelte";
  import { pointOnScreen } from "../state/view";
</script>

<!-- The path being healed, and the brush's outline under the pointer. -->
{#if ed.healing && ed.healing.points.length}
  <svg class="heal-path" aria-hidden="true">
    <polyline points={ed.healing.points.map(pointOnScreen).join(" ")} stroke-width={Math.max(2, (ed.size * ed.view.scale) / dpr())} />
  </svg>
{/if}
{#if ed.cursor && (ed.tool === "paint" || ed.tool === "heal")}
  <div class="brush" style:left="{ed.cursor.x}px" style:top="{ed.cursor.y}px" style:width="{ed.cursorSize}px" style:height="{ed.cursorSize}px"></div>
{/if}

<style>
  .heal-path { position: absolute; inset: 0; width: 100%; height: 100%; pointer-events: none; z-index: 2; }
  .heal-path polyline { fill: none; stroke: rgba(255, 70, 70, 0.45); stroke-linecap: round; stroke-linejoin: round; }
  .brush {
    position: absolute;
    border: 1px solid #fff;
    outline: 1px solid #000;
    border-radius: 50%;
    transform: translate(-50%, -50%);
    pointer-events: none;
  }
</style>
