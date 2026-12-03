# Plan: a more presentable desktop interface

This plan goes with `docs/UI_BRIEF.md`. The owner answered its questions on 2026-12-03, and the
plan below follows those answers (see section 6). Nothing in the app has changed yet. The mock-up
is `docs/mockups/ui-redesign.html`: open it in a browser, and add `#collapsed` (the layers hidden
behind their tab, with a selection) or `#settings` (the Settings dialog with the colour themes) to
the address. It is static, and the card in it is a made-up placeholder.

| Now | Proposed |
|---|---|
| ![Now](mockups/before-1300.png) | ![Proposed](mockups/proposed-1300.png) |
| | ![Proposed, layers hidden, Select in hand](mockups/proposed-1300-collapsed.png) |
| | ![Proposed, Settings with the colour themes, Timings tab open](mockups/proposed-1300-settings.png) |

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
┌ top bar: brand · File Edit Select Templates View · document title · Undo Redo · Settings ┐
├ options bar: only the tool in hand  ······························  [ selection actions, if any ] ┤
├──────────────┬──┬────────────────────────────────────────────╮┬──────────────────────────────┤
│ Card panel   │ T│                                         L  ││ blend · opacity              │
│ ▾ Template   │ o│              canvas                     a  ││ layer list                   │
│ ▾ Card       │ o│                                         y  ││ New ▾ · Duplicate · Delete   │
│ ▸ Set&credits│ l│                                         e  ││ ═══ (drag to resize) ═══     │
│ ▾ Art & fill │ s│                              [− 62% + Fit]  ╯│ Properties │History│Timings ▾│
├──────────────┴──┴─────────────────────────────────────────────┴──────────────────────────────┤
└ status: what just happened ·································· hints for the tool in hand ┘
```

- **Top bar (38 px).** Brand mark; menus File (Open, Save, Export PNG, Load fonts), Edit (Undo,
  Redo, Duplicate, Delete), Select (All, Deselect, Invert, Feather), Templates (Import PSDs,
  Download, Show library folder), View (Fit, zoom, show or hide the layers); the document's name
  and template in the middle; then Undo, Redo and Settings as plain words (Export PNG… sits with
  Open… and Save…, by the owner's choice of 2026-12-03, and in the File menu). The menus
  are our own dropdowns, not the webview's, and look like plain words until opened.
- **Options bar (36 px, fixed height).** The tool's icon and name, then only that tool's settings:
  each slider has a typed number box beside it. When there is a selection, a bordered "Selection"
  group sits on the right with Erase inside, Erase outside, Copy to layer and Fill…, then Invert,
  Feather… and Deselect. Fill… and Feather… open small popovers, for the fill tier and the pixel
  count. The bar never wraps; at narrow widths the selection group folds into a "Selection ▾"
  button.
- **Tool rail (46 px), left of the canvas.** Icon buttons in groups: Move and Select; Brush, Mixer,
  Smudge, Eraser and Magic eraser; Heal, Eyedropper and New text. The colour swatch is at the
  bottom. The tool in hand is pressed in, with an accent bar on its left. Titles keep the current
  wording and shortcuts, and a tooltip names the tool. This is one of the few places icons are
  used, because words don't fit in a rail (see section 3).
- **Card panel (300 px, left).** Collapsible sections with bevelled heads: **Template** (choice,
  a Library… button, Look, Text shadows), **Card** (search, the row of printings, then the form in
  aligned label/field rows), **Set & credits** (credit lines with Reset, set, rarity, set symbol;
  the folded head shows a summary such as "DOM · Chris Rahn"), **Art & fill**. Open and closed
  sections are remembered. Library chores move to the Templates menu.
- **Layers panel (286 px, right), with a folder tab.** A tab like a folder's sticks out from the
  panel's left edge into the canvas, labelled "Layers" with its key, **L**. Clicking it, or pressing
  L, hides the panel, and the canvas takes the room. The tab then sits on the window's right edge,
  so the panel is one click away. L does nothing while a text box has the cursor, and whether the
  panel is open is remembered. In the panel:
  - blend mode and opacity above the list (where Photoshop keeps them);
  - the list in a sunken well: an eye, a fold triangle for groups, the name, and the kind in small
    text;
  - below the list, **New ▾** (text, shape, picture, paint), **Duplicate** and **Delete**. The old
    Up and Down buttons are gone; dragging, Ctrl+[ and Ctrl+], and the right-click menu still
    reorder;
  - under that, a tabbed area of its own: **Properties** (the selected layer), **History** and
    **Timings** (the per-stroke and drag timings that now crowd the status bar, as median and worst
    with small bars). It can be shrunk: drag the grip above it to make it taller or shorter, or
    click ▾ to fold it down to just its tabs. Its height and open tab are remembered. The list above
    no longer moves when you select something.
- **Canvas.** A darker, quieter checkerboard with an inset shadow at its edges, and a small
  floating zoom control (−, percentage, +, Fit) in the bottom-right corner.
- **Status bar (24 px).** What just happened on the left. On the right, short hints for the tool in
  hand. Stroke timings move to the Timings tab.
- **Settings dialog.** Gains a **Colour theme** choice above the template library and fonts:
  Brass (the default), Sapphire, Emerald, Ruby, Amethyst and Silver. A theme changes only the
  accent colour, so every theme keeps the same contrast. It is saved in the webview's local storage
  (as the colour picker's recent colours are), which keeps it on the interface side: the native
  settings file belongs to `src-tauri`.

## 3. The look: bevels and a small design system

Everything comes from tokens in `app.css` and a handful of components, so the two big files stop
styling things separately.

**Tokens** (as in the mock-up): five surface greys from `--bg-0` (around the card) to `--bg-4`
(hover); `--well` for sunken fields and lists; `--edge` (#08090b) for the hard outline; `--hi`
and `--lo` for the bevel's light and shade; text in three strengths; the accent (`--accent`,
`--accent-hi`, `--accent-ink`, `--accent-soft`), which the colour theme sets
(`<html data-theme="…">`). Also tokens for radius (5 px), spacing (4 / 6 / 8 / 10 px) and the
font.

**Font.** Inter, bundled through the `@fontsource-variable/inter` npm package (SIL Open Font
Licence, allowed under rule 7). It is imported in `main.ts`, so no font file is committed and the
app looks the same on every Linux desktop.

**Icons, sparingly.** Icons are our own, drawn on one 24-unit grid with one stroke width, in a
single `Icon.svelte`; no icon package. They are used only where words don't fit: the tool rail,
the eye on a layer row, and the fold chevrons. Everywhere else, buttons are words.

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
| `IconButton` | Square; a title is required; shows a pressed state; used in the tool rail only |
| `Icon` | Our own stroke icons (24-unit grid, 1.7 stroke) in one file: the tools, the eye, a chevron |
| `Field`, `Select`, `TextArea` | Sunken; a focus ring in the accent colour; `Select` keeps the native element with our own arrow |
| `Slider` | A range with a number box, units (px, %) and wheel-to-nudge |
| `Section` | A collapsible head with a chevron, title, summary and remembered state |
| `Segmented` | E.g. Rectangle / Lasso / Magic wand |
| `Menu`, `Popover` | Top-bar menus, right-click menu, Fill… and Feather…; shares the outside-click and Escape handling the colour picker already has |
| `Dialog` | Settings and Download templates, restyled with the same heads and buttons |
| `Dock`, `FolderTab` | The layers panel and the folder tab that hides and shows it (L) |
| `Tabs` | Tabs on a shrinkable area with a resize grip: Properties, History, Timings |
| `ThemePicker` | The colour themes in Settings; sets `data-theme` and remembers the choice |

`ColorPicker.svelte` keeps its behaviour and gets the new tokens and a bevelled frame.

## 4. Order of work

Each step is a set of small commits. Each leaves `pnpm typecheck` and `pnpm test` passing. Each
ends with before and after screenshots from `tools/app-check.sh` for the owner to look at before
the next step starts.

0. **Split the two big files, changing nothing.** Done 2026-12-03 (see the Decisions log).
   `App.svelte` became the toolbar with one options component per tool, the canvas with its
   overlays, the layers list, the layer's properties, history and the status bar. `CardPanel.svelte`
   became its sections. Shared state is in `state/` (`ed` for the editor, `card` for the card
   panel).
The owner chose (2026-12-03) to settle the shape first and the look last, with the shared building
blocks put in before the new layout so each new piece is built once.

1. **Building blocks, looking as before.** Done 2026-12-03. The colours, sizes and font by name
   (`ui/theme.css`); the shared styles of buttons, text boxes, dropdowns, labels, headings and a
   few layout helpers (`ui/base.css`); `Slider`, `Dialog`, `Menu` and `MenuItem` in `ui/`. Every
   component takes its look from them; the per-file copies are gone. Section and Tabs are made in
   the steps that first use them, so they are shaped by real use.
2. **Tool rail and options bar.** Done 2026-12-03. Move the tools to the rail and give each tool's options their own
   bar. Hide options the tool doesn't use. Move the selection group to the right, with Fill… and
   Feather… popovers. The bar has a fixed height and doesn't wrap. Update the check selectors
   (see section 5).
3. **Layers panel with its folder tab.** Done 2026-12-03. Add the folder tab and the L key, and remember whether the
   panel is open. Blend and opacity go above the list. New ▾, Duplicate and Delete go below it; the
   Up and Down buttons go. Under those, the shrinkable Properties, History and Timings tabs, with
   the timings moved out of the status bar.
4. **Card panel sections.** Done 2026-12-03 (the library chores sit behind `Library…` beside the template until the Templates menu comes in step 5). Add Template, Card, Set & credits, and Art & fill, with aligned form
   rows, and move the library chores to the Templates menu. Every `data-field` stays.
5. **Top bar and menus.** Done 2026-12-03 (Open, Save and Export PNG are only in the File menu, by the owner's choice). File, Edit, Select, Templates and View; the document title; Undo, Redo,
   Settings as words (Export PNG… stays beside Open… and Save…, and is in the File menu); the floating zoom control; Load fonts… moves into File.
   Hints in the status bar follow the tool in hand.
6. **The look.** Done 2026-12-03. The bevels, the brass accent and the colour themes with their choice in Settings,
   Inter, the sliders' number boxes, and the dialogs, menus and colour picker restyled. Mostly a
   change to `ui/theme.css` and `ui/base.css`.
7. **Polish.** Focus rings and keyboard order, hover and disabled states, a minimum window width
   (1100 px) with sensible folding below it, and a check at 1300 × 820 and 1920 × 1080 in the real
   window (webkit2gtk draws fonts and form controls differently from Chromium).

Nothing here needs the engine or the native side. If it does after all, it goes in the brief's
"Requests for the engine side" list.

## 5. What must not break

Everything under "What must keep working" in `docs/UI_BRIEF.md`. In particular:

- `data-field` on the card inputs; `li[data-layer]`, `data-kind` and `.twisty` on layer rows;
  `.outline .handle`; `.upscale button`; the demo hook and all its keys.
- **Changed selectors:** the tools left `<header>` (step 2), so `header button[title^=Mixer]` became
  `.rail button[title^=Mixer]`. The `demoReorder` row query `aside ul li[data-layer]` becomes
  `.dock li[data-layer]`. Update `UI_BRIEF.md`, `CLAUDE.md` and the demo code in the same commit.
- When the layers panel is hidden, the demo keys that need it (`reorder`, `dragCheck`) open it
  first.
- `.upscale button` lives in the Properties tab, so anything that clicks it opens that tab first.
- No browser behaviour: the new menus and popovers close on an outside click and on Escape, are
  never native `<dialog>` or `<input type=color>`, and `dragstart` stays cancelled.
- A Decisions log line for every behaviour that changes: the folder tab and L, Up and Down removed,
  timings moved to their own tab, colour themes, Inter, and library chores moving to the Templates
  menu.

## 6. The owner's answers (2026-12-03)

1. **Accent colour:** no single choice. Settings gets a colour theme option instead; Brass is the
   default.
2. **Hiding the layers:** a clickable tab like a folder tab on the layers panel, plus **L** to hide
   and show it.
3. **Top bar:** plain menus (File, Edit, Select, Templates, View) rather than a row of buttons.
4. **Icons:** our own or none, since icons can look tacky. Decision: our own, only in the tool rail,
   on the layer row's eye and on chevrons; words everywhere else.
5. **Up and Down buttons:** drop them (left over from early development).
6. **Font:** bundle Inter.
7. **Timings:** in their own tab at the bottom right, under the layers, in an area that can be
   shrunk.
