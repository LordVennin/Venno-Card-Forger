// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
//
// Ported from Proxyshop src/templates/split.py (SplitTemplate) and
// src/layouts.py (SplitLayout).

//! Split cards: two halves side by side, each with its own frame colors,
//! text and art, and the fuse bar along the bottom when the card has fuse.
//!
//! The frame textures are kept once, full width, at the top of the template;
//! each half gets copies of the ones it needs, moved over its own references.
//! The same art goes in both halves (Proxyshop asks for a second picture;
//! here the second can be swapped in the editor).

use super::vector::{gradient_at, Look, Vector, PINLINES};
use super::{plain, Builder, Plan};
use crate::classes::Class;
use cardsmith_cards::frame_logic::FrameDetails;
use cardsmith_cards::layout::CardData;
use cardsmith_cards::rules_text::{format_rules_text, RulesFormat};
use cardsmith_core::commands::Edit;
use cardsmith_core::doc::{build::rect_path, FitMode, Layer, RichText, VerticalAlign};
use cardsmith_core::tree;
use serde_json::{json, Value};

/// The two halves' frame colors, left first.
fn halves(card: &CardData) -> [FrameDetails; 2] {
    let other = card.other_face.as_ref().map(|o| o.frame.clone()).unwrap_or_else(|| card.frame.clone());
    if card.is_front {
        [card.frame.clone(), other]
    } else {
        [other, card.frame.clone()]
    }
}

fn is_fuse(card: &CardData) -> bool {
    card.keywords.iter().any(|k| k == "Fuse")
}

/// Move a layer across so its middle is over the middle of an area.
fn center_across(build: &mut Builder, id: &str, area: [f64; 4]) {
    if let Some(at) = build.area(id) {
        build.translate(id, ((area[0] + area[2]) / 2.0 - (at[0] + at[2]) / 2.0).round(), 0.0);
    }
}

/// A copy of a frame texture, put at the top of a group in one half.
fn copy_into_half(build: &mut Builder, source: &str, group: &str, new_id: &str) -> Option<String> {
    let mut value = serde_json::to_value(tree::find(&build.doc, source)?).ok()?;
    value["id"] = json!(new_id);
    value["visible"] = json!(true);
    if let Some(children) = value["children"].as_array_mut() {
        for (i, child) in children.iter_mut().enumerate() {
            child["id"] = json!(format!("{new_id}-{i}"));
        }
    }
    let layer: Layer = serde_json::from_value(value).ok()?;
    let count = match tree::find(&build.doc, group)? {
        Layer::Group(g) => g.children.len(),
        _ => return None,
    };
    build.edit(Edit::AddLayer { parent: group.to_string(), layer, index: Some(count) });
    Some(new_id.to_string())
}

