# Plan: a more presentable desktop interface

This is a proposal to the owner, written to go with `docs/UI_BRIEF.md`. Nothing in the app has
changed yet. The mock-up is `docs/mockups/ui-redesign.html`: open it in a browser, and add
`#collapsed` to the address to see the right dock hidden. It is static, and the card in it is a
made-up placeholder.

| Now | Proposed |
|---|---|
| ![Now](mockups/before-1300.png) | ![Proposed](mockups/proposed-1300.png) |
| | ![Proposed, dock hidden, Select in hand](mockups/proposed-1300-collapsed.png) |

All three are 1300 × 820. The "now" shot was taken with the Select tool and the magic wand in hand.

## 1. What is wrong now

Found by reading `App.svelte`, `CardPanel.svelte`, `ColorPicker.svelte` and
`TemplateDownloads.svelte` and by screenshotting the window:

1. **The toolbar holds everything.** Nine tool buttons, the font loader, every option of the tool
   in hand, the selection actions, the heal and fill tier menus, Export, Fit, zoom, Undo and Redo
   all share one wrapping flex row (`App.svelte` `<header>`). At 1300 px it wraps onto two rows,
   and onto three with a selection. The row changes height as tools change, so the canvas jumps.
2. **Options that don't belong to the tool in hand still show.** Size, Hardness, Opacity and the
   colour stay visible with Select, Move, Magic eraser and Eyedropper (see the "now" shot).
3. **Buttons have no hierarchy.** Every button is the same grey pill with a text label (`Move`,
   `Magic eraser`, `Erase outside`, `+ Paint`, `Upscale ×4`). Nothing marks the main action, and
   text labels make the button widths uneven, which is why things "don't fit".
4. **Two style sheets that disagree.** `App.svelte` and `CardPanel.svelte` each define their own
   buttons, inputs and headings, with slightly different paddings, fonts and colours. `app.css`
   defines no shared tokens, and the same greys appear as about 15 hex literals.
5. **The right panel mixes three jobs.** The "new layer" buttons, the selected layer's properties
   (opacity, blend, font, name, upscale, clip and lock, effects, then Up, Down, Duplicate and Delete)
   and the history are stacked above and below the list. Opening a layer's properties pushes the
   list down. The panel can't be hidden.
6. **The card panel is one long column.** File, Templates (three rows), Template, Card, the whole
   form, Look, Text shadows, Art and Fill all show at once with flat headings. Library chores
   (Import, Download, Settings, fonts count) sit above the card you are working on.
7. **The status bar shows developer output.** The per-stroke timings and a fixed 170-character hint
   line take the bottom row.
8. **Flat surfaces.** Panels, toolbar and canvas differ only by a shade of grey, with no edges,
   bevels or depth, so the window reads as one grey block.

## 2. The proposed layout

```
┌ top bar: brand · File Edit Select Templates View · document title · undo redo · Export · ⚙ ┐
├ options bar: only the tool in hand  ·······················  [ selection actions, if any ] ┤
├──────────────┬──┬──────────────────────────────────────────┬────────────────────┬──┤
│ Card panel   │ T│                                          │ Layers dock        │ L│
│ ▾ Template   │ o│              canvas                      │ blend · opacity    │ a│
│ ▾ Card       │ o│                                          │ layer list         │ y│
│ ▸ Set&credits│ l│                                          │ + layer · fx · ⧉ 🗑 │ e│
│ ▾ Art & fill │ s│                               [− 62% + Fit]│ ▾ selected layer   │ r│
├──────────────┴──┴──────────────────────────────────────────┴────────────────────┴──┤
└ status: what just happened ·························· hints for the tool in hand ┘
```

- **Top bar (38 px).** Brand mark; menus File (Open, Save, Export PNG, Load fonts), Edit (Undo,
  Redo, Duplicate, Delete), Select (All, Deselect, Invert, Feather), Templates (Import PSDs,
  Download, Show library folder), View (Fit, zoom, Show timings, hide panels); the document's name
  and template in the middle; Undo and Redo as icons; Export PNG; a gear for Settings. The menus
  are our own dropdowns, not the webview's.
