//! A layer's effects mask: where its effects show, leaving the layer's own pixels alone.

mod common;

use cardsmith_core::doc::*;
use cardsmith_core::raster::Region;
use cardsmith_core::render::Renderer;
use cardsmith_core::serialize::AssetBytes;
use common::*;
use serde_json::json;

const K: [u8; 4] = [0, 0, 0, 255];
const G: [u8; 4] = [128, 128, 128, 255];

/// A gray square (10..30) whose shadow drops 4 px down, with an effects mask that is white on
/// the left half of the card and black on the right.
fn card(mask: serde_json::Value) -> (Doc, AssetBytes) {
    let shadow = json!([{ "type": "dropShadow", "enabled": true, "blend": "normal", "opacity": 1, "color": [0, 0, 0, 1], "angle": 90, "distance": 4, "spread": 0, "size": 0 }]);
    let square = patch(rect("square", 10.0, 10.0, 20.0, 20.0, GRAY), json!({ "effects": shadow, "effectsMask": mask }));
    let mut doc = Doc::empty(40, 40, 72.0);
    doc.root.children = vec![square];
    doc.assets.insert("half".into(), AssetRef { kind: AssetKind::Image, path: "assets/half.png".into(), width: None, height: None });
    let mut assets = AssetBytes::new();
    assets.insert("half".into(), png(40, 40, |x, _| if x < 20 { [255, 255, 255, 255] } else { [0, 0, 0, 255] }));
    (doc, assets)
}

fn at(doc: &Doc, assets: &AssetBytes, x: u32, y: u32) -> [u8; 4] {
    let r = cardsmith_core::render::render(doc, assets);
    px(&r, x, y)
}

#[test]
fn the_effects_show_only_where_the_mask_is_white_and_the_layer_is_untouched() {
    let (doc, assets) = card(json!({ "asset": "half", "offset": { "x": 0, "y": 0 } }));
    // The shadow under the left half shows; under the right half it does not.
    assert_eq!(at(&doc, &assets, 15, 32), K);
    assert_eq!(at(&doc, &assets, 25, 32), CLEAR);
    // The square itself is whole on both sides.
    assert_eq!((at(&doc, &assets, 15, 20), at(&doc, &assets, 25, 20)), (G, G));
}

#[test]
fn an_effects_mask_that_is_off_or_inverted_does_what_a_layer_mask_would() {
    let (off, assets) = card(json!({ "asset": "half", "offset": { "x": 0, "y": 0 }, "enabled": false }));
    assert_eq!((at(&off, &assets, 15, 32), at(&off, &assets, 25, 32)), (K, K));
    let (inverted, assets) = card(json!({ "asset": "half", "offset": { "x": 0, "y": 0 }, "inverted": true }));
    assert_eq!((at(&inverted, &assets, 15, 32), at(&inverted, &assets, 25, 32)), (CLEAR, K));
    // Outside its image it hides, unless it says otherwise.
    let (small, assets) = card(json!({ "asset": "half", "offset": { "x": -30, "y": 0 } }));
    assert_eq!((at(&small, &assets, 5, 32), at(&small, &assets, 15, 32)), (CLEAR, CLEAR));
}

#[test]
fn a_region_of_a_layer_with_an_effects_mask_is_drawn_as_the_whole_picture_has_it() {
    let (doc, assets) = card(json!({ "asset": "half", "offset": { "x": 0, "y": 0 }, "feather": 3 }));
    let whole = cardsmith_core::render::render(&doc, &assets);
    let mut renderer = Renderer::new();
    let region = Region::new(13, 25, 14, 12);
    let (part, _) = renderer.render_region(&doc, &assets, region);
    for y in 0..region.h {
        for x in 0..region.w {
            let i = ((y * region.w + x) * 4) as usize;
            assert_eq!(&part.data[i..i + 4], &px(&whole, (region.x + x) as u32, (region.y + y) as u32)[..], "at {x},{y}");
        }
    }
}

// ---- painting it ----------------------------------------------------------------

use cardsmith_core::paint::Brush;
use cardsmith_core::session::{Session, View};

fn frame_at(s: &mut Session, x: usize, y: usize) -> [u8; 4] {
    let w = 40;
    let f = s.frame();
    let i = (y * w + x) * 4;
    [f[i], f[i + 1], f[i + 2], f[i + 3]]
}

fn painted(erase: bool) -> Session {
    let (mut doc, assets) = card(json!(null));
    doc.assets.clear();
    let mut s = Session::new(doc, AssetBytes::new());
    let _ = assets;
    s.set_view(View { scale: 1.0, x: 0.0, y: 0.0, w: 40, h: 40 });
    // Brushed (or erased) along under the left half of the square, where its shadow falls.
    let brush = Brush { size: 10.0, hardness: 1.0, effects: true, erase, ..Brush::default() };
    s.stroke_begin("square", brush).unwrap();
    s.stroke_to(11.0, 32.0, 1.0);
    s.stroke_to(17.0, 32.0, 1.0);
    s.stroke_end("Effect area");
    s
}

#[test]
fn brushing_the_effects_mask_shows_the_effects_only_where_brushed() {
    let mut s = painted(false);
    assert_eq!(frame_at(&mut s, 14, 32), K);
    assert_eq!(frame_at(&mut s, 25, 32), CLEAR);
    assert_eq!((frame_at(&mut s, 14, 20), frame_at(&mut s, 25, 20)), (G, G));
    // What the session drew as it went is what the saved document draws afresh.
    let (doc, assets) = cardsmith_core::serialize::load_cardsmith(&s.save().unwrap()).unwrap();
    assert_eq!(cardsmith_core::render::render(&doc, &assets).pixels, s.frame().to_vec());
    // Undone (the stroke, then the mask it made), the shadow is everywhere again.
    assert!(s.undo() && s.undo());
    assert_eq!((frame_at(&mut s, 14, 32), frame_at(&mut s, 25, 32)), (K, K));
    assert!(s.doc().root.children[0].base().effects_mask.is_none());
}

#[test]
fn erasing_the_effects_mask_hides_the_effects_only_where_erased() {
    let mut s = painted(true);
    assert_eq!(frame_at(&mut s, 14, 32), CLEAR);
    assert_eq!(frame_at(&mut s, 25, 32), K);
    assert_eq!(frame_at(&mut s, 14, 20), G);
}