/// Switch on and color both halves.
pub(crate) fn frame(build: &mut Builder, card: &CardData, _class: Class) -> Plan {
    let mut plan = Plan::new(build, card);
    let colors = halves(card);
    let fuse = is_fuse(card);
    let sides = [build.named(None, &["Left"]), build.named(None, &["Right"])];
    for (i, (side, f)) in sides.iter().zip(&colors).enumerate() {
        let Some(side) = side.clone() else {
            build.warn("The split template has no Left and Right groups.".into());
            return plan;
        };
        let text = build.named(Some(&side), &["Text and Icons"]);
        let textbox_ref = build.named(text.as_deref(), &[if fuse { "Textbox Reference Fuse" } else { "Textbox Reference" }]).and_then(|id| build.area(&id));

        // The name boxes: a copy of the whole top-level group, showing this half's color, over the half's reference.
        if let (Some(twins), Some(target)) = (build.named(None, &["Name & Title Boxes"]), build.named(Some(&side), &["Name & Title Boxes"])) {
            let reference = build.named(Some(&target), &["Reference"]).and_then(|id| build.area(&id));
            if let Some(copy) = copy_into_half(build, &twins, &side, &format!("card-split-{i}-twins")) {
                // Only this half's color shows in the copy.
                let children: Vec<(String, String)> = match tree::find(&build.doc, &copy) {
                    Some(Layer::Group(g)) => g.children.iter().map(|c| (c.id().to_string(), c.base().name.clone())).collect(),
                    _ => Vec::new(),
                };
                for (id, name) in children {
                    if name == "Shape" || name == f.twins {
                        build.show(&id);
                    } else {
                        build.hide(&id);
                    }
                }
                // Just above the half's own name boxes.
                if let Some(at) = tree::locate(&build.doc, &target).and_then(|p| p.last().copied()) {
                    build.edit(Edit::MoveLayer { id: copy.clone(), parent: side.clone(), index: at + 1 });
                }
                if let Some(area) = reference {
                    center_across(build, &copy, area);
                }
            }
        }
        // Background and textbox: copies of the textures into the half's own groups.
        for (part, key, reference) in [("Background", f.background.as_str(), "Reference"), ("Textbox", f.pinlines.as_str(), "")] {
            let (Some(source), Some(group)) = (build.named(None, &[part, key]), build.named(Some(&side), &[part])) else {
                build.missing(part, key);
                continue;
            };
            let Some(copy) = copy_into_half(build, &source, &group, &format!("card-split-{i}-{}", part.to_lowercase())) else { continue };
            let area = if reference.is_empty() { textbox_ref } else { build.named(Some(&group), &[reference]).and_then(|id| build.area(&id)) };
            if let Some(area) = area {
                center_across(build, &copy, area);
                // With fuse the textbox stops where the fuse bar starts.
                if part == "Textbox" && fuse {
                    build.set(&copy, json!({ "vectorMask": { "path": { "d": rect_path(area[0], area[1], area[2] - area[0], area[3] - area[1]) } } }));
                }
            }
        }
        // Pinlines: this half's colors, a two-color blend meeting within the half.
        let places: [&[f64]; 2] = [&[0.28, 0.33], &[0.71, 0.76]];
        let pinlines = build.named(Some(&side), &["Pinlines"]);
        let mut v = Vector { build, color_limit: 3 };
        v.generate(pinlines.as_deref(), &format!("Pinlines {}", if i == 0 { "Left" } else { "Right" }), Look::Paint(gradient_at(&f.pinlines, PINLINES, places[i])), &[], &f.pinlines);
    }

    if fuse {
        for name in ["Border Fuse", "Fuse"] {
            if let Some(id) = build.named(None, &[name]) {
                build.show(&id);
            }
        }
        let joined = if colors[0].pinlines != colors[1].pinlines { format!("{}{}", colors[0].pinlines, colors[1].pinlines) } else { colors[0].pinlines.clone() };
        let textbox = if joined.chars().count() > 3 { "Gold".to_string() } else { joined.clone() };
        let fuse_group = build.named(None, &["Fuse"]);
        let masks: Vec<String> = build.named(None, &["Masks", "1/2"]).into_iter().collect();
        let (pin, tb) = (build.named(fuse_group.as_deref(), &["Pinlines"]), build.named(fuse_group.as_deref(), &["Textbox"]));
        let mut v = Vector { build, color_limit: 3 };
        v.generate(pin.as_deref(), "Fuse Pinlines", Look::Paint(gradient_at(&joined, PINLINES, &[0.50, 0.54])), &[], &joined);
        v.generate(tb.as_deref(), "Fuse Textbox", Look::Textures(textbox), &masks, &joined);
    }

    // The left half is written by the usual steps; the right by `text` below.
    let left = sides[0].clone();
    let text = left.as_deref().and_then(|l| build.named(Some(l), &["Text and Icons"]));
    plan.text_root = text.clone();
    plan.rules = text.as_deref().and_then(|t| build.named(Some(t), &["Rules Text"]));
    plan.textbox = text.as_deref().and_then(|t| build.named(Some(t), &[if fuse { "Textbox Reference Fuse" } else { "Textbox Reference" }])).and_then(|id| build.area(&id));
    plan.expansion = text.as_deref().and_then(|t| build.named(Some(t), &["Expansion Reference"]));
    plan.art_ref = left.as_deref().and_then(|l| build.named(Some(l), &["Art Frame"]));
    plan.art_placeholder = left.as_deref().and_then(|l| build.named(Some(l), &["Layer 1"]));
    plan.pt_ref = false;
    plan.name_shifted = false;
    plan.split = true;
    // With fuse the last line ("Fuse (reminder)") goes on the fuse bar, not in either half.
    if fuse {
        plan.oracle = Some(without_fuse(&card.oracle_text));
    }
    if !card.is_front {
        // Asked for by the right half's name: the usual steps still write the left half, from the other face.
        plan.swap_halves = true;
    }
    plan
}

