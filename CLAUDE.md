# CLAUDE.md

Working title: **Cardsmith**. This is a Linux-first desktop editor for Magic: The Gathering proxy cards. Think of it as Proxyshop rebuilt as a focused, layer-based image editor, with no Photoshop dependency.

The full plan lives in `docs/SPEC.md`. Read it before starting any phase. Work one phase at a time, in order, and don't start a phase until the previous phase's acceptance criteria pass.

## What we are building

- A layer-based editor (pixel, text, shape, group and art-frame layers, plus masks, clipping, blend modes and layer effects) specialized for card frames.
- A **card engine**. It takes card data (from Scryfall, or a custom card), picks a template, toggles the template's layers, sets the text, frames the art, fills empty art space, and returns a normal, fully editable document.
- A **one-time importer**. It converts Proxyshop-style PSD templates into our own document format. The PSD is never read at render time.

## Stack

| Concern | Choice |
|---|---|
| Core | **Rust** (`crates/core`): document model, commands, compositor, effects, renderer, brush engine, text. Builds natively and for `wasm32-unknown-unknown` |
| App shell | Tauri 2. The core runs as **WebAssembly inside the webview**, in a worker, and hands its frame to the window's canvas |
| Frontend | TypeScript, Vite, Svelte 5. UI only: panels, pickers, editors |
| Headless | The same core as a native binary: `cardsmith render`, batch export, tests |
| Text | Pure-Rust layout engine, chosen in Phase 3. Mana symbols are inline placeholders |
| PSD parsing | `ag-psd` in TypeScript, used only in the offline importer |
| Heavy compute (Tauri side) | PatchMatch fill, ONNX Runtime (`ort` crate) for LaMa/MI-GAN, stable-diffusion.cpp as a sidecar binary, model downloads, file IO |
| Card data | Scryfall API and Scryfall bulk data |
| Symbols | Proxyglyph (user-supplied font) for mana symbols. Set symbols and set data from hexproof.io, as Proxyshop uses |

`packages/doc` is only the TypeScript description of the document JSON, for the UI and the importer. The Rust core is the implementation and rejects anything that does not match `crates/core/src/doc.rs`, so change the two together.

## Repository layout (target)

```
crates/core/           Rust core: doc model, commands, compositor, effects, renderer, brush, text
crates/cards/          Card knowledge in Rust (pure, builds for WASM): rules text, symbols, frame logic, layouts, art file names
crates/scryfall/       Scryfall client (native only): polite requests, on-disk cache that works offline, bulk data
crates/cli/            Native binary: render, samples, batch
crates/wasm/           WebAssembly bindings used by the app
packages/doc/          TypeScript types for the document JSON (no logic)
apps/desktop/          Tauri app (src-tauri/ = Rust shell, src/ = Svelte UI)
packages/importer/     PSD -> template package converter + feature survey (TypeScript, offline)
crates/engine/         Card engine (pure, builds for WASM): template + card data -> one undoable batch edit
crates/fill/           Filling the space around art: the FillProvider trait, fallback between tiers, Tier 1 (PatchMatch, pure Rust), Tier 2 (LaMa through ONNX Runtime, `onnx` feature) and Tier 3 (stable-diffusion.cpp as a separate program, `sdcpp` feature)
tests/golden/          Reference images and the golden-image runner
reference/Proxyshop/   Clone of Proxyshop for reference only (gitignored)
```

Whether `cards`, `engine` and `fill` end up in Rust or TypeScript is decided when their phase starts. Default to Rust for anything that touches the document.

## Non-negotiable rules

