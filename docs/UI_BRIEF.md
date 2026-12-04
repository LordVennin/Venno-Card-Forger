# Brief: the desktop app's interface

This brief is for an agent working only on the desktop app's interface, while other
work goes on in the engine and the core. The owner wants the app to be quicker and
clearer to use, not a copy of Photoshop. The features are there; what needs work is
how they are laid out and reached.

## Before anything else

1. Read `CLAUDE.md`: the project's rules and its map of where things are.
2. Read the **Decisions log** at the end of `docs/SPEC.md`, at least from 2026-11-25
   on. Nearly every interface behaviour there was asked for by the owner, and the log
   says why. Don't undo one without asking them.
3. Clone Proxyshop if `reference/Proxyshop` is missing, as `CLAUDE.md` says. You will
   rarely need it for interface work.

## Branch and coordination

- Work on a branch of your own, started from `ccr-74b0497e-i5de3y`, and push there.
  Don't push to `ccr-74b0497e-i5de3y` itself.
- The other work keeps out of `apps/desktop/src` while you work, so you have the
  interface files to yourself. You in turn keep out of `crates/`, `packages/`,
  `apps/desktop/src-tauri/` and `tests/`.
- If the interface needs something the core or the native side does not offer yet,
  don't add it yourself: write it down (what, and why) in a list at the bottom of this
  file, and tell the owner. It will be added on the engine side.
- Commit small. Every commit leaves `pnpm typecheck` and `pnpm test` passing.

## What is yours

Everything in `apps/desktop/src`:

| Where | What it is |
|---|---|
| `App.svelte` | Lays out the pieces, and listens for keys on the window |
| `state/` | Shared state and what is done with it: `editor.svelte.ts` (`ed`), `document.ts`, `view.ts`, `input.ts`, `keys.ts`, `selecting.ts`, `pictures.ts`, `demo.ts`; the card panel's `card.svelte.ts` (`card`) and `card-panel.svelte.ts` |
| `toolbar/` | The top bar (`Toolbar`, with `MenuBar`: File, Edit, Select, Templates, View), the tool column (`ToolRail`), the options bar (`OptionsBar`) with one component for each tool's options, and the selection's actions (`SelectionActions`) |
| `canvas/` | The canvas and its overlays: move handles, selection, the text box, the healing path and brush outline, the empty state, the zoom control |
| `layers/` | The layers panel: blend and opacity, the list (folding groups, dragging rows), New ▾ / Duplicate / Delete, the Properties / History / Timings tabs under it, the folder tab that hides it (and L; `ui/FolderTab.svelte`, which the card panel uses too, with C), the right-click menu |
| `card/` | The card panel: the Template, Card, Set & credits and Art & fill sections, which fold; the Settings dialog and the template download dialog |
| `ui/` | The shared look: `theme.css` (every colour and size by name, the bevel, the accent the colour theme sets), `base.css` (buttons, text boxes, dropdowns, labels, headings), and `Slider`, `Dialog`, `Menu`, `MenuItem`, `Popover`, `Tabs`, `Section`, `Icon`, `ColorPicker` |
| `StatusBar.svelte` | The status bar |
| `lib/*.ts` | Bridges to the core and the native side, and helpers. Use them; don't change what they export without asking (see below) |

The TypeScript bridges (`lib/core.ts`, `lib/remote.ts`, `lib/native.ts`) mirror the
WebAssembly core and the Tauri commands. You may add small interface-only helpers to
`lib/`, but don't change a bridge method's signature, since the other side matches it.

## First task: split the two big files, changing nothing (done 2026-12-03)

`App.svelte` was too big to work in safely. Before any redesign, split it (and
`CardPanel.svelte`) into components, with **no change** to how anything looks or
behaves. Suggested pieces, but use your judgement:

- the toolbar, with one options component per tool (brush, eraser, mixer, smudge, heal,
  select, magic eraser);
- the canvas, with its overlays (move handles, selection, brush cursor, heal path, text
  editing box, empty state);
