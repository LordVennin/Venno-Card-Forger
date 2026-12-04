/**
 * How the panels are laid out, remembered between runs (in the webview's local storage, as the
 * color picker's recent colors are): whether the layers panel is open, and the tabbed area under
 * the layers (which tab, how tall, folded down to its tabs or not), and which sections of the card
 * panel are folded.
 */
const KEY = "cardsmith.panels";

type Saved = { layersOpen: boolean; tab: "properties" | "history" | "timings"; lowerHeight: number; lowerFolded: boolean; folded: Record<string, boolean>; guides: boolean; cardOpen: boolean };
const DEFAULTS: Saved = { layersOpen: true, tab: "properties", lowerHeight: 260, lowerFolded: false, folded: {}, guides: false, cardOpen: true };

function load(): Saved {
  try {
    return { ...DEFAULTS, ...(JSON.parse(localStorage.getItem(KEY) ?? "{}") as Partial<Saved>) };
  } catch {
    return DEFAULTS;
  }
}

class Panels {
  layersOpen = $state(DEFAULTS.layersOpen);
  tab = $state<Saved["tab"]>(DEFAULTS.tab);
  /** The tabbed area's height in CSS pixels, when it is not folded. */
  lowerHeight = $state(DEFAULTS.lowerHeight);
  lowerFolded = $state(DEFAULTS.lowerFolded);
  /** The card panel's sections that are folded, by id. */
  folded = $state<Record<string, boolean>>({});
  /** Print guides over the card: where it is cut, and the area kept clear of the cut. */
  guides = $state(DEFAULTS.guides);
  /** The card panel on the left (the card search and the set), shown. */
  cardOpen = $state(DEFAULTS.cardOpen);

  constructor() {
    const saved = load();
    this.layersOpen = saved.layersOpen;
    this.tab = saved.tab;
    this.lowerHeight = saved.lowerHeight;
    this.lowerFolded = saved.lowerFolded;
    this.folded = saved.folded;
    this.guides = saved.guides;
    this.cardOpen = saved.cardOpen;
  }

  save() {
    try {
      localStorage.setItem(KEY, JSON.stringify({ layersOpen: this.layersOpen, tab: this.tab, lowerHeight: this.lowerHeight, lowerFolded: this.lowerFolded, folded: $state.snapshot(this.folded), guides: this.guides, cardOpen: this.cardOpen }));
    } catch {
      // Nothing is lost but the layout.
    }
  }

  /** Fold or open a section of the card panel. */
  fold(id: string, folded: boolean) {
    this.folded[id] = folded;
    this.save();
  }

  /** Hide or show the layers panel (its folder tab, and L). */
  toggleLayers() {
    this.layersOpen = !this.layersOpen;
    this.save();
  }

  /** Hide or show the card panel (its folder tab, and C). */
  toggleCard() {
    this.cardOpen = !this.cardOpen;
    this.save();
  }

  toggleGuides() {
    this.guides = !this.guides;
    this.save();
  }

  /** Open a tab under the layers; the open tab again folds the area down to its tabs, or opens it. */
  openTab(tab: Saved["tab"]) {
    if (this.tab === tab) this.lowerFolded = !this.lowerFolded;
    else [this.tab, this.lowerFolded] = [tab, false];
    this.save();
  }
}

export const panels = new Panels();