1. **The document model is the source of truth.** The renderer is a pure function: `(document, assets) -> pixels`. Don't add UI-only rendering paths.
2. **The render core must run headless.** `crates/core` has to build and run as a plain native binary with no window, no webview and no GPU. Batch export and every golden test depend on this. It must also build for WebAssembly, so it takes no dependency that cannot.
3. **Every edit is a command.** All mutations go through the command system in the core, so undo/redo works for everything, including brush strokes, card-engine output and fills.
3a. **Pixels never cross Tauri's IPC.** Frames go from the WASM core straight to the canvas. IPC carries commands and files only. Measured: IPC moves about 100 MB/s, which is 66 ms for one 1080p frame.
4. **Fills and generated content go on their own layers.** Never modify the user's art pixels in place.
5. **Golden tests gate visual work.** Any change to compositing, effects, text or templates must keep `pnpm test:golden` passing. If you change a threshold, write the reason in the commit message.
6. **Port logic test-first.** When porting Proxyshop logic, port its test data first (e.g. `src/data/tests/frame_data.toml`), confirm the tests fail, then port the code.
7. **Never commit third-party assets.** No fonts other than the openly licensed ones, no templates, no card art, no Wizards of the Coast assets. Users provide fonts and templates, which the app imports locally. Test fixtures that need them load from a gitignored `fixtures/local/` folder, and those tests skip cleanly when it's missing.
8. **Ported code keeps MPL-2.0.** Proxyshop is MPL-2.0. A file substantially ported from it keeps an MPL-2.0 header and a `Ported from Proxyshop <path>` line.
9. **Follow Scryfall's rules.** Send a descriptive `User-Agent` and `Accept` header. Stay under 10 requests/second. Cache responses. Prefer bulk data for search and offline use.
10. **Keep VRAM use low.** The target user may have an old 8 GB GPU or no GPU at all. Every AI feature needs a CPU fallback and must degrade to the next fill tier without crashing.

## Proxyshop reference map

**Session start:** if `reference/Proxyshop` doesn't exist, clone it before doing anything else. It's gitignored, so every fresh session (including cloud sessions) needs this:
`git clone --depth 1 https://github.com/Investigamer/Proxyshop reference/Proxyshop`

| Our concern | Proxyshop source |
|---|---|
| Frame color logic (pinlines, twins, background, identity, hybrid) | `src/frame_logic.py`, tests in `src/data/tests/frame_data.toml` |
| Card layouts (normal, transform, MDFC, saga, class, PW, battle, split, adventure, leveler, token, ...) | `src/layouts.py` |
| Template behavior, art loading, fill decision | `src/templates/_core.py` (`load_artwork`, `art_reference`, `is_content_aware_enabled`), `src/templates/normal.py` |
| Art framing (cover-scale + center) | `src/helpers/position.py` (`frame_layer`) |
| Fill selection math (contract/smooth/feather/invert) | `src/helpers/design.py` (`content_aware_fill_edges`, `generative_fill_edges`) |
| Rules text: symbols, italics, reminder text | `src/cards.py` (`locate_symbols`, `locate_italics`, `generate_italics`, `strip_reminder_text`) |
| Text fitting and formatting | `src/text_layers.py` (`FormattedTextArea`, `ScaledTextField`, ...), `src/helpers/text.py` |
| Symbol maps and regexes | `src/enums/mtg.py`, `src/schema/colors.py` |
| Art filename tags `Name (Artist) [SET] {num} $creator` | `src/cards.py` (`parse_card_info`), `src/enums/mtg.py` (`CardTextPatterns`) |
| Layer name constants | `src/enums/layers.py` |
| Per-template test cards | `src/data/tests/template_renders.toml` |

Proxyshop drives Photoshop over COM. Port the **decisions** it makes, not the Photoshop calls.

## Workflow

- Read the current phase in `docs/SPEC.md`. Break it into tasks, do them in order, and run the tests after each one.
- Commit small. Every commit leaves `pnpm test` green.
- When you hit an open question from the spec, don't guess silently. Write the decision you made under "Decisions log" at the bottom of `docs/SPEC.md`.
- Visual debugging: `cargo run --release -p cardsmith-cli -- render <doc.json> -o out.png` renders headless. `pnpm test:golden --update <name>` updates one reference, and only after a human has confirmed the new output is correct.

## Commands

