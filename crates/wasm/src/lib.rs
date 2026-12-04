//! The core's WebAssembly face.
//!
//! A plain C ABI, with no binding generator: the build is `cargo build
//! --target wasm32-unknown-unknown` and nothing else. The module holds one
//! session: a document with its history, pixels and on-screen view.
//!
//! Conventions:
//!   - The host passes bytes by allocating with `cs_alloc`, writing into
//!     linear memory, and passing `(ptr, len)`. It frees them with `cs_free`.
//!   - Calls that can fail return 1 on success and 0 on failure; the message
//!     is then in the output buffer (`cs_out_ptr`, `cs_out_len`).
//!   - Calls that return text (JSON) or a file put it in the same output buffer.
//!   - Pixels stay in linear memory. The host draws the view (`cs_view_ptr`)
//!     with `putImageData` on a view of that memory, limited to the dirty
//!     rectangle the last call reported. Pixels never cross a process boundary.

use cardsmith_core::arrange::{place_edit, Placement};
use cardsmith_core::commands::Edit;
use cardsmith_core::doc::Doc;
use cardsmith_core::paint::Brush;
use cardsmith_core::raster::Region;
use cardsmith_core::samples;
use cardsmith_core::serialize::{load_cardsmith_available, parse_doc, AssetBytes};
use cardsmith_core::session::{Selection, Session, View};
use cardsmith_engine::workbench::{BuildRequest, Workbench};
use cardsmith_engine::Template;
use std::cell::RefCell;

struct State {
    session: Session,
    /// The host draws the screen from the frame itself (`cs_set_direct`). Kept here because it
    /// is the host's way of working, not a document's: it carries over when another is opened.
    direct: bool,
    /// The document as it was when the drag in progress began: each position of the drag is worked out from it.
    drag_from: Option<Doc>,
    /// Present while the open document is a template a card is being built on.
    bench: Option<Workbench>,
    /// Assets supplied after `cs_open_json`, until the session is (re)built with them.
    out: Vec<u8>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State { session: Session::new(Doc::empty(1, 1, 72.0), AssetBytes::new()), direct: false, drag_from: None, bench: None, out: Vec::new() });
}

fn with<T>(f: impl FnOnce(&mut State) -> T) -> T {
    STATE.with(|s| f(&mut s.borrow_mut()))
}

/// Run a fallible call: on error, store the message and return 0.
fn attempt(f: impl FnOnce(&mut State) -> Result<(), String>) -> u32 {
    with(|s| match f(s) {
        Ok(()) => 1,
        Err(message) => {
            s.out = message.into_bytes();
            0
        }
    })
}

/// # Safety
/// `ptr` must point to `len` readable bytes, as allocated by `cs_alloc`.
unsafe fn bytes<'a>(ptr: *const u8, len: usize) -> &'a [u8] {
    if len == 0 {
        &[]
    } else {
        std::slice::from_raw_parts(ptr, len)
    }
}

/// # Safety
/// As for `bytes`.
unsafe fn text<'a>(ptr: *const u8, len: usize) -> Result<&'a str, String> {
    std::str::from_utf8(bytes(ptr, len)).map_err(|_| "Text passed to the core was not UTF-8".to_string())
}

/// Replace the session, keeping the loaded fonts, and the current view size so the screen stays in step.
fn open(s: &mut State, doc: Doc, assets: AssetBytes) {
    let view = s.session.view();
    // Fonts belong to the app, not to a document: they carry over.
    let fonts = s.session.fonts().clone();
    s.session = Session::with_fonts(doc, assets, fonts);
    s.session.set_direct(s.direct);
    s.bench = None;
    s.drag_from = None;
    s.session.set_view(View { scale: 1.0, x: 0.0, y: 0.0, ..view });
}

// ---- memory and output ---------------------------------------------------------

#[no_mangle]
pub extern "C" fn cs_alloc(len: usize) -> *mut u8 {
    let mut buffer = Vec::<u8>::with_capacity(len.max(1));
    let ptr = buffer.as_mut_ptr();
    std::mem::forget(buffer);
    ptr
}

/// # Safety
/// `ptr` and `len` must come from one `cs_alloc(len)` call, freed once.
#[no_mangle]
pub unsafe extern "C" fn cs_free(ptr: *mut u8, len: usize) {
    drop(Vec::from_raw_parts(ptr, 0, len.max(1)));
}

#[no_mangle]
pub extern "C" fn cs_out_ptr() -> *const u8 {
    with(|s| s.out.as_ptr())
}

