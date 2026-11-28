// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
//
// Ported from Proxyshop src/templates/saga.py (SagaMod, VectorSagaMod,
// SagaVectorTemplate, UniversesBeyondSagaTemplate), src/templates/classes.py
// (ClassMod, ClassVectorTemplate, UniversesBeyondClassTemplate),
// src/layouts.py (SagaLayout.saga_lines, ClassLayout.class_lines),
// src/enums/mtg.py (CardTextPatterns.CLASS) and src/schema/colors.py
// (saga_banner_color_map, saga_stripe_color_map).

//! Sagas and classes, drawn on Proxyshop's "vertical mode" template: the art
//! down one side and the chapters or levels down the other.

use super::borderless::copy_mask;
use super::stack::{between, duplicate, height, ink, scale_to_height, space_apart, spread_gaps};
use super::vector::{gradient, lookup, multicolor, Look, Map, Vector, CROWN, PINLINES, UNIVERSES};
use super::{plain, Builder, Plan};
use crate::classes::Class;
use cardsmith_cards::layout::{CardData, LayoutKind};
use cardsmith_cards::rules_text::{format_rules_text, RulesFormat};
use cardsmith_core::doc::RichText;
use serde_json::json;

const BANNER: Map = &[("W", [241, 225, 193]), ("U", [37, 89, 177]), ("B", [59, 51, 48]), ("R", [218, 56, 44]), ("G", [1, 99, 58]), ("Gold", [204, 173, 116]), ("Artifact", [200, 205, 234]), ("Land", [106, 89, 81])];
const STRIPE: Map = &[("W", [235, 209, 156]), ("U", [34, 72, 153]), ("B", [30, 24, 18]), ("R", [197, 41, 30]), ("G", [2, 84, 46]), ("Gold", [135, 107, 45]), ("Artifact", [163, 171, 202]), ("Land", [55, 47, 41]), ("Dual", [42, 42, 42])];

/// One chapter of a saga: its chapter numbers ("I", "II") and its text.
#[derive(Clone, Debug, PartialEq)]
pub struct Chapter {
    pub icons: Vec<String>,
    pub text: String,
}

/// Proxyshop's `saga_description` and `saga_lines`: the first line is the reminder, then a chapter per "I, II — text" line.
pub fn chapters(oracle: &str) -> (String, Vec<Chapter>) {
    let mut lines = oracle.split('\n');
    let description = lines.next().unwrap_or("").to_string();
    let mut chapters: Vec<Chapter> = Vec::new();
    for (i, line) in lines.enumerate() {
        if let Some((icons, text)) = line.split_once('\u{2014}') {
            chapters.push(Chapter { icons: icons.trim().split(", ").map(str::to_string).collect(), text: text.trim().to_string() });
        } else if i == 0 || chapters.is_empty() {
            chapters.push(Chapter { icons: Vec::new(), text: line.to_string() });
        } else if let Some(last) = chapters.last_mut() {
            last.text.push('\n');
            last.text.push_str(line);
        }
    }
    (description, chapters)
}

/// One level of a class: the cost to reach it ("{1}{G}"), its number, and its text. The first has no cost.
#[derive(Clone, Debug, PartialEq)]
pub struct Level {
    pub cost: String,
    pub level: String,
    pub text: String,
}

/// Proxyshop's `class_lines`: the first line is the reminder, then the first level's text, then a level per two lines.
pub fn levels(oracle: &str) -> Vec<Level> {
    let mut lines = oracle.split('\n').skip(1);
    let first = lines.next().unwrap_or("").to_string();
    let rest: Vec<&str> = lines.collect();
    let mut levels = vec![Level { cost: String::new(), level: "1".into(), text: first }];
    for pair in rest.chunks(2) {
        let line = pair.join("\n");
        // "{cost}: Level N\ntext"
        let parsed = line.split_once('\n').and_then(|(head, text)| {
            let (cost, level) = head.split_once(": Level ")?;
            (!level.is_empty() && level.chars().all(|c| c.is_ascii_digit())).then(|| Level { cost: cost.to_string(), level: level.to_string(), text: text.to_string() })
        });
        match parsed {
            Some(level) => levels.push(level),
            None => {
                let last = levels.last_mut().expect("the first level is always there");
                last.text.push('\n');
                last.text.push_str(&line);
            }
        }
    }
    levels
}

