<script lang="ts" module>
  /**
   * The app's own icons, drawn on a 24-unit grid with one stroke. Used only where words do not
   * fit (the tool column); everywhere else the app uses words.
   */
  const PATHS = {
    move: "M12 3v18M3 12h18M12 3l-3 3M12 3l3 3M12 21l-3-3M12 21l3-3M3 12l3-3M3 12l3 3M21 12l-3-3M21 12l-3 3",
    select: "M4 7V4h3M10 4h4M17 4h3v3M20 10v4M20 17v3h-3M14 20h-4M7 20H4v-3M4 14v-4",
    brush: "M19 3l-8.5 8.5M14 4l6 6M9.5 12.5c-2 0-3.5 1.5-3.5 3.5 0 1.5-1 3-3 3 1.5 1.5 3.5 2 5.5 2 3 0 4.5-2 4.5-4.5 0-2-1.5-4-3.5-4z",
    mixer: "M18 3l-7 7M13 6l5 5M8.5 11c-2 0-3.5 1.5-3.5 3.5 0 1.3-.8 2.5-2.5 2.5 1.2 1.2 3 1.7 4.8 1.7 2.6 0 3.9-1.8 3.9-3.9 0-2-1-3.8-2.7-3.8zM19 15s-2 2.3-2 3.5a2 2 0 0 0 4 0c0-1.2-2-3.5-2-3.5z",
    smudge: "M3 17c3-1 5-4 8-4s4 3 7 3 3-1 3-1M9 13V6a1.5 1.5 0 0 1 3 0v6M12 11V4.5a1.5 1.5 0 0 1 3 0V12",
    eraser: "M7 21h13M4.5 15.5l9-9a2 2 0 0 1 2.8 0l2.2 2.2a2 2 0 0 1 0 2.8L11 19H8l-3.5-3.5zM9 11l5 5",
    magic: "M4 20L15 9M13 7l4 4M18 3v3M16.5 4.5h3M20 9v2M19 10h2M10 3v2M9 4h2",
    heal: "M4.5 13.5l9-9a3.5 3.5 0 0 1 5 5l-9 9a3.5 3.5 0 0 1-5-5zM9 9l6 6M11 12h.01M13 10h.01M12 14h.01M14 12h.01",
    pick: "M14.5 5.5l4 4M17 3.5a2.1 2.1 0 0 1 3 3l-2.5 2.5-3-3zM15 8L5.5 17.5 5 20l2.5-.5L17 10",
    text: "M5 6V4h14v2M12 4v16M9 20h6",
    shape: "M3 9h9v12H3zM17 14a4 4 0 1 0 0-8 4 4 0 0 0 0 8z",
    tone: "M12 3s-6 7-6 11.5a6 6 0 0 0 12 0C18 10 12 3 12 3zM12 20.5a6 6 0 0 0 6-6",
    gradient: "M4 4h16v16H4zM8 4v16M11.5 4v16M14.5 4v16M17 4v16M19 4v16",
    fxarea: "M4 4h11v11H4zM15 8h3v10H8v-3M18 11h2v9H11v-2M17 21l4-4",
  } as const;
  export type IconName = keyof typeof PATHS;
</script>

<script lang="ts">
  let { name, size = 18 }: { name: IconName; size?: number } = $props();
</script>

<svg width={size} height={size} viewBox="0 0 24 24" aria-hidden="true"><path d={PATHS[name]} /></svg>

<style>
  svg { fill: none; stroke: currentColor; stroke-width: 1.7; stroke-linecap: round; stroke-linejoin: round; flex: none; display: block; }
</style>