#[no_mangle]
pub extern "C" fn cs_out_len() -> usize {
    with(|s| s.out.len())
}

// ---- opening and saving ----------------------------------------------------------

/// Names of the built-in sample documents, as a JSON array in the output buffer.
#[no_mangle]
pub extern "C" fn cs_sample_names() {
    let mut names: Vec<&str> = samples::samples().iter().map(|s| s.name).collect();
    names.push("card");
    with(|s| s.out = serde_json::to_vec(&names).unwrap_or_default());
}

#[no_mangle]
pub extern "C" fn cs_open_sample(index: u32) -> u32 {
    attempt(|s| {
        let mut all = samples::samples();
        let sample = if index as usize == all.len() { samples::card() } else if (index as usize) < all.len() { all.swap_remove(index as usize) } else { return Err("No such sample".into()) };
        open(s, sample.doc, sample.assets);
        Ok(())
    })
}

/// Open a `.cardsmith` file (zip bytes).
///
/// # Safety
/// `(ptr, len)` must be valid as described in the module docs.
#[no_mangle]
pub unsafe extern "C" fn cs_open_cardsmith(ptr: *const u8, len: usize) -> u32 {
    let data = bytes(ptr, len);
    attempt(|s| {
        // A card saved from a template holds only the images it showed; the rest are asked for as needed.
        let (doc, assets) = load_cardsmith_available(data).map_err(|e| e.to_string())?;
        open(s, doc, assets);
        Ok(())
    })
}

/// Open a document from JSON together with its assets, packed as repeated
/// records of `[id length: u32 LE][id][data length: u32 LE][data]`.
///
/// # Safety
/// Both `(ptr, len)` pairs must be valid as described in the module docs.
#[no_mangle]
pub unsafe extern "C" fn cs_open_json(json_ptr: *const u8, json_len: usize, assets_ptr: *const u8, assets_len: usize) -> u32 {
    let json = text(json_ptr, json_len);
    let packed = bytes(assets_ptr, assets_len);
    attempt(|s| {
        let doc = parse_doc(json?).map_err(|e| e.to_string())?;
        let mut assets = AssetBytes::new();
        let mut rest = packed;
        let mut take = |n: usize| -> Result<&[u8], String> {
            if rest.len() < n {
                return Err("The packed assets are cut short".into());
            }
            let (part, tail) = rest.split_at(n);
            rest = tail;
            Ok(part)
        };
        let mut read = packed.len();
        while read > 0 {
            let id_len = u32::from_le_bytes(take(4)?.try_into().unwrap()) as usize;
            let id = String::from_utf8(take(id_len)?.to_vec()).map_err(|_| "An asset id was not UTF-8")?;
            let data_len = u32::from_le_bytes(take(4)?.try_into().unwrap()) as usize;
            assets.insert(id, take(data_len)?.to_vec());
            read = read.saturating_sub(8 + id_len + data_len);
        }
        open(s, doc, assets);
        Ok(())
    })
}

/// The document as `.cardsmith` bytes, in the output buffer.
#[no_mangle]
pub extern "C" fn cs_save() -> u32 {
    attempt(|s| {
        s.out = s.session.save().map_err(|e| e.to_string())?;
        Ok(())
    })
}

// ---- cards -----------------------------------------------------------------------

/// Open a template package to build a card on: its `doc.json` and
/// `manifest.json`. Its images are not needed yet; see `cs_missing_assets`.
///
/// # Safety
/// Both `(ptr, len)` pairs must be valid as described in the module docs.
#[no_mangle]
pub unsafe extern "C" fn cs_open_template(doc_ptr: *const u8, doc_len: usize, manifest_ptr: *const u8, manifest_len: usize) -> u32 {
    let doc = text(doc_ptr, doc_len);
    let manifest = text(manifest_ptr, manifest_len);
    attempt(|s| {
        let bench = Workbench::new(Template::from_json(doc?, manifest?)?);
        open(s, bench.doc(), AssetBytes::new());
        s.bench = Some(bench);
        Ok(())
    })
}

/// The looks the open template offers, as a JSON list of names, in the output buffer.
#[no_mangle]
pub extern "C" fn cs_template_styles() {
    with(|s| s.out = serde_json::to_vec(&s.bench.as_ref().map(|b| b.styles()).unwrap_or_default()).unwrap_or_default());
}