- the layers list, the selected layer's properties, history;
- the card panel's sections (file, templates, card search, card form, credit lines, art
  and fill);
- shared state (the open document, the active layer, the tool, the selection) in a
  small store module, instead of being passed down through many props.

Done when: the app looks and behaves exactly as before (compare screenshots, and run
every check under "Checking your work"); `App.svelte` is a short file that lays out the
pieces; `CLAUDE.md`'s "Where things are" names the new files.

## Then: what the owner has found awkward

From the owner's feedback so far:

- **The toolbar is crowded.** At 1300 px wide it takes three rows, and every tool's
  settings sit in it at once. A column of tools on the left of the canvas, with an
  options bar showing only the tool in hand's settings, would follow what they know
  from Photoshop.
- **Panels grew one feature at a time.** The card form is long, the selected layer's
  properties are a mixed bag, and the picture actions (upscale) sit among them.
  Group, collapse or tab them so the common things are near at hand.
- **Dragging layers quickly** mattered to them: groups fold now (keep that), and the
  list should stay quick to scan.
- **No browser behaviour.** The window must never act like a web page: no dragging
  pictures out, no selecting text across the canvas, no browser colour dialogs.

Propose a layout to the owner before building it: a screenshot of a quick mock-up, or a
short description. Then build it in steps they can look at.

## What must keep working

Each of these was asked for and decided with the owner (see the Decisions log):

- **Tools:** Move, with corner handles to scale and a handle to turn, snapping, and
  arrow-key nudges. Brush, Eraser (with Restore), Mixer (Ctrl+click loads it from the
  card), Smudge, Magic eraser, Eyedropper, Heal, Select (rectangle, lasso, magic wand;
  Shift adds, Ctrl takes away). Space+drag pans, as do the middle and right buttons. The
  same keyboard shortcuts: V, B, E, X, R, W, I, J, M, `[` and `]`, Ctrl+Z, Ctrl+J, Ctrl+D,
  Ctrl+Shift+I, Delete, Escape.
- **No gesture may need Alt.** Many Linux desktops take Alt+click and Alt+drag to move
  the window, so the app never sees them. Alt may stay as a second way where Photoshop
  uses it, but each gesture has a Ctrl or Space way too.
- **Selection actions:** erase inside or outside, fill, copy to a layer, invert,
  feather, deselect.