fn is_saga(class: Class) -> bool {
    matches!(class, Class::SagaVector | Class::UniversesBeyondSaga)
}

fn is_beyond(class: Class) -> bool {
    matches!(class, Class::UniversesBeyondSaga | Class::UniversesBeyondClass)
}

/// Switch on and color the frame of a saga or class.
pub(crate) fn frame(build: &mut Builder, card: &CardData, class: Class) -> Plan {
    let mut plan = Plan::new(build, card);
    let f = &card.frame;
    let saga = is_saga(class);
    let beyond = is_beyond(class);
    let tf_front = card.is_transform && card.is_front;
    let tf_back = card.is_transform && !card.is_front;
    let identity = f.identity.clone();
    let pinlines = f.pinlines.clone();
    let background = if !card.is_vehicle && f.background == "Vehicle" { "Artifact".to_string() } else { f.background.clone() };
    let mut v = Vector { build, color_limit: 3 };
    let n = identity.chars().count();
    let within = 1 < n && n < 3;
    let blended = if within { identity.clone() } else { pinlines.clone() };

    // ---- groups ------------------------------------------------------------------------

    let pinlines_group = v.group("Pinlines");
    let twins_group = v.group("Name & Title Boxes");
    let textbox_group = v.group(if beyond { "Textbox Beyond" } else { "Textbox" });
    let background_group = if beyond {
        v.group("Background Beyond")
    } else if card.is_nyx {
        v.group("Nyx").or_else(|| v.group("Background"))
    } else {
        v.group("Background")
    };
    let crown_outer = v.group("Legendary Crown");
    let crown_group = v.under(crown_outer.as_deref(), &["Shape"]);
    let border_group = v.group("Border");
    let mask_group = v.group("Masks");
    let saga_group = v.group("Saga");
    let class_group = v.group("Class");
    if let Some(id) = &textbox_group {
        v.build.show(id);
    }

    // ---- shapes and masks --------------------------------------------------------------

    let face = if card.is_transform { if card.is_front { "TF Front" } else { "TF Back" } } else { "Normal" };
    let front_or_normal = if tf_front { "TF Front" } else { "Normal" };
    let border_name = match (saga, tf_front) {
        // Proxyshop's class template has its own transform border; the saga one keeps the plain one.
        (false, true) => format!("{} TF Front", if card.is_legendary { "Legendary" } else { "Normal" }),
        _ => (if card.is_legendary { "Legendary" } else { "Normal" }).to_string(),
    };
    let mut shapes = vec![
        v.under(pinlines_group.as_deref(), &["Shape", face]),
        card.is_legendary.then(|| v.under(pinlines_group.as_deref(), &["Shape", "Legendary"])).flatten(),
        v.under(v.group("Outline").as_deref(), &[front_or_normal]),
        v.under(border_group.as_deref(), &[&border_name]),
        v.under(twins_group.as_deref(), &["Shape", face]),
    ];
    if saga {
        if tf_front {
            shapes.push(v.under(textbox_group.as_deref(), &["Shape", "TF Front"]));
        }
        shapes.push(v.under(saga_group.as_deref(), &["Banner", "Shape", front_or_normal]));
        shapes.push(v.under(saga_group.as_deref(), &["Stripe", "Shape", front_or_normal]));
        shapes.push(v.under(saga_group.as_deref(), &[front_or_normal]));
    }
    for id in shapes.into_iter().flatten() {
        v.build.show(&id);
    }
    if let (Some(from), Some(to)) = (v.under(mask_group.as_deref(), &["Pinlines", front_or_normal]), &pinlines_group) {
        copy_mask(v.build, &from, to, false);
    }

    // ---- colors ------------------------------------------------------------------------

    let map: Map = if beyond { UNIVERSES } else { PINLINES };
    let textbox_masks: Vec<String> = v.under(mask_group.as_deref(), &["Textbox", "1/2"]).into_iter().collect();
    let background_masks: Vec<String> = v.under(mask_group.as_deref(), &["Background", "1/2"]).into_iter().collect();
    let back = |names: Vec<String>| if tf_back && !beyond { names.into_iter().map(|c| format!("{c} Back")).collect() } else { names };

    if !card.color_indicator.is_empty() {
        v.indicator(card);
    }
    if let Some(group) = &pinlines_group {
        v.build.show(group);
        v.generate(Some(group), "Pinlines", Look::Paint(gradient(&blended, map)), &[], &pinlines);
    }
    let twins = if beyond {
        vec![format!("{} Beyond", f.twins)]
    } else if saga {
        back(vec![f.twins.clone()])
    } else {
        vec![f.twins.clone()]
    };
    v.generate(twins_group.as_deref(), "Name and Title Boxes", Look::TextureList(twins), &[], &pinlines);
    let textbox: Vec<String> = if within { identity.chars().map(String::from).collect() } else { vec![pinlines.clone()] };
    v.generate(textbox_group.as_deref(), "Textbox", Look::TextureList(if beyond { textbox } else { back(textbox) }), &textbox_masks, &pinlines);
    let background_list = if multicolor(&background) && background.chars().count() > 1 { background.chars().map(String::from).collect() } else { vec![background.clone()] };
    v.generate(background_group.as_deref(), "Background", Look::TextureList(background_list), &background_masks, &pinlines);

    if card.is_legendary {
        if let Some(outer) = &crown_outer {
            v.build.show(outer);
        }
        if let Some(crown) = &crown_group {
            v.build.show(crown);
            v.generate(Some(crown), "Legendary Crown", Look::Paint(gradient(&pinlines, CROWN)), &[], &pinlines);
            // A Nyx card's crown is hollow.
            if card.is_nyx && !beyond {
                v.build.enable_mask(crown);
                if let Some(pin) = &pinlines_group {
                    v.build.enable_vector_mask(pin);
                }
                if let Some(shadow) = v.group("Hollow Crown Shadow") {
                    v.build.show(&shadow);
                }
            }
        }
    }

    // ---- the saga's banner and stripe, or the class's group ----------------------------

    if saga {
        if let Some(group) = &saga_group {
            v.build.show(group);
            let two = pinlines.chars().count() == 2 && multicolor(&pinlines);
            let banner: Vec<_> = if two { pinlines.chars().map(|c| lookup(BANNER, &c.to_string())).collect() } else { vec![lookup(BANNER, &pinlines)] };
            let banner_masks: Vec<String> = v.under(mask_group.as_deref(), &["Banner", "1/2"]).into_iter().collect();
            let banner_group = v.under(Some(group), &["Banner"]);
            v.generate(banner_group.as_deref(), "Saga Banner", Look::Solids(banner), &banner_masks, &pinlines);
            let stripe_group = v.under(Some(group), &["Stripe"]);
            v.generate(stripe_group.as_deref(), "Saga Stripe", Look::Solids(vec![lookup(STRIPE, if two { "Dual" } else { &pinlines })]), &[], &pinlines);
        }
        if let Some(art) = v.build.named(None, &["Art Frame Right"]) {
            plan.art_ref = Some(art);
        }
        let flip = card.is_front && crate::dfc::flipside_creature(card);
        let reference = v.under(saga_group.as_deref(), &[if flip { "Textbox Reference TF Front" } else { "Textbox Reference" }]);
        plan.textbox = reference.and_then(|id| v.build.area(&id));
        if tf_back {
            plan.white_name = true;
            plan.white_type = true;
        }
    } else {
        if let Some(group) = &class_group {
            v.build.show(group);
        }
        if let Some(banner) = v.group("Banner Top") {
            v.build.hide(&banner);
        }
        // The textbox moves to the right of the card, over the right-hand art frame.
        let right = v.build.named(None, &["Art Frame Right"]).and_then(|id| v.build.area(&id));
        if let (Some(textbox), Some(right)) = (&textbox_group, right) {
            // Where it shows is its shape: the textures clipped to it can be larger (Proxyshop merges the group first).
            if let Some(at) = v.under(Some(textbox), &["Shape"]).and_then(|shape| v.build.area(&shape)) {
                let dx = ((right[0] + right[2]) / 2.0 - (at[0] + at[2]) / 2.0).round();
                v.build.translate(textbox, dx, 0.0);
            }
        }
        if let Some(art) = v.build.named(None, &["Art Frame Left"]) {
            plan.art_ref = Some(art);
        }
        let flip = card.is_front && crate::dfc::flipside_creature(card);
        let reference = v.under(class_group.as_deref(), &[if flip { "Textbox Reference TF Front" } else { "Textbox Reference" }]).or_else(|| v.under(class_group.as_deref(), &["Textbox Reference"]));
        plan.textbox = reference.and_then(|id| v.build.area(&id));
    }

    plan.rules = None;
    plan.pt_ref = false;
    plan.name_shifted = tf_front;
    plan.vertical = Some(if saga { LayoutKind::Saga } else { LayoutKind::Class });
    plan
}