/// Take up a saved card again: the open document was built on this template
/// (its `doc.json` and `manifest.json`) in an earlier session. The request it
/// was built from is in the output buffer, for the card form.
///
/// # Safety
/// Both `(ptr, len)` pairs must be valid as described in the module docs.
#[no_mangle]
pub unsafe extern "C" fn cs_resume_card(doc_ptr: *const u8, doc_len: usize, manifest_ptr: *const u8, manifest_len: usize) -> u32 {
    let doc = text(doc_ptr, doc_len);
    let manifest = text(manifest_ptr, manifest_len);
    attempt(|s| {
        let (bench, request) = Workbench::resume(Template::from_json(doc?, manifest?)?, &s.session)?;
        // The request, and the credit lines the card shows for the form.
        let mut answer = serde_json::to_value(&request).map_err(|e| e.to_string())?;
        answer["creditLines"] = serde_json::to_value(bench.credit_lines(&s.session)).map_err(|e| e.to_string())?;
        s.bench = Some(bench);
        s.out = serde_json::to_vec(&answer).map_err(|e| e.to_string())?;
        Ok(())
    })
}

/// The assets that showing layers need and that have not been supplied, as
/// JSON in the output buffer: `[{ "id", "path" }]`.
#[no_mangle]
pub extern "C" fn cs_missing_assets() {
    with(|s| {
        let missing: Vec<_> = s.session.missing_assets().into_iter().map(|(id, path)| serde_json::json!({ "id": id, "path": path })).collect();
        s.out = serde_json::to_vec(&missing).unwrap_or_default();
    });
}

/// Supply an asset's bytes. With `redraw` 0 nothing is drawn, for supplying
/// several before one redraw (the last call passes 1).
///
/// # Safety
/// Both `(ptr, len)` pairs must be valid as described in the module docs.
#[no_mangle]
pub unsafe extern "C" fn cs_add_asset(id_ptr: *const u8, id_len: usize, ptr: *const u8, len: usize, redraw: u32) -> u32 {
    let id = text(id_ptr, id_len);
    let data = bytes(ptr, len).to_vec();
    attempt(|s| {
        if redraw == 0 {
            s.session.stash_asset(id?, data);
            Ok(())
        } else {
            s.session.add_asset(id?, data).map_err(|e| e.to_string())
        }
    })
}

/// Use a picture (PNG, JPEG or WebP bytes) as the card's art from the next
/// build on. Its size is in the output buffer: `{ "width", "height" }`.
///
/// # Safety
/// `(ptr, len)` must be valid as described in the module docs.
#[no_mangle]
pub unsafe extern "C" fn cs_set_art(ptr: *const u8, len: usize) -> u32 {
    let data = bytes(ptr, len).to_vec();
    attempt(|s| {
        let bench = s.bench.as_mut().ok_or("Open a template first")?;
        let (width, height) = bench.set_art(&mut s.session, data)?;
        s.out = serde_json::to_vec(&serde_json::json!({ "width": width, "height": height })).unwrap_or_default();
        Ok(())
    })
}

/// Build the card (a `BuildRequest` as JSON) into the document as one
/// undoable step. The report is in the output buffer: `{ "build", "warnings", "fill" }`.
///
/// # Safety
/// `(ptr, len)` must be valid as described in the module docs.
#[no_mangle]
pub unsafe extern "C" fn cs_build_card(ptr: *const u8, len: usize) -> u32 {
    let request = text(ptr, len);
    attempt(|s| {
        let request: BuildRequest = serde_json::from_str(request?).map_err(|e| format!("Invalid card: {e}"))?;
        let bench = s.bench.as_mut().ok_or("Open a template first")?;
        let report = bench.build(&mut s.session, &request)?;
        s.out = serde_json::to_vec(&report).map_err(|e| e.to_string())?;
        Ok(())
    })
}

/// Add a finished fill (PNG bytes) made for build number `build`. The output
/// buffer says `true`, or `false` when that card is no longer showing and
/// nothing was added.
///
/// # Safety
/// All three `(ptr, len)` pairs must be valid as described in the module docs.
#[no_mangle]
pub unsafe extern "C" fn cs_add_fill(build: u32, ptr: *const u8, len: usize, source_ptr: *const u8, source_len: usize, params_ptr: *const u8, params_len: usize) -> u32 {
    let png = bytes(ptr, len).to_vec();
    let source = text(source_ptr, source_len);
    let params = text(params_ptr, params_len);
    attempt(|s| {
        let params = serde_json::from_str(params?).map_err(|e| format!("Invalid fill parameters: {e}"))?;
        let bench = s.bench.as_mut().ok_or("Open a template first")?;
        let added = bench.add_fill(&mut s.session, build as u64, png, source?, params)?;
        s.out = added.to_string().into_bytes();
        Ok(())
    })
}