```
pnpm install
pnpm dev              # run the Tauri app
cargo test --workspace   # Rust core tests (also: pnpm test:rust)
cargo run --release -p cardsmith-cli -- render <doc.json | file.cardsmith> -o <png> [--fonts <dir>] [--text-bounds <json>] [--preview <1-3>]   # headless render (Rust); text needs the fonts
cargo run --release -p cardsmith-cli -- samples <dir>                                # sample documents and renders
cargo run --release -p cardsmith-cli -- text <suite.json> -o <dir> --fonts <dir>     # render a suite of rules text boxes
cargo run --release -p cardsmith-cli -- card "<name or art file name>" [--set <code>] [--number <n>] [--raw]   # a card from Scryfall (cached); --raw for Scryfall's own JSON
cargo run --release -p cardsmith-cli -- bulk <oracle | default>                      # download Scryfall bulk data for offline lookups
cargo run --release -p cardsmith-cli -- build <template-dir> "<name>" | <card.json> -o <png | .cardsmith> [--fonts <dir>] [--art <image>] [--no-symbol] [--fill auto|sd|lama|patchmatch|none] [--seed <n>] [--prompt <text>] [--sd-cli <path>] [--text-shadows on|off] [--style <look>]   # build a card from an imported template, filling around the art where the frame shows past it
cargo run --release -p cardsmith-cli -- symbols [--cache <dir>]                      # download set symbols and set data from hexproof.io for offline use
cargo run --release -p cardsmith-cli -- templates list | download <name... | all> --out <dir> [--psd]   # Proxyshop's templates (and its plugins') as archives, skipping what is there
tools/backup-templates.sh <archive-dir> [--psd] [name...]                           # keep a copy of every template, e.g. on an archive drive
cargo run --release -p cardsmith-cli -- models [--cache <dir>]                       # download the LaMa fill model and ONNX Runtime (about 240 MB) for the model-based fill tier
cargo run --release -p cardsmith-cli -- models sd [--cache <dir>]                    # download the Stable Diffusion 1.5 inpainting model (4.3 GB) for --fill sd; see docs/TIER3.md
cargo run --release -p cardsmith-cli -- models upscale [fast|best] [--cache <dir>]   # download a Real-ESRGAN upscaling model (4.5 MB fast, 62 MB best) and ONNX Runtime
cargo run --release -p cardsmith-cli -- upscale <picture> -o <out.png> [--model fast|best] [--cache <dir>]   # make a picture four times larger
tools/install-tier3.sh [--backend vulkan|cuda|cpu] [--uninstall]                      # build sd-cli from source and download the model, into the cache where --fill sd looks
cargo run --release -p cardsmith-cli -- sheet -o <png> [--across N] [--shrink N] <images...>   # many images on one sheet
cargo run --release -p cardsmith-cli -- bench                                        # time opening, painting and undo on the card-sized sample
pnpm test             # TypeScript unit tests (Vitest): the importer and survey
pnpm typecheck        # tsc -b for packages, svelte-check for the app
pnpm build:wasm             # build crates/wasm and copy it into the app (pnpm dev does this for you)
pnpm test:parity            # native vs WASM-in-Node vs WASM-in-Chromium frame hashes, plus brush timings in the frontend (frontend part skips without Playwright)
pnpm test:parity --app      # the same, with the frontend running in the real Tauri window (needs a display; xvfb-run -a works)
tools/app-check.sh <out-dir> [shots] [seconds-between]   # the real desktop app on a virtual screen, with screenshots (set VITE_CARDSMITH_DEMO to drive it)
pnpm survey <dir-of-psds> [-o <out-dir>]    # importer feature survey -> survey.json + survey.md
pnpm composite <psd-or-dir> [-o <out-dir>]  # extract embedded composites as golden references

pnpm import:psd <psd> -o <template-dir>     # convert a PSD into a template package (doc.json, assets/, manifest.json)
pnpm templates:builtin                       # make Cardsmith's own templates into templates/builtin
```

`pnpm test:golden [template...]` renders each imported template (default state, plus the states in `tests/golden/states.json`) and compares with the references in `fixtures/local/golden/`. It skips cleanly when there are none, and leaves text areas out when `fixtures/local/fonts` is empty. What does not match yet is listed in `docs/KNOWN_DIFFS.md`.

`pnpm test:text` renders the rules text of the cards in `tests/text/cards.json` (symbols, italics, bullets, flavor text, shrink to fit), checks each fits, and compares with `fixtures/local/text-golden/` where references exist. It skips cleanly without fonts. `--update <card>` or `--update all` accepts the current renders, only after a human has confirmed them.