- **Options bar (36 px, fixed height).** The tool's icon and name, then only that tool's settings:
  each slider has a typed number box beside it. When there is a selection, a bordered "Selection"
  group sits on the right with Erase inside, Erase outside, Copy to layer and Fill…, then Invert,
  Feather… and Deselect. Fill… and Feather… open small popovers, for the fill tier and the pixel
  count. The bar never wraps; at narrow widths the selection group folds into a "Selection ▾"
  button.
- **Tool rail (46 px), left of the canvas.** Icon buttons in groups: Move and Select; Brush, Mixer,
  Smudge, Eraser and Magic eraser; Heal, Eyedropper and New text. The colour swatch is at the
  bottom. The tool in hand is pressed in, with a brass bar on its left. Titles keep the current
  wording and shortcuts.
- **Card panel (300 px, left).** Collapsible sections with bevelled heads: **Template** (choice,
  a library button, Look, Text shadows), **Card** (search, the row of printings, then the form in
  aligned label/field rows), **Set & credits** (credit lines with Reset, set, rarity, set symbol;
  the folded head shows a summary such as "DOM · Chris Rahn"), **Art & fill**. Open and closed
  sections are remembered. Library chores move to the Templates menu.
- **Layers dock (286 px, right), with an edge tab strip.** A 28 px strip on the window's right edge
  holds vertical tabs, **Layers** and **History**, and a hide button. Clicking the open tab, the
  hide button or pressing Tab hides the dock, and the canvas takes the room. The strip stays, so
  the dock is one click away. In the dock: blend mode and opacity above the list (where Photoshop
  keeps them); the list in a sunken well, with an eye, a kind icon and a name on each row; a footer
  of icon buttons (new text, shape, picture, paint; effects; duplicate; delete); then the selected
  layer's properties as a collapsible section beneath, so the list no longer moves when you select
  something.
- **Canvas.** A darker, quieter checkerboard with an inset shadow at its edges, and a small
  floating zoom control (−, percentage, +, Fit) in the bottom-right corner.
- **Status bar (24 px).** What just happened on the left. On the right, short hints for the tool in
  hand. Stroke timings move behind View → Show timings.

## 3. The look: bevels and a small design system

Everything comes from tokens in `app.css` and a handful of components, so the two big files stop
styling things separately.