/// The card's art was moved, scaled or swapped by hand: the output buffer
/// holds a build report saying what it now leaves to fill (its `build` is the
/// number to give back with that fill), or `null` when there is no card or
/// the art is turned. When the art covers everything again, the fill and the
/// art's mask are taken away here, as one undoable step.
#[no_mangle]
pub extern "C" fn cs_fit_fill() -> u32 {
    attempt(|s| {
        let bench = s.bench.as_mut().ok_or("Open a template first")?;
        let report = bench.fit_fill(&mut s.session)?;
        s.out = serde_json::to_vec(&report).map_err(|e| e.to_string())?;
        Ok(())
    })
}

// ---- arranging -------------------------------------------------------------------

/// The topmost showing layer with ink at a document point: its id in the
/// output buffer, or nothing there.
#[no_mangle]
pub extern "C" fn cs_hit(x: f64, y: f64) {
    with(|s| s.out = s.session.hit(x, y).unwrap_or_default().into_bytes());
}

/// A layer's box as JSON in the output buffer: `{ "x", "y", "width", "height" }`, or `null` if it has none.
///
/// # Safety
/// `(ptr, len)` must be valid as described in the module docs.
#[no_mangle]
pub unsafe extern "C" fn cs_layer_box(ptr: *const u8, len: usize) -> u32 {
    let id = text(ptr, len);
    attempt(|s| {
        let found = s.session.layer_box(id?).map(|b| serde_json::json!({ "x": b.x, "y": b.y, "width": b.w, "height": b.h }));
        s.out = serde_json::to_vec(&found).unwrap_or_default();
        Ok(())
    })
}

/// Flip a layer left for right (`across` 1) or top for bottom (0), about the middle of its box.
///
/// # Safety
/// `(ptr, len)` must be valid as described in the module docs.
#[no_mangle]
pub unsafe extern "C" fn cs_flip(ptr: *const u8, len: usize, across: u32) -> u32 {
    let id = text(ptr, len);
    attempt(|s| s.session.flip(id?, across == 1).map_err(|e| e.to_string()))
}

/// Where a caret goes before each character of a text layer, as JSON (`Carets`), or `null`.
///
/// # Safety
/// `(ptr, len)` must be valid as described in the module docs.
#[no_mangle]
pub unsafe extern "C" fn cs_text_carets(ptr: *const u8, len: usize) -> u32 {
    let id = text(ptr, len);
    attempt(|s| {
        let carets = s.session.text_carets(id?);
        s.out = serde_json::to_vec(&carets).unwrap_or_default();
        Ok(())
    })
}

/// Show a layer moved and scaled, as a drag in progress: every point `p` of it,
/// as it was when the drag began, is scaled, turned clockwise by `turn` radians
/// and moved: `scale * R(turn) * p + (tx, ty)`. Nothing is
/// added to history until `cs_drag_end`.
///
/// # Safety
/// `(ptr, len)` must be valid as described in the module docs.
#[no_mangle]
pub unsafe extern "C" fn cs_drag(ptr: *const u8, len: usize, scale: f64, turn: f64, tx: f64, ty: f64) -> u32 {
    let id = text(ptr, len);
    attempt(|s| {
        let from = s.drag_from.get_or_insert_with(|| s.session.doc().clone());
        let edit = place_edit(from, id?, &Placement::new(scale, turn, tx, ty)).map_err(|e| e.to_string())?;
        s.session.preview(edit).map_err(|e| e.to_string())
    })
}

/// Finish the drag: keep it as one undoable step (`keep` 1) or put the layer back (0).
///
/// # Safety
/// `(ptr, len)` must be valid as described in the module docs.
#[no_mangle]
pub unsafe extern "C" fn cs_drag_end(keep: u32, label_ptr: *const u8, label_len: usize) -> u32 {
    let label = text(label_ptr, label_len);
    attempt(|s| {
        s.drag_from = None;
        if keep == 1 {
            s.session.commit_preview(label?);
        } else {
            s.session.cancel_preview();
        }
        Ok(())
    })
}