/// Write the chapters or levels and place them.
pub(crate) fn text(build: &mut Builder, card: &CardData, plan: &Plan, format: &RulesFormat) {
    let Some(kind) = plan.vertical else { return };
    let Some(area) = plan.textbox else {
        build.warn("The template has no textbox reference for this layout.".into());
        return;
    };
    let scale = build.doc.width as f64 / 3264.0;
    let spacing = (80.0 * scale).floor();
    let step = 0.4 * build.doc.dpi / 72.0;
    let write = |build: &mut Builder, id: &str, text: &str, role: &str| {
        let formatted = format_rules_text(text, "", format);
        for symbol in &formatted.unknown_symbols {
            build.warn(format!("The text has a symbol there is no glyph for: {symbol}"));
        }
        build.write(id, &RichText { runs: formatted.content.runs, paragraphs: formatted.content.paragraphs }, role, json!({}));
    };

    if kind == LayoutKind::Saga {
        let Some(group) = build.named(None, &["Saga"]) else { return };
        let (description, list) = chapters(&card.oracle_text);
        // The reminder at the top, fitted to its own box.
        if let Some(reminder) = build.named(Some(&group), &["Reminder Text"]) {
            write(build, &reminder, &description, "card.reminder");
            if let Some(r) = build.named(Some(&group), &["Description Reference"]).and_then(|id| build.area(&id)) {
                build.set(&reminder, json!({ "box": { "x": r[0], "y": r[1], "w": r[2] - r[0], "h": r[3] - r[1] }, "fit": "shrinkHeight", "fitStep": step, "verticalAlign": "center" }));
            }
        }
        let Some(source) = build.named(Some(&group), &["Text"]) else { return };
        let mut layers = Vec::new();
        let mut icons: Vec<Vec<String>> = Vec::new();
        for (i, chapter) in list.iter().enumerate() {
            let id = if i == 0 { Some(source.clone()) } else { duplicate(build, &source, &format!("card-chapter-{i}")) };
            let Some(id) = id else { continue };
            write(build, &id, &chapter.text, "card.chapter");
            layers.push(id);
            let mut copies = Vec::new();
            for (k, icon) in chapter.icons.iter().enumerate() {
                if let Some(template) = build.named(Some(&group), &[icon]) {
                    if let Some(copy) = duplicate(build, &template, &format!("card-chapter-{i}-icon-{k}")) {
                        build.show(&copy);
                        copies.push(copy);
                    }
                }
            }
            icons.push(copies);
        }
        if layers.is_empty() {
            return;
        }
        let spaces = (layers.len() - 1) as f64;
        let total = spaces * 1.5 + 2.0;
        let room = (area[3] - area[1]) - (spacing * 1.5 * spaces + spacing * 2.0);
        scale_to_height(build, &layers, room, step);
        let heights: f64 = layers.iter().map(|id| height(build, id)).sum();
        let free = (area[3] - area[1]) - heights;
        spread_gaps(build, &layers, area, free / total, free * 1.5 / total);
        // The chapter numbers, stacked, centered on their chapter's text.
        for (layer, copies) in layers.iter().zip(&icons) {
            if copies.is_empty() {
                continue;
            }
            space_apart(build, copies, spacing / 3.0);
            let bounds = copies.iter().filter_map(|id| build.area(id)).reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]);
            if let (Some(on), Some(at)) = (ink(build, layer), bounds) {
                let dy = ((on[1] + on[3]) / 2.0 - (at[1] + at[3]) / 2.0).round();
                for id in copies {
                    build.translate(id, 0.0, dy);
                }
            }
        }
        dividers(build, &group, &layers);
    } else {
        let Some(group) = build.named(None, &["Class"]) else { return };
        let list = levels(&card.oracle_text);
        let (Some(source), Some(stage)) = (build.named(Some(&group), &["Text"]), build.named(Some(&group), &["Stage"])) else { return };
        let mut layers = Vec::new();
        let mut stages = Vec::new();
        for (i, level) in list.iter().enumerate() {
            let id = if i == 0 { Some(source.clone()) } else { duplicate(build, &source, &format!("card-level-{i}")) };
            let Some(id) = id else { continue };
            write(build, &id, &level.text, "card.level");
            layers.push(id);
            if i == 0 {
                continue;
            }
            let copy = if i == 1 { Some(stage.clone()) } else { duplicate(build, &stage, &format!("card-stage-{i}")) };
            let Some(copy) = copy else { continue };
            build.show(&copy);
            if let Some(cost) = build.named(Some(&copy), &["Cost"]) {
                write(build, &cost, &format!("{}:", level.cost), "card.levelCost");
            }
            if let Some(number) = build.named(Some(&copy), &["Level"]) {
                build.write(&number, &plain(&format!("Level {}", level.level)), "card.level", json!({}));
            }
            stages.push(copy);
        }
        if layers.is_empty() {
            return;
        }
        let spaces = (layers.len() - 1) as f64;
        let divider = stages.first().map_or(0.0, |s| build.area(s).map_or(0.0, |a| a[3] - a[1]));
        let total = spaces * (spacing + divider) + spacing * 2.0;
        scale_to_height(build, &layers, (area[3] - area[1]) - total, step);
        let heights: f64 = layers.iter().map(|id| height(build, id)).sum();
        let free = (area[3] - area[1]) - heights;
        spread_gaps(build, &layers, area, free * (spacing / total), free * ((spacing + divider) / total));
        for (i, stage) in stages.iter().enumerate() {
            between(build, stage, &layers[i], &layers[i + 1]);
        }
    }
}

