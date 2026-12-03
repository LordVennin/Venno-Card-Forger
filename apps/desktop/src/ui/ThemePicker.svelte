<script lang="ts">
  import { theme, THEMES } from "../state/theme.svelte";
</script>

<!-- The colour themes: each changes only the accent colour. -->
<div class="themes" role="radiogroup" aria-label="Colour theme">
  {#each THEMES as t (t.id)}
    <button class:on={theme.current === t.id} role="radio" aria-checked={theme.current === t.id} onclick={() => theme.choose(t.id)}>
      <span class="dot" style:background={t.color}></span>{t.name}
    </button>
  {/each}
</div>

<style>
  .themes { display: grid; grid-template-columns: repeat(3, 1fr); gap: 8px; }
  button { display: flex; align-items: center; gap: 9px; height: 34px; padding: 0 10px; }
  button.on { background: var(--grad-pressed); box-shadow: var(--bevel-in), 0 0 0 1px var(--accent); }
  .dot { width: 14px; height: 14px; border-radius: 50%; border: 1px solid var(--border); box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.35); flex: none; }
</style>