/// Erase everything of a layer that is the color at a document point, to
/// within `tolerance` (0 to 255): the part touching the point if `contiguous`
/// is 1, or every part. One undoable step. The number of pixels erased is in
/// the output buffer.
///
/// # Safety
/// `(ptr, len)` must be valid as described in the module docs.
#[no_mangle]
pub unsafe extern "C" fn cs_magic_erase(ptr: *const u8, len: usize, x: f64, y: f64, tolerance: f32, contiguous: u32) -> u32 {
    let id = text(ptr, len);
    attempt(|s| {
        let count = s.session.magic_erase(id?, x, y, tolerance, contiguous == 1, "Magic eraser").map_err(|e| e.to_string())?;
        s.out = count.to_string().into_bytes();
        Ok(())
    })
}

/// Erase the part of a layer inside a closed path (an SVG path in document
/// pixels), or with `outside` 1 everything of it but that part. One undoable step.
///
/// # Safety
/// Both `(ptr, len)` pairs must be valid as described in the module docs.
#[no_mangle]
pub unsafe extern "C" fn cs_erase_area(ptr: *const u8, len: usize, path_ptr: *const u8, path_len: usize, outside: u32) -> u32 {
    let id = text(ptr, len);
    let path = text(path_ptr, path_len);
    attempt(|s| s.session.erase_area(id?, path?, outside == 1, if outside == 1 { "Erase outside the selection" } else { "Erase the selection" }).map_err(|e| e.to_string()))
}

/// The magic wand: select what of a layer is the color at a document point. The output buffer
/// holds the selection's left, top, width and height (four little-endian i32) and then its mask.
///
/// # Safety
/// `(ptr, len)` must be valid as described in the module docs.
#[no_mangle]
pub unsafe extern "C" fn cs_select_color(ptr: *const u8, len: usize, x: f64, y: f64, tolerance: f32, contiguous: u32) -> u32 {
    let id = text(ptr, len);
    attempt(|s| {
        let found = s.session.select_color(id?, x, y, tolerance, contiguous == 1).map_err(|e| e.to_string())?;
        let r = found.region;
        s.out = [r.x, r.y, r.w, r.h].iter().flat_map(|v| v.to_le_bytes()).chain(found.mask).collect();
        Ok(())
    })
}

/// A selection handed over by the host: its place and size, and its mask (one byte a pixel).
unsafe fn selection(x: i32, y: i32, w: i32, h: i32, mask_ptr: *const u8, mask_len: usize) -> Result<Selection, String> {
    let mask = bytes(mask_ptr, mask_len).to_vec();
    if w <= 0 || h <= 0 || mask.len() != (w as usize) * (h as usize) {
        return Err("The selection is empty".into());
    }
    Ok(Selection { region: Region::new(x, y, w, h), mask })
}

/// Erase a layer where a selection is, or with `outside` 1 everywhere it is not. One undoable step.
///
/// # Safety
/// All `(ptr, len)` pairs must be valid as described in the module docs.
#[no_mangle]
pub unsafe extern "C" fn cs_erase_selection(ptr: *const u8, len: usize, x: i32, y: i32, w: i32, h: i32, mask_ptr: *const u8, mask_len: usize, outside: u32) -> u32 {
    let id = text(ptr, len);
    let selection = selection(x, y, w, h, mask_ptr, mask_len);
    attempt(|s| s.session.erase_selection(id?, &selection?, outside == 1, if outside == 1 { "Erase outside the selection" } else { "Erase the selection" }).map_err(|e| e.to_string()))
}

/// Copy what of a layer is selected onto a new paint layer just above it. Its id is in the output buffer.
///
/// # Safety
/// All `(ptr, len)` pairs must be valid as described in the module docs.
#[no_mangle]
pub unsafe extern "C" fn cs_copy_selection(ptr: *const u8, len: usize, x: i32, y: i32, w: i32, h: i32, mask_ptr: *const u8, mask_len: usize, name_ptr: *const u8, name_len: usize) -> u32 {
    let id = text(ptr, len);
    let name = text(name_ptr, name_len);
    let selection = selection(x, y, w, h, mask_ptr, mask_len);
    attempt(|s| {
        s.out = s.session.copy_selection(id?, &selection?, name?).map_err(|e| e.to_string())?.into_bytes();
        Ok(())
    })
}

/// Copy a layer (and everything in it) just above itself. The copy's id is in the output buffer.
///
/// # Safety
/// `(ptr, len)` must be valid as described in the module docs.
#[no_mangle]
pub unsafe extern "C" fn cs_duplicate(ptr: *const u8, len: usize) -> u32 {
    let id = text(ptr, len);
    attempt(|s| {
        s.out = s.session.duplicate(id?).map_err(|e| e.to_string())?.into_bytes();
        Ok(())
    })
}

