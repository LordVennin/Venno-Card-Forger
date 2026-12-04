//! Adjustment layers in the document: what they change, and what they leave alone.

mod common;

use cardsmith_core::doc::build::{group, rect_path};
use cardsmith_core::doc::*;
use cardsmith_core::raster::Region;
use cardsmith_core::render::Renderer;
use cardsmith_core::serialize::AssetBytes;
use common::*;
use serde_json::{json, Value};

/// An adjustment layer from its JSON form.
fn adjustment(id: &str, adjust: Value, extra: Value) -> Layer {
    let mut layer = json!({ "kind": "adjustment", "id": id, "name": id, "visible": true, "opacity": 1, "blend": "normal", "clip": false, "adjustment": adjust });
    layer.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
    serde_json::from_value(layer).expect("a valid adjustment layer")
}

/// Turns red to green (hue +120).
fn turn(id: &str, extra: Value) -> Layer {
    adjustment(id, json!({ "type": "hueSaturation", "hue": 120, "saturation": 0, "lightness": 0 }), extra)
}

/// A white background with a red square at (10, 10)..(30, 30), in a 40 × 40 document.
fn under() -> Vec<Layer> {
    vec![rect("bg", 0.0, 0.0, 40.0, 40.0, WHITE), rect("red", 10.0, 10.0, 20.0, 20.0, RED)]
}

#[test]
fn an_adjustment_changes_everything_beneath_it_and_nothing_above() {
    let mut layers = under();
    layers.push(turn("adjust", json!({})));
    layers.push(rect("top", 0.0, 0.0, 5.0, 5.0, RED));
    let r = scene(40, 40, layers, &[]);
    assert_eq!(px(&r, 20, 20), [0, 255, 0, 255]);
    assert_eq!(px(&r, 35, 35), [255, 255, 255, 255]); // white has no hue to turn
    assert_eq!(px(&r, 2, 2), [255, 0, 0, 255]); // above it
}

#[test]
fn opacity_masks_and_visibility_say_how_much_and_where() {
    let mut half = under();
    half.push(turn("adjust", json!({ "opacity": 0.5 })));
    near(px(&scene(40, 40, half, &[]), 20, 20), [128, 128, 0, 255]);

    let mut masked = under();
    masked.push(turn("adjust", json!({ "vectorMask": { "path": { "d": rect_path(0.0, 0.0, 20.0, 40.0) } } })));
    let r = scene(40, 40, masked, &[]);
    assert_eq!((px(&r, 15, 20), px(&r, 25, 20)), ([0, 255, 0, 255], [255, 0, 0, 255]));

    let mut hidden = under();
    hidden.push(turn("adjust", json!({ "visible": false })));
    assert_eq!(px(&scene(40, 40, hidden, &[]), 20, 20), [255, 0, 0, 255]);
}

#[test]
fn clipped_it_changes_only_the_layer_it_is_clipped_to() {
    let mut layers = vec![rect("bg", 0.0, 0.0, 40.0, 40.0, RED), rect("square", 10.0, 10.0, 20.0, 20.0, RED)];
    layers.push(turn("adjust", json!({ "clip": true })));
    let r = scene(40, 40, layers, &[]);
    assert_eq!((px(&r, 20, 20), px(&r, 5, 5)), ([0, 255, 0, 255], [255, 0, 0, 255]));
}

#[test]
fn inside_a_group_of_its_own_it_changes_only_the_group() {
    let inside = group("g", false, vec![rect("square", 10.0, 10.0, 20.0, 20.0, RED), turn("adjust", json!({}))]);
    let r = scene(40, 40, vec![rect("bg", 0.0, 0.0, 40.0, 40.0, RED), inside], &[]);
    assert_eq!((px(&r, 20, 20), px(&r, 5, 5)), ([0, 255, 0, 255], [255, 0, 0, 255]));
    // A pass-through group lets it reach everything beneath, as Photoshop does.
    let through = group("g", true, vec![rect("square", 10.0, 10.0, 20.0, 20.0, RED), turn("adjust", json!({}))]);
    let r = scene(40, 40, vec![rect("bg", 0.0, 0.0, 40.0, 40.0, RED), through], &[]);
    assert_eq!(px(&r, 5, 5), [0, 255, 0, 255]);
}

