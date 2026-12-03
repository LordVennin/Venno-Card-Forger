/**
 * The colour theme, chosen in Settings and remembered between runs (in the webview's local
 * storage). A theme changes only the accent colour (`ui/theme.css`).
 */
export const THEMES = [
  { id: "brass", name: "Brass", color: "#d6a24a" },
  { id: "sapphire", name: "Sapphire", color: "#4f86e0" },
  { id: "emerald", name: "Emerald", color: "#3fae74" },
  { id: "ruby", name: "Ruby", color: "#d2544a" },
  { id: "amethyst", name: "Amethyst", color: "#9a6ad6" },
  { id: "silver", name: "Silver", color: "#a9b0bc" },
] as const;
export type ThemeId = (typeof THEMES)[number]["id"];

const KEY = "cardsmith.theme";

function saved(): ThemeId {
  try {
    const id = localStorage.getItem(KEY);
    return THEMES.some((t) => t.id === id) ? (id as ThemeId) : "brass";
  } catch {
    return "brass";
  }
}

class Theme {
  current = $state<ThemeId>(saved());

  /** Put the theme on the page (brass, the default, needs nothing). */
  apply() {
    if (this.current === "brass") delete document.documentElement.dataset.theme;
    else document.documentElement.dataset.theme = this.current;
  }

  choose(id: ThemeId) {
    this.current = id;
    this.apply();
    try {
      localStorage.setItem(KEY, id);
    } catch {
      // The theme holds until the app closes.
    }
  }
}

export const theme = new Theme();