/// Extend the stroke through several points at once and redraw once: `count`
/// triples of 32-bit floats (x, y, pressure) at `ptr`. A smudge or mixer stroke
/// that the host sees falling behind is given a `hurry` above 1 (up to 2.5): its
/// dabs are spaced that much wider for these points, so it keeps up.
///
/// # Safety
/// `ptr` must point to `count * 12` readable bytes, as allocated by `cs_alloc`.
#[no_mangle]
pub unsafe extern "C" fn cs_stroke_through(ptr: *const u8, count: usize, hurry: f32) {
    let data = bytes(ptr, count * 12);
    let points: Vec<(f32, f32, f32)> = data.chunks_exact(12).map(|p| (f32::from_le_bytes([p[0], p[1], p[2], p[3]]), f32::from_le_bytes([p[4], p[5], p[6], p[7]]), f32::from_le_bytes([p[8], p[9], p[10], p[11]]))).collect();
    with(|s| s.session.stroke_through_hurried(&points, if hurry.is_finite() { hurry } else { 1.0 }));
}

/// Make ready what a stroke on this layer will need, for the part of the card
/// on screen: up to `budget` tiles a call. Returns 1 when there is nothing
/// left to make, 0 to be called again.
///
/// # Safety
/// `(ptr, len)` must be valid as described in the module docs.
#[no_mangle]
pub unsafe extern "C" fn cs_prepare_stroke(ptr: *const u8, len: usize, budget: u32) -> u32 {
    let id = text(ptr, len);
    with(|s| id.map_or(1, |id| s.session.prepare_stroke(id, budget as usize) as u32))
}

/// The PostScript names of the loaded fonts, as a JSON list in the output buffer.
#[no_mangle]
pub extern "C" fn cs_font_names() {
    with(|s| s.out = serde_json::to_vec(&s.session.fonts().names()).unwrap_or_default());
}

/// An image asset's file bytes, as it is now, in the output buffer.
///
/// # Safety
/// `(ptr, len)` must be valid as described in the module docs.
#[no_mangle]
pub unsafe extern "C" fn cs_asset_bytes(ptr: *const u8, len: usize) -> u32 {
    let id = text(ptr, len);
    attempt(|s| {
        s.out = s.session.asset_bytes(id?).map_err(|e| e.to_string())?;
        Ok(())
    })
}

/// The document drawn at full size as a PNG file, in the output buffer. This
/// is the real picture, not the smaller copy the screen may be showing.
#[no_mangle]
pub extern "C" fn cs_export_png() -> u32 {
    attempt(|s| {
        let (width, height) = (s.session.doc().width, s.session.doc().height);
        s.out = cardsmith_core::render::encode_png(width, height, s.session.frame()).map_err(|e| e.to_string())?;
        Ok(())
    })
}

/// The document as `.cardsmith` bytes holding the images that are loaded, in the output buffer.
#[no_mangle]
pub extern "C" fn cs_save_available() -> u32 {
    attempt(|s| {
        s.out = s.session.save_available().map_err(|e| e.to_string())?;
        Ok(())
    })
}

// ---- state -----------------------------------------------------------------------

/// The document as JSON, in the output buffer.
#[no_mangle]
pub extern "C" fn cs_doc_json() -> u32 {
    attempt(|s| {
        s.out = serde_json::to_vec(s.session.doc()).map_err(|e| e.to_string())?;
        Ok(())
    })
}

/// History state and render warnings as JSON, in the output buffer:
/// `{ "canUndo", "canRedo", "labels", "warnings" }`.
#[no_mangle]
pub extern "C" fn cs_state_json() {
    with(|s| {
        let state = serde_json::json!({
            "canUndo": s.session.can_undo(),
            "canRedo": s.session.can_redo(),
            "labels": s.session.labels(),
            "redoLabels": s.session.redo_labels(),
            "warnings": s.session.warnings(),
        });
        s.out = serde_json::to_vec(&state).unwrap_or_default();
    });
}

// ---- edits -----------------------------------------------------------------------

/// Apply an edit given as JSON (see `cardsmith_core::commands::Edit`).
///
/// # Safety
/// Both `(ptr, len)` pairs must be valid as described in the module docs.
#[no_mangle]
pub unsafe extern "C" fn cs_execute(edit_ptr: *const u8, edit_len: usize, label_ptr: *const u8, label_len: usize) -> u32 {
    let edit = text(edit_ptr, edit_len);
    let label = text(label_ptr, label_len);
    attempt(|s| {
        let edit: Edit = serde_json::from_str(edit?).map_err(|e| format!("Invalid edit: {e}"))?;
        s.session.execute(edit, label?).map_err(|e| e.to_string())
    })
}