/// The right half's name, cost, type line and rules; and the left half's when the card was asked for by its right half.
pub(crate) fn text(build: &mut Builder, card: &CardData, plan: &Plan, format: &RulesFormat, gap: f64, step: f64) {
    if !plan.split {
        return;
    }
    let Some(other) = card.other_face.clone() else { return };
    let this = (card.name.clone(), card.mana_cost.clone(), card.type_line.clone(), card.oracle_text.clone(), card.flavor_text.clone());
    let that = (other.name.clone(), other.mana_cost.clone(), other.type_line.clone(), other.oracle_text.clone(), other.flavor_text.clone());
    // The usual steps wrote this face into the left half. A right half asked for goes right, and the other face left.
    let (left, right) = if plan.swap_halves { (that, this) } else { (this, that) };
    if plan.swap_halves {
        write_half(build, "Left", &left, format, gap, step, plan);
    }
    write_half(build, "Right", &right, format, gap, step, plan);
}

/// A half's rules text without its last line, the fuse line (Proxyshop joins what is left without line breaks; here they are kept).
fn without_fuse(text: &str) -> String {
    match text.rsplit_once('\n') {
        Some((rest, _)) => rest.to_string(),
        None => String::new(),
    }
}

/// One half's text: cost, name clear of it, type line, rules in the textbox.
fn write_half(build: &mut Builder, side: &str, half: &(String, String, String, String, String), format: &RulesFormat, gap: f64, step: f64, plan: &Plan) {
    let (name, cost, type_line, oracle, flavor) = half;
    let fuse_bar = build.named(None, &["Fuse"]).is_some_and(|f| tree::find(&build.doc, &f).is_some_and(|l| l.base().visible));
    let oracle = &if fuse_bar { without_fuse(oracle) } else { oracle.clone() };
    let Some(text) = build.named(None, &[side, "Text and Icons"]) else { return };
    let get = |build: &Builder, n: &str| build.named(Some(&text), &[n]);
    let mut cost_left = None;
    if let Some(id) = get(build, "Mana Cost") {
        let formatted = format_rules_text(cost, "", format);
        build.write(&id, &RichText { runs: formatted.content.runs, paragraphs: Vec::new() }, "card.mana", json!({}));
        cost_left = build.layout(&id).and_then(|l| l.ink).map(|ink| ink[0]);
    }
    let fit_line = |build: &mut Builder, id: &str, value: &str, role: &str, right: Option<f64>| {
        let mut more = json!({});
        if let (Some(right), Some(layer)) = (right, build.text(id)) {
            let left = layer.origin.map_or(layer.bounds.x, |o| o.x) - layer.style.size;
            if right - gap > left + layer.style.size {
                more = json!({ "box": { "x": left, "y": layer.bounds.y, "w": right - gap - left, "h": layer.bounds.h }, "fit": "shrinkWidth", "fitStep": step });
            }
        }
        build.write(id, &plain(value), role, more);
    };
    if let Some(id) = get(build, "Card Name") {
        fit_line(build, &id, name, "card.name", cost_left);
    }
    // The set symbol: a copy of the left half's, against this half's reference.
    let reference = get(build, "Expansion Reference").and_then(|r| build.area(&r));
    let mut symbol_left = None;
    if let (true, Some(area), Some(_)) = (side == "Right", reference, tree::find(&build.doc, "card-symbol")) {
        if let Some(copy) = copy_into_half(build, "card-symbol", &text, "card-symbol-right") {
            if let Some(at) = build.area(&copy) {
                build.translate(&copy, area[2] - at[2], area[1] + ((area[3] - area[1]) - (at[3] - at[1])) / 2.0 - at[1]);
            }
            symbol_left = build.area(&copy).map(|a| a[0]);
        }
    }
    if let Some(id) = get(build, "Typeline") {
        fit_line(build, &id, type_line, "card.type", symbol_left.or(reference.map(|a| a[0])));
    }
    if let Some(id) = get(build, "Rules Text") {
        let centered = flavor.chars().count() <= 1 && oracle.chars().count() <= 70 && !oracle.contains('\n');
        let formatted = format_rules_text(oracle, flavor, &RulesFormat { centered, ..format.clone() });
        let mut more = json!({});
        if let (Some(area), Some(layer)) = (if side == "Left" { plan.textbox } else { get(build, if plan.split && build.named(None, &["Fuse"]).is_some_and(|f| tree::find(&build.doc, &f).is_some_and(|l| l.base().visible)) { "Textbox Reference Fuse" } else { "Textbox Reference" }).and_then(|r| build.area(&r)) }, build.text(&id)) {
            let spare = (build.doc.width as f64 / 4440.0 * 64.0).floor();
            more = json!({ "box": { "x": layer.bounds.x, "y": area[1] + spare / 2.0, "w": layer.bounds.w, "h": (area[3] - area[1] - spare).max(1.0) }, "fit": FitMode::ShrinkHeight, "fitStep": step, "verticalAlign": VerticalAlign::Center });
        }
        build.write(&id, &formatted.content, "card.rules", more);
    }
}