- **Colours** are always chosen with `ColorPicker.svelte` (square, hue bar, hex box,
  recent colours, the brush's Pick button), never the webview's `<input type="color">`.
- **Layers list:** groups start folded, triangles open them (Ctrl: everything inside),
  selecting a layer opens its groups, rows drag with pointer events (resting on a group
  opens it), right-click menu, visibility ticks, history list.
- **Card text is typed on the card** (2026-12-04): name, type, P/T, rules, flavor, cost and
  credit lines; the full form is a dialog (File › Card text…). Cards are started from File ›
  Create a proxy… (name, set, template) and Custom card…; the left pane is there only while a
  card is open, with its template, search, art and fill, and set. Inside the dialog:
- **Card form:** power and toughness in one box; each credit line (collector, set and
  artist, the classic frame's Illus. line) edited whole with a Reset; no set code box;
  double-clicking a card's text on the canvas goes to its box in the form.
- **Picture layers** show their size and how much they are enlarged, with Upscale ×4
  (Fast or Best, progress, Stop).
- **Empty state:** with nothing open, the canvas says how to begin.

## Rules that matter for the interface

- **The core runs in a worker.** Every `RemoteCore` method answers with a promise, and
  each answer brings the part of the picture it changed. Never call the core
  synchronously from a component.
- **Every change to the document goes through the core** (`core.execute`, strokes,
  the card workbench), so undo covers it. Never change `doc` in the window directly.
- **Pixels don't cross Tauri's IPC.** Only commands and files do. Frames go from the
  core to the canvas directly.
- **The window is not a browser.** Tauri's own drag and drop is off
  (`dragDropEnabled`), so list reordering uses plain pointer events. `dragstart` is
  cancelled everywhere. `setPointerCapture` is called through the `capture` helper,
  because it throws for a pointer the webview no longer knows. Check behaviour in the
  real window, not only in a browser.
- **Things the checks find by selector or attribute.** Keep these, or change the checks
  with them:
  - `data-field` on the card form's inputs (in the card text dialog, which a `focus` opens): `name`, `mana_cost`, `type_line`,
    `oracle_text`, `pt`, and `line:<role>` on the credit lines. The canvas's
    double-click and the demo's `focus` use them.
  - `li[data-layer]` and `data-kind` on layer rows, and `.twisty` on group rows.
  - `.outline .handle` for the move handles (the `dragCheck` demo uses the fourth).
  - `.upscale button` (in the Properties tab under the layers; open it first if another tab is open: `[role=tab]` with the text Properties).
  - Tool buttons are in the tool column and are found by their titles in some checks,
    e.g. `.rail button[title^=Smudge]` and `.rail button[title^=Mixer]` (they show icons,
    not words). The select tool's ways are `.modes button` (Rectangle, Lasso, Magic wand);
    the selection's actions are in `.options` (Fill… and Feather… open pop-ups, and the
    group folds into `Selection ▾` when the row is full). If these move, update the
    selectors in this brief and in `CLAUDE.md` with them.
  - The demo hook (`demo()` in `state/card-panel.svelte.ts`) and the editor's side of it
    in `state/demo.ts`. It is how anyone checks the window without a display. Keep every key
    working: `template`, `card`, `art`, `tier`, `export`, `save`,
    `fillSelection`, `reorder`, `open`, `rename`, `import`, `download`, `settings`,
    `dragCheck`, `focus`, `click`, `heal`, `select`. They are described in `CLAUDE.md`.

## Checking your work

```
pnpm typecheck                 # svelte-check for the app
pnpm test                      # unit tests, including lib/selection.test.ts
pnpm build:wasm && pnpm test:parity   # the core in Node and in a browser give the same pictures
tools/app-check.sh <out-dir> [shots] [seconds-between]   # the real window on a virtual screen, with screenshots
```

`tools/app-check.sh` starts `pnpm dev` under `xvfb-run` and takes screenshots. Point it
at the local fixtures and drive it with `VITE_CARDSMITH_DEMO`, for example:

```
R=$PWD CARDSMITH_TEMPLATES=$R/fixtures/local/imported CARDSMITH_FONTS=$R/fixtures/local/fonts \
  CARDSMITH_CACHE=$R/fixtures/local/cache \
  VITE_CARDSMITH_DEMO='{"template":"normal","card":"Llanowar Elves","tier":"none","click":[".rail button[title^=Mixer]"]}' \
  tools/app-check.sh out/app-check 3 40
```

The first run after the Rust side changed rebuilds the app, which takes a couple of
minutes; give it more seconds between shots then. Look at every screenshot you take;
a white or black screen usually means the app had not started yet.

**Fixtures.** `fixtures/local/` is gitignored, so a fresh session won't have it.
Without it the app still starts (on the empty state), but there are no templates to
build a card on and no fonts for text.
- **Templates:** the app's "Download templates…" fetches Proxyshop's templates, if the
  session's network allows Google Drive. The demo key `"download": ["normal"]` does
  this without clicking; the CLI's `pnpm import:psd` can import a PSD you already have.
- **Fonts** are the owner's own and are never downloaded or committed. Ask the owner
  for them if you need card text.
- **Card data** comes from Scryfall and is cached in `fixtures/local/cache` once looked
  up.

Never commit anything from `fixtures/local/`, nor fonts, templates or card art.

## When you finish a step

- Screenshots before and after, for the owner.
- A line in the Decisions log at the end of `docs/SPEC.md` for every behaviour that
  changed, and why.
- `CLAUDE.md`'s "Where things are" kept true for the files you made or moved.
- Commit messages end with the attribution lines your session gives you.

## Requests for the engine side

(Add here anything the interface needs from the core or the native side.)