/// Show an edit without making it a step of history yet, as a slider being dragged: each call
/// replaces the one before, starting from the document as it was when the first was made.
/// `small` 1 draws the screen from the smaller copy a drag uses while it lasts, 0 keeps it sharp.
/// `cs_drag_end` keeps it as one undoable step or takes it back.
///
/// # Safety
/// `(ptr, len)` must be valid as described in the module docs.
#[no_mangle]
pub unsafe extern "C" fn cs_try(ptr: *const u8, len: usize, small: u32) -> u32 {
    let edit = text(ptr, len);
    attempt(|s| {
        let edit: Edit = serde_json::from_str(edit?).map_err(|e| format!("Invalid edit: {e}"))?;
        s.session.preview_as(edit, small == 1).map_err(|e| e.to_string())
    })
}

#[no_mangle]
pub extern "C" fn cs_undo() -> u32 {
    with(|s| s.session.undo() as u32)
}

#[no_mangle]
pub extern "C" fn cs_redo() -> u32 {
    with(|s| s.session.redo() as u32)
}

/// Load a font file (TTF or OTF bytes) for text layers to use. The PostScript
/// names it provides go to the output buffer as a JSON array.
///
/// # Safety
/// `(ptr, len)` must be valid as described in the module docs.
#[no_mangle]
pub unsafe extern "C" fn cs_add_font(ptr: *const u8, len: usize) -> u32 {
    let data = bytes(ptr, len).to_vec();
    attempt(|s| {
        let names = s.session.add_font(data).map_err(|e| e.to_string())?;
        s.out = serde_json::to_vec(&names).unwrap_or_default();
        Ok(())
    })
}

// ---- painting --------------------------------------------------------------------

/// Add an empty, document-sized pixel layer on top. Its id goes to the output buffer.
///
/// # Safety
/// `(ptr, len)` must be valid as described in the module docs.
#[no_mangle]
pub unsafe extern "C" fn cs_add_paint_layer(name_ptr: *const u8, name_len: usize) -> u32 {
    let name = text(name_ptr, name_len);
    attempt(|s| {
        s.out = s.session.add_paint_layer(name?).map_err(|e| e.to_string())?.into_bytes();
        Ok(())
    })
}

/// Load the mixer brush with a patch of the card as it shows, `size` across, centered on a
/// document point; the patch (straight RGBA, square) is in the output buffer.
#[no_mangle]
pub extern "C" fn cs_load_mixer(x: f64, y: f64, size: f64) {
    with(|s| s.out = s.session.load_mixer(x, y, size).rgba.clone());
}

/// Empty the mixer brush, so it paints with its color again.
#[no_mangle]
pub extern "C" fn cs_clear_mixer() {
    with(|s| s.session.clear_mixer());
}

/// Add an empty paint layer just above another layer, in its group; its id is in the output buffer.
///
/// # Safety
/// Both `(ptr, len)` pairs must be valid as described in the module docs.
#[no_mangle]
pub unsafe extern "C" fn cs_add_paint_layer_above(name_ptr: *const u8, name_len: usize, above_ptr: *const u8, above_len: usize) -> u32 {
    let name = text(name_ptr, name_len);
    let above = text(above_ptr, above_len);
    attempt(|s| {
        s.out = s.session.add_paint_layer_above(name?, Some(above?)).map_err(|e| e.to_string())?.into_bytes();
        Ok(())
    })
}

/// Start a stroke on a pixel layer. The brush is JSON (see `cardsmith_core::paint::Brush`).
///
/// # Safety
/// Both `(ptr, len)` pairs must be valid as described in the module docs.
#[no_mangle]
pub unsafe extern "C" fn cs_stroke_begin(layer_ptr: *const u8, layer_len: usize, brush_ptr: *const u8, brush_len: usize) -> u32 {
    let layer = text(layer_ptr, layer_len);
    let brush = text(brush_ptr, brush_len);
    attempt(|s| {
        let brush: Brush = serde_json::from_str(brush?).map_err(|e| format!("Invalid brush: {e}"))?;
        s.session.stroke_begin(layer?, brush).map_err(|e| e.to_string())
    })
}

/// Extend the stroke to a document position. The view is updated; read the dirty rectangle afterwards.
#[no_mangle]
pub extern "C" fn cs_stroke_to(x: f32, y: f32, pressure: f32) {
    with(|s| s.session.stroke_to(x, y, pressure));
}