**Tokens** (as in the mock-up): five surface greys from `--bg-0` (around the card) to `--bg-4`
(hover); `--well` for sunken fields and lists; `--edge` (#08090b) for the hard outline; `--hi`
and `--lo` for the bevel's light and shade; text in three strengths; one accent. The mock-up uses
**brass** (#d6a24a) to fit the forge name; the current blue would work just as well. Also tokens
for radius (5 px), spacing (4 / 6 / 8 / 10 px) and the font.

**The bevel recipe.** Light from the top left:
- raised (panels, section heads, buttons):
  `border: 1px solid var(--edge); box-shadow: inset 1px 1px 0 var(--hi), inset -1px -1px 0 var(--lo)`,
  with a faint top-to-bottom gradient on buttons and heads;
- sunken (inputs, the layer list, a tool or toggle that is on): the same shadows swapped;
- dividers: a dark line with a 1 px light line beside it, so a seam reads as cut into the surface.

**Components** (new files under `apps/desktop/src/ui/`):

| Component | What it does |
|---|---|
| `Button` | Variants: normal, primary (accent, one per area at most), ghost, danger. Sizes: 26 px, and 22 px for small |
| `IconButton` | Square; a title is required; shows a pressed state |
| `Icon` | Our own stroke icons (24-unit grid, 1.7 stroke) in one file; see question 4 |
| `Field`, `Select`, `TextArea` | Sunken; a brass focus ring; `Select` keeps the native element with our own arrow |
| `Slider` | A range with a number box, units (px, %) and wheel-to-nudge |
| `Section` | A collapsible head with a chevron, title, summary and remembered state |
| `Segmented` | E.g. Rectangle / Lasso / Magic wand |
| `Menu`, `Popover` | Top-bar menus, right-click menu, Fill… and Feather…; shares the outside-click and Escape handling the colour picker already has |
| `Dialog` | Settings and Download templates, restyled with the same heads and buttons |
| `Dock`, `EdgeTabs` | The right dock and its tab strip |

`ColorPicker.svelte` keeps its behaviour and gets the new tokens and a bevelled frame.

## 4. Order of work

Each step is a set of small commits. Each leaves `pnpm typecheck` and `pnpm test` passing. Each
ends with before and after screenshots from `tools/app-check.sh` for the owner to look at before
the next step starts.

0. **Split the two big files, changing nothing.** This is the brief's first task and is still
   undone. Split `App.svelte` into the toolbar with one options component per tool, `Canvas` with
   its overlays, `LayersList`, `LayerProps` and `History`. Split `CardPanel.svelte` into its
   sections. Shared state (doc, active layer, tool, selection, busy) goes in a small rune store,
   `lib/state.svelte.ts`. Screenshots must match the current ones pixel for pixel.
1. **Tokens and components, same layout.** Add the tokens to `app.css` and the `ui/` components.
   Swap every button, field and heading over to them. Remove the per-file style copies. The window
   looks better already and nothing has moved, so this step is easy to review.
2. **Tool rail and options bar.** Move the tools to the rail and give each tool's options their own
   bar. Hide options the tool doesn't use. Move the selection group to the right, with Fill… and
   Feather… popovers. The bar has a fixed height and doesn't wrap. Update the check selectors
   (see section 5).
3. **Right dock with edge tabs.** Layers and History become tabs. Add the hide button and the Tab
   key; whether the dock is open is remembered. Blend and opacity go above the list, the icon
   footer below it, and properties in a section below that. Up and Down leave the properties; they
   stay in the right-click menu, on Ctrl+[ and Ctrl+], and in drag (see question 5).
4. **Card panel sections.** Add Template, Card, Set & credits, and Art & fill, with aligned form
   rows, and move the library chores to the Templates menu. Every `data-field` stays.
5. **Top bar and menus.** File, Edit, Select, Templates and View; the document title; the floating
   zoom control; Load fonts… moves into File.
6. **Dialogs, menus and the status bar.** Restyle Settings, Download templates, the right-click
   menu and the colour picker. Hints follow the tool in hand. Timings go behind View.
7. **Polish.** Focus rings and keyboard order, hover and disabled states, a minimum window width
   (1100 px) with sensible folding below it, and a check at 1300 × 820 and 1920 × 1080 in the real
   window (webkit2gtk draws fonts and form controls differently from Chromium).

Nothing here needs the engine or the native side. If it does after all, it goes in the brief's
"Requests for the engine side" list.

## 5. What must not break

Everything under "What must keep working" in `docs/UI_BRIEF.md`. In particular:

- `data-field` on the card inputs; `li[data-layer]`, `data-kind` and `.twisty` on layer rows;
  `.outline .handle`; `.upscale button`; the demo hook and all its keys.
- **Changed selectors:** the tools leave `<header>`, so `header button[title^=Mixer]` becomes
  `.rail button[title^=Mixer]`. The `demoReorder` row query `aside ul li[data-layer]` becomes
  `.dock li[data-layer]`. Update `UI_BRIEF.md`, `CLAUDE.md` and the demo code in the same commit.
- When the dock is hidden, the demo keys that need it (`reorder`, `dragCheck`) open it first.
- No browser behaviour: the new menus and popovers close on an outside click and on Escape, are
  never native `<dialog>` or `<input type=color>`, and `dragstart` stays cancelled.
- A Decisions log line for every behaviour that changes: the Tab key, Up and Down leaving the
  properties, timings behind View, and library chores moving to the Templates menu.

## 6. Questions for the owner

1. **Accent colour:** brass, as in the mock-up, or keep the current blue?
2. **Hiding panels:** Photoshop's Tab hides *all* panels and Shift+Tab only the right ones.
   Proposed: the edge tab and Shift+Tab hide the layers dock; Tab hides both side panels. Or should
   Tab hide only the layers dock?
3. **Menus in the top bar** (File, Edit, …) or plain buttons (Open, Save, Import…)? Menus scale
   better and the mock-up uses them.
4. **Icons:** draw our own (as in the mock-up, about 25 icons) or use Lucide (ISC licence, an npm
   package)? Own icons keep the app free of new dependencies.
5. **Up and Down buttons:** fine to drop them from the properties, since they stay in the
   right-click menu, on the shortcuts and in drag?
6. **Font:** keep the system font, or bundle Inter (SIL Open Font Licence, so it can be committed
   under rule 7) so the app looks the same on every Linux desktop?
7. **Stroke timings** in the status bar: hide them behind View → Show timings by default?