#[test]
fn a_region_is_drawn_exactly_as_the_whole_document_has_it() {
    let mut doc = Doc::empty(64, 48, 72.0);
    let mut layers = vec![rect("bg", 0.0, 0.0, 64.0, 48.0, GRAY), rect("red", 10.0, 10.0, 30.0, 20.0, RED)];
    layers.push(adjustment("levels", json!({ "type": "levels", "inBlack": 0.1, "inWhite": 0.9, "gamma": 1.4, "outBlack": 0, "outWhite": 1 }), json!({ "opacity": 0.7 })));
    layers.push(adjustment("bc", json!({ "type": "brightnessContrast", "brightness": 0.2, "contrast": 0.3 }), json!({})));
    doc.root.children = layers;
    let assets = AssetBytes::new();
    let full = Renderer::new().render(&doc, &assets);
    let region = Region::new(7, 5, 30, 21);
    let (part, _) = Renderer::new().render_region(&doc, &assets, region);
    for y in region.y..region.y + region.h {
        for x in region.x..region.x + region.w {
            let i = ((y as u32 * full.width + x as u32) * 4) as usize;
            assert_eq!(part.pixel(x, y), [full.pixels[i], full.pixels[i + 1], full.pixels[i + 2], full.pixels[i + 3]], "at ({x}, {y})");
        }
    }
}

#[test]
fn it_reads_and_writes_as_json_and_is_never_picked_by_a_click() {
    let layer = adjustment("a", json!({ "type": "hueSaturation", "hue": 30, "saturation": 0.2, "lightness": 0, "colorize": true }), json!({}));
    let text = serde_json::to_value(&layer).unwrap();
    assert_eq!(text["kind"], "adjustment");
    assert_eq!(text["adjustment"]["colorize"], true);
    assert_eq!(serde_json::from_value::<Layer>(text).unwrap(), layer);
    let mut doc = Doc::empty(40, 40, 72.0);
    doc.root.children = vec![rect("bg", 0.0, 0.0, 40.0, 40.0, WHITE), layer];
    assert_eq!(Renderer::new().hit(&doc, &AssetBytes::new(), 20, 20).as_deref(), Some("bg"));
}

#[test]
fn an_open_document_redraws_exactly_when_an_adjustment_changes() {
    use cardsmith_core::commands::Edit;
    use cardsmith_core::session::{Session, View};
    let mut doc = Doc::empty(64, 48, 72.0);
    doc.root.children = vec![rect("bg", 0.0, 0.0, 64.0, 48.0, GRAY), rect("red", 10.0, 10.0, 30.0, 20.0, RED), turn("adjust", json!({ "opacity": 0.3 }))];
    let assets = AssetBytes::new();
    let mut s = Session::new(doc, assets.clone());
    s.set_view(View { scale: 1.0, x: 0.0, y: 0.0, w: 64, h: 48 });
    let props = |v: Value| v.as_object().unwrap().clone();
    let exact = |s: &mut Session| assert_eq!(s.frame_hash(), cardsmith_core::render::hash(&Renderer::new().render(s.doc(), &assets).pixels));
    s.execute(Edit::SetLayerProps { id: "adjust".into(), props: props(json!({ "adjustment": { "type": "hueSaturation", "hue": -60, "saturation": 0.5, "lightness": 0.1 } })) }, "Adjust").unwrap();
    exact(&mut s);
    s.execute(Edit::SetLayerProps { id: "adjust".into(), props: props(json!({ "opacity": 1 })) }, "Opacity").unwrap();
    exact(&mut s);
    assert!(s.undo());
    exact(&mut s);
}