`pnpm test:cards [template...]` builds the cards in `tests/cards/cards.json` from every imported template the engine has bindings for (skipping cards of a layout the template does not draw, such as normal cards on a planeswalker frame), fails on any engine warning, and compares with `fixtures/local/card-golden/<template>/` where references exist. Set symbols and set sizes come from `fixtures/local/cache` (fill it with `cardsmith symbols --cache fixtures/local/cache`; without it cards are built with no symbol). Fills are made with PatchMatch so the pixels are the same everywhere; `--fill lama` builds the suite with the model into `out/cards-lama/` without comparing. Sheets go to `out/cards/<template>/sheet.png`. `--update <template>/<card>` or `--update all` accepts renders, only after a human has confirmed them.

`pnpm dev` needs the Tauri Linux libraries (`libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev librsvg2-dev`) and the Rust WASM target (`rustup target add wasm32-unknown-unknown`).

Local fixtures (all gitignored, under `fixtures/local/`): `fonts/` holds the fonts text is drawn with, `templates/` holds the PSDs, `imported/` the template packages made from them, `survey/` the survey output, `golden/` the reference images, `text-golden/` and `card-golden/` the accepted text and card renders, `cache/` Scryfall and hexproof.io data for the card suite.

## Where things are

- `crates/core`: `text.rs` also says where each caret goes in a laid-out text layer (`text_carets`, `Session::text_carets`). `Session::preview_as` tries an edit without a step of history, with or without the drag's smaller copy (`cs_try`, `Core.tryEdit`).
- `crates/core`: `adjust.rs` is what adjustment layers (`kind: "adjustment"`: hue/saturation, brightness/contrast, levels) do to the pixels beneath them; the renderer applies them in `draw_layer` (clipped: to the base's content). Tests in `crates/core/tests/adjust.rs`.
- `crates/core`: `doc.rs` (types), `commands.rs` (`Edit`, `apply`, `History`), `serialize.rs` (JSON and `.cardsmith`), `raster.rs` (compositor), `field.rs` (distance field and blur), `effects.rs` (effects as coverage stamps), `render.rs` (walks the layer tree; tile caches for path coverage and effects), `text.rs` (fonts registry and text layout: shaping by rustybuzz, our own line breaking and fitting), `paint.rs` (brush engine), `session.rs` (an open document: edits, strokes, undo, incremental redraw; the frame the host draws the screen from, which is a smaller copy when zoomed out and the real frame, kept up to date only where visible, when zoomed in; `display` and `take_display_dirty` hand it over, `refine` sharpens in slices after a drag, `settle` brings the full-size frame up to date), `proxy.rs` (the smaller copy of a document and its images), `arrange.rs` (the edit that moves, scales or turns any kind of layer), `samples.rs` (sample documents, including the card-sized one). Tests are in `crates/core/tests` and beside the modules.
- Smudging (`Brush.smudge`, `paint.rs`): each dab lays down the carried color and picks up what shows, the paint layer over everything beneath it (`Session::beneath`, from the stroke's tiles of the layers below). The app gives a smudge a paint layer just above the selected layer (`add_paint_layer_above`). The mixer brush (`Brush.mixer`, with `wet`, `load`, `mix`) is the same dab with paint of its own: a patch loaded from the card (`Session::load_mixer`, Ctrl+click in the app) or the brush color. Large brushes carry their colour on a coarser grid (`Smear` in `paint.rs`), and a stroke falling behind the pointer spaces its dabs wider (`Stroke::hurry`, from `stroke_through_hurried`; the app sets it from how long its batches take, in `state/input.ts`). `apps/desktop/scripts/smudge-check.ts` smudges (or, with `mixer` last, mixer-brushes) a built card's art with timings and writes a PNG; run it before and after any change to the smudge or mixer dab.
- Blur, sharpen, dodge and burn (`Brush.tone`, `ToneTool` in `paint.rs`; the Tone tool, O): a dab reads what shows (the paint layer over `Session::beneath`) and lays down its blurred, sharpened, lightened or darkened version, on a paint layer above the selection as a smudge does; the strength is shared across the dabs a pixel gets in one pass.
- Spot healing (Heal, J): the app masks the brushed path in the selected picture's pixels and the native `heal_spot` fills it with the fill tiers (`cut_out_shape` in `crates/fill`, whose patch keeps the mask as alpha); the result is a fill layer named Healing above the picture.
- Upscaling: `crates/fill/src/upscale.rs` (Real-ESRGAN models, tiled, `onnx` feature; `upscale_tiled` is the tiling, tested with a stand-in model); the Tauri `upscale` command downloads the model on first use and keeps it loaded; the app swaps the layer's picture for the upscaled one with its transform divided by four.
- Selections are masks (`Selection` in `session.rs`; `apps/desktop/src/lib/selection.ts` combines, inverts, feathers and carries them into a picture's pixels, with tests beside it). The core has the magic wand (`select_color`), `erase_selection` and `copy_selection` (a new paint layer of what is selected).
- Erasing: a paint layer's own pixels are erased; every other layer is erased through a document-sized mask the session makes for it (`Session::paint_mask`), which the eraser, `magic_erase` and `erase_area` all write to. Tests in `crates/core/tests/erase.rs`.
- A session draws nothing when it is made; drawing starts with the first view or the first request for the frame. Warnings (fonts not loaded, images missing) come from `Renderer::check`, which draws nothing.
- **Two invariants the tests enforce, and that every renderer change must keep:** drawing a region gives exactly the pixels a full render has there, and a session's incrementally updated frame always equals a fresh full render once settled (`frame()` and `frame_hash()` settle it).
- `crates/cards`: `rules_text.rs` (ported from Proxyshop, MPL header): `italic_ranges`/`generate_italics`, `strip_reminder_text`, the symbol map and colors, and `format_rules_text`, which turns oracle and flavor text into the `RichText` of a rules box. Proxyshop's italics cases are in `tests/data/text_italic.toml`.
- `crates/cards` also has `frame_logic.rs` (background, pinlines and name boxes from a card's cost, types and text), `layout.rs` (`process_card_data` settles the layout, `card_data` reads every field into `CardData`) and `file_name.rs` (`Name (Artist) [SET] {num} $creator`), all ported with MPL headers. Proxyshop's cases are in `tests/data/`: `frame_data.toml` runs against `frame_cards.json`, which `tools/fetch-frame-cards.py` refreshes from Scryfall.
- `crates/engine`: `lib.rs` (`Template`, `Bindings`, `Options`, `Plan`, `build_card`: the frame step chosen by class, then the shared text, symbol, collector and art steps), `classes.rs` (which Proxyshop class draws which layout on which template file, and the looks a file offers, from Proxyshop's `manifest.yml`), `raster.rs` (NormalTemplate and its raster variants: M15, Fullart, Stargazing, Extended, Invention, Expedition, Snow, Miracle, Classic, Transform, MDFC, Ixalan), `vector.rs` (VectorTemplate: textures blended through masks, flat colors and gradients; Etched, Classic Remastered, Classic Modern, Universes Beyond, Lord of the Rings, Battle, Adventure), `borderless.rs` (the borderless vector template), `dfc.rs` (transform icons, flipside P/T, modal hints), `planeswalker.rs`, `vertical.rs` (sagas and classes), `extras.rs` (leveler, mutate, prototype, adventure text), `token.rs` (tokens and planes), `split.rs`, `stack.rs` (copies of a text layer fitted and spread over a box). Layers are found by Proxyshop's names (`Builder::named`, from the top of a group down, as Photoshop does). All ported from Proxyshop with MPL headers. Its tests build cards on small made-up templates with the rectangle font; the real templates are checked with `pnpm test:cards` and by eye.
- `crates/fill`: `patchmatch.rs` (the inpainter, optionally started from a guide picture), `lama.rs` (the LaMa model as a guide for PatchMatch; needs the `onnx` feature and two downloaded files), `sdcpp.rs` (Stable Diffusion inpainting by running `sd-cli` with a generated script; `sdcpp` feature; the tests use a stand-in program, the real one has been run once by the owner, see `docs/TIER3.md`), `lib.rs` (`fill_edges`, `FillProvider`, `PatchMatch`, `fill_with_fallback`). `crates/scryfall/src/models.rs` downloads the model and ONNX Runtime (the app offers this where LaMa is chosen and missing: `install_lama`, `state/models.svelte.ts`, `ui/LamaDownload.svelte`). The engine's `FillPlan` says what to fill; `FillPlan::edit` adds the result as a `fill` layer beneath the art.
- Built-in templates: `tools/builtin-templates.ts` (`pnpm templates:builtin`) makes Cardsmith's own five (normal, full art, extended, classic, classic extended) into `templates/builtin/<id>/`, drawn in shapes and effects only, with Proxyshop's layer names so the engine's classes draw on them (`cardsmith-*` in `classes.rs`); the app builds them in and writes them into the library (`install_builtin` in `src-tauri/src/lib.rs`, by the manifest's `version`). Regenerate after changing the script, and bump `VERSION` there so installed copies are replaced. `crates/engine/tests/builtin.rs` builds cards on each.
- `crates/engine/src/svg.rs`: the SVG reader that turns a set symbol into shape layers. `cargo run --release -p cardsmith-engine --example svg_check -- <dir>` runs it over a folder of SVGs and lists what it could not read.
- `crates/scryfall`: `lib.rs` (`Client`, the `Transport` trait tests replace, the cache, `card_data`), `bulk.rs` (bulk download, index and lookups), `hexproof.rs` (set symbols package and set data from hexproof.io). Its tests use a pretend network; nothing in `cargo test` touches the real one.
- Text tests use `crates/core/tests/fixtures/blocks.ttf`, a font of rectangles made by `tools/make-test-font.py`. Real fonts are only ever read from `fixtures/local/fonts`.
- `crates/wasm`: the C ABI the webview calls, including the card workbench (`cs_open_template`, `cs_build_card`, `cs_add_fill`, ...). `apps/desktop/src/lib/core.ts` is its TypeScript wrapper.
- `crates/engine/src/workbench.rs`: a card being built and rebuilt in an open session (one undo step per build, late fills). What the art has to cover is `ArtSpace` in `lib.rs` (the whole card on frames that show past the art, the art window on others); after the art is moved by hand the app calls `fit_fill` (`cs_fit_fill`) and fills what it leaves. A fill layer's params say what it was made for (`madeFor`), which decides whether a rebuild keeps it. Credit lines (collector, set, artist) are edited whole: each build reports them (`Report.lines`), and `BuildRequest.lines` holds the ones written by hand, which the engine writes with `rewrite_line` (in `lib.rs`), keeping each part's look. `crates/fill/src/tiers.rs`: the installed fill tiers and the fallback order, shared by the CLI and the app; a `Tiers` keeps the LaMa model loaded once used, and the app keeps one `Tiers` for its life.
- `apps/desktop/scripts/hit-check.ts` lists which layer a click picks at points down a built card.
- `apps/desktop/scripts/lag-timing.ts` times panning, zooming, the start, steps and end of a drag, and erasing, on a built card at any zoom, as the app drives the core; run it before and after any change to how drags or strokes are drawn.
- `apps/desktop/scripts/erase-check.ts` runs the magic eraser and the eraser on a built card in the WebAssembly core, with timings, and writes the result.
- `apps/desktop/scripts/view-dump.ts` builds a card in the WebAssembly core as the app does and writes what the screen shows, and what Export PNG writes, to files.
- `apps/desktop/scripts/card-timing.ts` times opening a template, building, rebuilding, hiding and dragging in the WebAssembly core outside the app; run it before and after any change to how the session redraws.
- The core runs in a worker (`apps/desktop/src/lib/core.worker.ts`); the window reaches it through `remote.ts`, where every `Core` method answers with a promise and each answer brings the part of the picture it changed. Nothing in the interface calls the core synchronously. `core.ts` (`Core`) is still used directly by the parity check and the Node scripts.
- The app draws the screen by scaling the core's frame with a canvas transform (`takeFrame` and `paint` in `apps/desktop/src/state/view.ts`); the core does no work when the view moves. The setting for this (`cs_set_direct`) lives in `crates/wasm`'s state, not in a session, so it survives opening another document.
- `docs/UI_BRIEF.md`: the brief for interface work on `apps/desktop/src` (what is decided, what checks rely on, how to check the window).
- The desktop window is not a browser: it took the browser's drag and drop for itself until `dragDropEnabled` was turned off, so list reordering uses plain pointer events. Check anything that depends on browser behaviour in the app (`xvfb-run -a pnpm dev`), not only in a browser.
- `apps/desktop/src`, the interface: `App.svelte` only lays out the pieces. Shared state is in `state/`: `editor.svelte.ts` (`ed`: the document as last read from the core, the selected layer, the tool and its settings, the view, the selection; `live` for the drag and stroke under way), `document.ts` (`refresh`, `select`, `run`, layer edits, text typed on the canvas, fonts, export), `view.ts` (starting the core, frames, zoom and pan, `fit`), `input.ts` (the pointer on the canvas: strokes, moving, scaling and turning with snapping, selections, the eyedropper, the mixer), `keys.ts` (shortcuts), `selecting.ts` (selection actions), `pictures.ts` (fill a selection, heal, upscale), `card.svelte.ts` (`card`: the card panel's state) and `card-panel.svelte.ts` (templates, the card and its form, building, fills, the library, opening and saving, and the demo hook `demo()`), `demo.ts` (the editor's side of the demo hook). Components: `toolbar/` (`Toolbar.svelte` the top bar: `MenuBar.svelte` (File, Edit, Select, Templates, View), the open card's name and template, Undo, Redo and Settings; `ToolRail.svelte` the tool column with the brush color, `OptionsBar.svelte` the tool in hand's settings in one row with `SelectionActions.svelte` on the right, which folds into `Selection ▾` when the row is full; one options component per tool), `canvas/` (`Canvas.svelte`, `MoveHandles`, `SelectionOverlay`, `PrintGuides` (cut and safe lines, from `lib/guides.ts`), `DrawingOverlay` (the shape or gradient being dragged; tools finish in `finishDrawing` in `state/document.ts`, paths from `lib/shapes.ts`), `TextBox` (typing on the canvas: caret and selection drawn over the real letters from `Core.textCarets`, keys through a hidden text box; a card's rules, flavor, cost and credit lines are typed as its fields and the card built again at each change, `Typing.kind` in `editor.svelte.ts`, the typed-to-drawn map from the build's `texts`; helpers in `lib/textedit.ts`), `BrushOverlay`, `EmptyState`, `ZoomControl` in the corner), `layers/` (`LayersPanel`: the selected layer's blend and opacity, the list, New ▾ / Duplicate / Delete, and `LowerTabs` under them, Properties / History / Timings, which can be dragged taller and folded; the folder tab (`ui/FolderTab.svelte`, shared with the card panel, which C hides) hides the panel, as L does; `LayersList` with row dragging, `LayerProps` (with `AdjustmentProps` for adjustment layers, made from `NewLayer`'s Adjustment items), `Effects` (add, edit, copy and paste layer effects and looks; defaults and settings per kind in `state/effects.svelte.ts`; sliders preview through `Core.tryEdit` / `cs_try` and become one step when let go), `History`, `Timings`, `NewLayer`, `LayerMenu`), `state/panels.svelte.ts` (`panels`: the panel layout, remembered in local storage), `card/` (`CardPanel.svelte`, between the tool column and the canvas, with a folder tab, there only while a card is open: its template with look and shadows (`TemplateChoice`), the card search (`CardSearch`, Ctrl+F), the art and fill (`ArtSection`), its set, rarity and symbol (`SetFields`) and the build's warnings; and the card's dialogs; `ProxyDialog` (File › Create a proxy…, Ctrl+N: name, set and template, then `createProxy`; demo key `"proxy": { "name", "template", "wait" }`), `TemplatePicker` (the template choice in the proxy and custom card windows, built-ins first); `CustomCard` (File › Custom card…: a pop-up list to fill out for a card written from nothing, on a draft that Create card builds; type toggles from `lib/typeline.ts`, buttons for keywords, reminder text, ability words, bullets and the flavor's attribution, and a tip line linking to `FormattingHelp`; demo key `"custom": true`), `CardTextDialog` (all of the card's text: `CardForm`, `CreditLines`, where the canvas sends a double-click on text not typed on the card); `toolbar/CardFinder.svelte` shows the card's name in the top bar; `SettingsDialog`, `TemplateDownloads`), `ui/` (the shared look: `theme.css` names every colour and size, the bevel (`--bevel-out`, `--bevel-in`, the gradients) and the accent, which the colour theme sets (`state/theme.svelte.ts`, chosen in Settings with `ThemePicker`, `<html data-theme>`, remembered in local storage); the font is Inter, from the `@fontsource-variable/inter` package (OFL), imported in `main.ts`; `base.css` styles buttons, text boxes, dropdowns, labels and headings at zero specificity so a component's own rules win, with `--label-gap`, `--field-bg` and `--field-pad` set by containers; `Slider` (with a box its value can be typed into), `Dialog`, `Menu`, `MenuItem`, `MenuSeparator`, `Popover` (a button that opens a small panel), `Tabs`, `Section` (a part of a panel that folds away), `.form` in `base.css` (labels in a column, boxes lined up), `Icon` (the app's own icons, used only in the tool column), `ColorPicker`), `StatusBar.svelte`. Components read and set `ed` and `card` directly, and keep only their own layout in their styles; colours come from `ui/theme.css`.
- `apps/desktop`: `src/lib/native.ts` (the bridge to `src-tauri/src/lib.rs`, whose commands read the chosen folders, ask Scryfall and hexproof.io, and make fills). `VITE_CARDSMITH_DEMO='{"template":"…","card":"…","art":"…","tier":"…"}'` with `CARDSMITH_TEMPLATES`, `CARDSMITH_FONTS` and `CARDSMITH_CACHE` starts the app straight on a built card, for checks on a virtual screen (`xvfb-run -a pnpm dev`).
- `crates/cli`: `cardsmith render | samples | hashes | bench | compare | text | card | bulk | symbols | models | templates | build | sheet`.
- `packages/importer/src/import`: `package.ts` (`importTemplate`: PSD bytes to a whole package, written through a callback; shared by `cli.ts` and the app), `convert.ts` (PSD layer tree to document), `paths.ts` (vector paths), `effects.ts` (layer effects), `bindings.ts` (Proxyshop layer names to bindings), `cli.ts`. `png.ts` runs in Node and in the webview (fflate by default; the CLI swaps in Node's zlib).
- Importing from the app: Templates › Import PSDs… runs `importTemplate` in `apps/desktop/src/lib/import.worker.ts`, driven by `lib/importing.ts`; the Tauri side (`psd_part`, `import_begin`/`import_write`/`import_finish`) reads the PSD in parts and writes the package into a hidden staging folder that is renamed when complete. The template library is `~/.local/share/app.cardsmith.desktop/templates` unless moved in the Settings dialog (`templatesFolder` in the app's settings; `CARDSMITH_TEMPLATES` overrides it for checks). Templates › Download templates… (`TemplateDownloads.svelte`) downloads from Proxyshop's own list: the catalog and Drive ids are in `crates/scryfall/src/templates.rs` (`CATALOG`, `Client::template_archive`, `extract_psd`), and the Tauri commands `template_catalog`, `download_template` (progress as `template-download` events), `cancel_download`, `discard_download`. The demo hook takes `"import": [psd paths]`, `"download": [template names]` and `"settings": true`; `"dragCheck": <path>` moves and resizes the art with made-up pointer events and writes the timings there; `"focus": <data-field>` (e.g. `"line:card.artist"`) puts the cursor in that box of the card form and lists the credit lines in the status bar. `"click": [css selectors]` clicks those, in order; `"heal": { "path": [[u, v]...], "size": n }` heals along a path on the art; `"select": { "at": [u, v], "then": ["feather", "invert", "copy", "erase-outside", "hide-art"] }` uses the magic wand on the art and then those; `"set": { <editor setting>: value }` sets tool settings and `"draw": [{ "tool": "shape" | "gradient" | …, "from": [u, v], "to": [u, v] }]` drags on the canvas (fractions of the card); `"type": { "layer": <role or id>, "keys": "…", "keep": false, "newText": true }` types into a text layer on the canvas ("\b" is a backspace; no keys leaves its words selected; `keep` false leaves it open for a screenshot). Colors are picked with `src/ColorPicker.svelte` (square, hue bar, hex, recent colors), never the webview's color input.
- `tests/golden`: `run.ts` (the runner), `thresholds.json`, `states.json`. `tests/text`: `run.ts`, `cards.json`. `tests/cards`: `run.ts`, `cards.json` (refreshed by `tools/fetch-suite-cards.py`), `art.png` (a made-up scene from `tools/make-test-art.py`).
- The core takes no dependency that cannot build for `wasm32-unknown-unknown`, and uses no threads, files or clocks.