/// A copy of the saga's divider between each pair of chapters.
fn dividers(build: &mut Builder, group: &str, layers: &[String]) {
    let Some(divider) = build.named(Some(group), &["Divider"]) else { return };
    for i in 0..layers.len().saturating_sub(1) {
        let Some(copy) = duplicate(build, &divider, &format!("card-chapter-divider-{i}")) else { continue };
        build.show(&copy);
        between(build, &copy, &layers[i], &layers[i + 1]);
    }
    build.hide(&divider);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saga_chapters_and_class_levels_are_read_as_proxyshop_reads_them() {
        let (reminder, list) = chapters("(As this Saga enters and after your draw step, add a lore counter.)\nI, II \u{2014} Draw a card.\nIII \u{2014} Win.\nAnd more.");
        assert!(reminder.starts_with("(As this Saga"));
        assert_eq!(list, vec![Chapter { icons: vec!["I".into(), "II".into()], text: "Draw a card.".into() }, Chapter { icons: vec!["III".into()], text: "Win.\nAnd more.".into() }]);
        let levels = levels("(Gain the next level as a sorcery to add its ability.)\nYou have hexproof.\n{1}{W}: Level 2\nDraw a card.\n{4}{W}: Level 3\nYou win.");
        assert_eq!(levels.len(), 3);
        assert_eq!(levels[0], Level { cost: String::new(), level: "1".into(), text: "You have hexproof.".into() });
        assert_eq!(levels[2], Level { cost: "{4}{W}".into(), level: "3".into(), text: "You win.".into() });
    }
}