/// The art again in the right half, framed to its own art frame.
pub(crate) fn art(build: &mut Builder, plan: &Plan) {
    if !plan.split {
        return;
    }
    let (Some(art), Some(right)) = (tree::find(&build.doc, "card-art").cloned(), build.named(None, &["Right"])) else { return };
    let (Some(frame), Some(placeholder)) = (build.named(Some(&right), &["Art Frame"]).and_then(|id| build.area(&id)), build.named(Some(&right), &["Layer 1"])) else { return };
    let Layer::Art(left) = art else { return };
    let Some(asset) = left.asset.as_deref().and_then(|a| build.doc.assets.get(a)).cloned() else { return };
    let (Some(w), Some(h)) = (asset.width, asset.height) else { return };
    let (fw, fh) = (frame[2] - frame[0], frame[3] - frame[1]);
    let s = (fw / w as f64).max(fh / h as f64);
    let (tx, ty) = (frame[0] + (fw - w as f64 * s) / 2.0, frame[1] + (fh - h as f64 * s) / 2.0);
    let mut value = serde_json::to_value(Layer::Art(left)).unwrap_or(Value::Null);
    value["id"] = json!("card-art-right");
    value["name"] = json!("Art (right)");
    value["transform"] = json!([s, 0.0, tx, 0.0, s, ty]);
    value["frameRef"] = json!({ "x": frame[0], "y": frame[1], "w": fw, "h": fh });
    if let Some(obj) = value.as_object_mut() {
        obj.remove("vectorMask");
    }
    let Ok(layer) = serde_json::from_value::<Layer>(value) else { return };
    let at = tree::locate(&build.doc, &placeholder).and_then(|p| p.last().copied()).unwrap_or(0);
    build.edit(Edit::AddLayer { parent: right, layer, index: Some(at + 1) });
}