/// Finish the stroke and record it for undo.
///
/// # Safety
/// `(ptr, len)` must be valid as described in the module docs.
#[no_mangle]
pub unsafe extern "C" fn cs_stroke_end(label_ptr: *const u8, label_len: usize) {
    let label = text(label_ptr, label_len).unwrap_or("Brush");
    with(|s| s.session.stroke_end(label));
}

// ---- pixels ----------------------------------------------------------------------

/// Set what part of the document is on screen: `scale` screen pixels per
/// document pixel, document point (x, y) at the top-left, `w × h` screen pixels.
#[no_mangle]
pub extern "C" fn cs_set_view(scale: f32, x: f32, y: f32, w: u32, h: u32) {
    with(|s| s.session.set_view(View { scale, x, y, w, h }));
}

/// The view: straight-alpha RGBA, `w × h × 4` bytes as given to `cs_set_view`.
/// Valid until the next call that changes the document or the view.
/// Have the host draw the screen from the frame itself, scaling it (a canvas
/// transform), instead of from a screen-sized picture resampled here. With
/// this on, `cs_set_view` does no per-pixel work and `cs_display` replaces
/// `cs_view_ptr` and the `cs_dirty_*` calls.
#[no_mangle]
pub extern "C" fn cs_set_direct(on: u32) {
    with(|s| {
        s.direct = on == 1;
        s.session.set_direct(s.direct);
    });
}

/// The frame the screen is drawn from, as JSON in the output buffer:
/// `{ "ptr", "width", "height", "per", "dirty" }`. `ptr` is where its pixels
/// are in linear memory (straight RGBA); `per` is how many document pixels one
/// of its pixels covers along a side; `dirty` is the part of it,
/// `[x, y, width, height]` in its own pixels, changed since the last call, or
/// `null`. At full size only the part on screen is kept up to date; `stale` lists the parts,
/// `[x, y, width, height]` in document pixels, that are not (none while a smaller copy is shown).
#[no_mangle]
pub extern "C" fn cs_display() {
    with(|s| {
        let dirty = s.session.take_display_dirty().map(|d| [d.x, d.y, d.w, d.h]);
        let stale: Vec<[i32; 4]> = s.session.display_stale().iter().map(|r| [r.x, r.y, r.w, r.h]).collect();
        let (pixels, width, height, per) = s.session.display();
        let info = serde_json::json!({ "ptr": pixels.as_ptr() as usize, "width": width, "height": height, "per": per, "dirty": dirty, "stale": stale });
        s.out = serde_json::to_vec(&info).unwrap_or_default();
    });
}

/// After a drag that ended zoomed in, a smaller copy is still on display. Draw
/// up to about `budget` pixels of the real picture and return 1 when it is all
/// there and on display (or there was nothing to do), 0 to be called again next frame.
#[no_mangle]
pub extern "C" fn cs_refine(budget: u32) -> u32 {
    with(|s| s.session.refine(budget as usize) as u32)
}

/// Make ready the smaller copy a drag at this zoom would use. Call when idle.
#[no_mangle]
pub extern "C" fn cs_warm() {
    with(|s| s.session.warm());
}

#[no_mangle]
pub extern "C" fn cs_view_ptr() -> *const u8 {
    with(|s| s.session.view_pixels().as_ptr())
}

fn dirty() -> Region {
    with(|s| s.session.dirty_view())
}

/// The part of the view the last call redrew, in view pixels. Width 0 means nothing changed.
#[no_mangle]
pub extern "C" fn cs_dirty_x() -> i32 {
    dirty().x
}
#[no_mangle]
pub extern "C" fn cs_dirty_y() -> i32 {
    dirty().y
}
#[no_mangle]
pub extern "C" fn cs_dirty_w() -> i32 {
    dirty().w
}
#[no_mangle]
pub extern "C" fn cs_dirty_h() -> i32 {
    dirty().h
}

/// The full-resolution frame: straight-alpha RGBA, document size. For export and checks.
#[no_mangle]
pub extern "C" fn cs_frame_ptr() -> *const u8 {
    with(|s| s.session.frame().as_ptr())
}

/// FNV-1a hash of the full-resolution frame, as two 32-bit halves. Lets native
/// and WASM renders be compared without moving the pixels anywhere.
#[no_mangle]
pub extern "C" fn cs_frame_hash_hi() -> u32 {
    with(|s| (s.session.frame_hash() >> 32) as u32)
}

#[no_mangle]
pub extern "C" fn cs_frame_hash_lo() -> u32 {
    with(|s| s.session.frame_hash() as u32)
}
