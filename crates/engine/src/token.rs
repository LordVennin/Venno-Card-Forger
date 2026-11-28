// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
//
// Ported from Proxyshop src/templates/token.py (TokenTemplate) and
// src/templates/planar.py (PlanarTemplate).

//! Tokens (the "Chilli Token" template) and planes.

use super::{Builder, Plan};
use crate::classes::Class;
use cardsmith_cards::layout::CardData;
use cardsmith_cards::rules_text::{format_rules_text, RulesFormat};
use cardsmith_core::doc::RichText;
use serde_json::json;

/// Which textbox a token uses: none, one line, or the full box.
fn token_box(oracle: &str, flavor: &str) -> &'static str {
    let mut size = "One Line";
    if oracle.is_empty() && flavor.is_empty() {
        size = "None";
    }
    if (!oracle.is_empty() && !flavor.is_empty()) || oracle.contains('\n') || flavor.contains('\n') || oracle.chars().count() > 50 {
        size = "Full";
    }
    size
}

/// The token's frame by legendary and creature, its textbox, and where its text goes.
pub(crate) fn frame(build: &mut Builder, card: &CardData, class: Class) -> Plan {
    let mut plan = Plan::new(build, card);
    if class == Class::Planar {
        return planar_frame(build, card, plan);
    }
    let path = ["Frame", if card.is_legendary { "Legendary" } else { "Non-Legendary" }, if card.is_creature { "Creature" } else { "Non-Creature" }, card.frame.pinlines.as_str()];
    match build.named(None, &path) {
        Some(id) => build.show(&id),
        None => build.missing(path[2], path[3]),
    }
    let size = token_box(&card.oracle_text, &card.flavor_text);
    let textbox = build.named(None, &["Textbox", size]);
    if let Some(group) = &textbox {
        build.show(group);
    }
    plan.rules = match size {
        "Full" => build.named(textbox.as_deref(), &[if card.is_creature { "Rules Text - Creature" } else { "Rules Text - Noncreature" }]),
        "One Line" => build.named(textbox.as_deref(), &["Rules Text"]),
        _ => None,
    };
    plan.textbox = build.named(textbox.as_deref(), &["Textbox Reference"]).and_then(|id| build.area(&id));
    plan.type_layer = build.named(textbox.as_deref(), &["Typeline"]);
    plan.pt_ref = false;
    plan.rules_centered = true;
    plan.rules_color = Some([1.0, 1.0, 1.0, 1.0]);
    plan.rules_one_line = size == "One Line";
    plan.expansion = None;
    plan.token = textbox;
    // A creature's textbox is cut for the P/T.
    if card.is_creature {
        if let Some(group) = build.named(None, &["Textbox"]) {
            build.enable_vector_mask(&group);
        }
    }
    plan
}

/// Centre a layer's ink in an area, across or both ways.
fn center(build: &mut Builder, id: &str, area: [f64; 4], vertically: bool) {
    let Some(ink) = build.layout(id).and_then(|l| l.ink) else { return };
    let dx = ((area[0] + area[2]) / 2.0 - (ink[0] + ink[2]) / 2.0).round();
    let dy = if vertically { ((area[1] + area[3]) / 2.0 - (ink[1] + ink[3]) / 2.0).round() } else { 0.0 };
    build.translate(id, dx, dy);
}

/// After the usual text steps: the token's name fitted and centered on its plate, the type line and rules centered.
pub(crate) fn text(build: &mut Builder, card: &CardData, plan: &Plan) {
    let Some(group) = plan.token.clone() else { return };
    let text = build.text_group();
    let reference = build.named(text.as_deref(), &[if card.is_legendary { "Name Reference Legendary" } else { "Name Reference Non-Legendary" }]).and_then(|id| build.area(&id));
    let name = build.bound(&build.template.bindings.text, "name");
    if let (Some(name), Some(area)) = (&name, reference) {
        if let Some(layer) = build.text(name) {
            let step = 0.4 * build.doc.dpi / 72.0;
            build.set(name, json!({ "box": { "x": area[0], "y": layer.bounds.y, "w": area[2] - area[0], "h": layer.bounds.h }, "fit": "shrinkWidth", "fitStep": step }));
        }
        center(build, name, area, true);
    }
    let type_reference = build.named(Some(&group), &["Typeline Reference"]).and_then(|id| build.area(&id));
    if let (Some(id), Some(area)) = (&plan.type_layer, type_reference) {
        center(build, id, area, false);
    }
    if let (Some(id), Some(area)) = (&plan.rules, plan.textbox) {
        center(build, id, area, false);
    }
}

/// A plane: one background, and its static and chaos abilities.
fn planar_frame(_build: &mut Builder, _card: &CardData, mut plan: Plan) -> Plan {
    plan.rules = None;
    plan.pt_ref = false;
    plan.planar = true;
    // The type line is centered: it is left as it is rather than fitted against the symbol.
    plan.type_unfitted = true;
    plan
}

/// A plane's abilities: everything to the last line is static, the last line is the chaos ability. A phenomenon has only the first.
pub(crate) fn planar_text(build: &mut Builder, card: &CardData, plan: &Plan, format: &RulesFormat) {
    if !plan.planar {
        return;
    }
    let text = build.text_group();
    let write = |build: &mut Builder, name: &str, value: &str| {
        if let Some(id) = build.named(text.as_deref(), &[name]) {
            let formatted = format_rules_text(value, "", format);
            build.write(&id, &RichText { runs: formatted.content.runs, paragraphs: formatted.content.paragraphs }, "card.rules", json!({}));
        }
    };
    if card.type_line == "Phenomenon" || !card.oracle_text.contains('\n') {
        write(build, "Static Ability", &card.oracle_text);
        if let Some(group) = build.named(None, &["Textbox"]) {
            build.enable_mask(&group);
        }
        for name in ["Chaos Symbol", "Chaos Ability"] {
            if let Some(id) = build.named(text.as_deref(), &[name]) {
                build.hide(&id);
            }
        }
    } else {
        let (stat, chaos) = card.oracle_text.rsplit_once('\n').expect("checked for a line break");
        write(build, "Static Ability", stat);
        write(build, "Chaos Ability", chaos);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tokens_textbox_follows_how_much_text_it_has() {
        assert_eq!(token_box("", ""), "None");
        assert_eq!(token_box("Flying", ""), "One Line");
        assert_eq!(token_box("When this creature dies, each opponent loses one life and you gain one life.", ""), "Full");
        assert_eq!(token_box("Flying", "Some flavor."), "Full");
    }
}
