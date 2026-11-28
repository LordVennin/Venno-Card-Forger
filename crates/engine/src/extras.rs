// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
//
// Ported from Proxyshop src/templates/adventure.py (AdventureMod),
// src/templates/leveler.py (LevelerMod),
// src/templates/mutate.py (MutateMod), src/templates/prototype.py
// (PrototypeMod), src/layouts.py (LevelerLayout, MutateLayout,
// PrototypeLayout) and src/enums/mtg.py (CardTextPatterns.LEVELER,
// CardTextPatterns.PROTOTYPE).

//! The normal frame with a little more: a leveler's level bars, a mutate
//! card's mutate line, a prototype's second cost and power and toughness.

use super::{plain, Builder, Plan};
use crate::classes::Class;
use cardsmith_cards::layout::CardData;
use cardsmith_cards::rules_text::{format_rules_text, strip_reminder_text, RulesFormat};
use cardsmith_core::doc::{FitMode, RichText, VerticalAlign};
use serde_json::json;

/// A leveler's text, split as Proxyshop's LEVELER pattern splits it.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Levels {
    pub level_up: String,
    pub middle_level: String,
    pub middle_pt: String,
    pub middle_text: String,
    pub bottom_level: String,
    pub bottom_pt: String,
    pub bottom_text: String,
}

/// "Level up {cost}\nLEVEL 1-3\n2/3\ntext\nLEVEL 4+\n4/4\ntext"
pub fn leveler(oracle: &str) -> Option<Levels> {
    let lines: Vec<&str> = oracle.split('\n').collect();
    let is_range = |l: &str| l.strip_prefix("LEVEL ").is_some_and(|r| r.split_once('-').is_some_and(|(a, b)| a.chars().all(|c| c.is_ascii_digit()) && b.chars().all(|c| c.is_ascii_digit())));
    let is_plus = |l: &str| l.strip_prefix("LEVEL ").and_then(|r| r.strip_suffix('+')).is_some_and(|n| n.chars().all(|c| c.is_ascii_digit()));
    let is_pt = |l: &str| l.split_once('/').is_some_and(|(a, b)| a.chars().all(|c| c.is_ascii_digit()) && b.chars().all(|c| c.is_ascii_digit()));
    let middle = lines.iter().position(|l| is_range(l))?;
    let bottom = lines.iter().position(|l| is_plus(l))?;
    if middle == 0 || bottom < middle + 3 || bottom + 2 > lines.len() || !is_pt(lines[middle + 1]) || !is_pt(lines[bottom + 1]) {
        return None;
    }
    Some(Levels {
        level_up: lines[..middle].join("\n"),
        middle_level: lines[middle]["LEVEL ".len()..].to_string(),
        middle_pt: lines[middle + 1].to_string(),
        middle_text: lines[middle + 2..bottom].join("\n"),
        bottom_level: lines[bottom]["LEVEL ".len()..].to_string(),
        bottom_pt: lines[bottom + 1].to_string(),
        bottom_text: lines[bottom + 2..].join("\n"),
    })
}

/// A prototype's line, "Prototype {1}{B} — 3/3 (reminder)": its cost and its power and toughness.
pub fn prototype(oracle: &str) -> Option<(String, String, String)> {
    let (first, rest) = oracle.split_once('\n')?;
    let body = first.strip_prefix("Prototype ")?;
    let (cost, after) = body.split_once(" \u{2014} ").or_else(|| body.split_once(" - "))?;
    let pt = after.split_whitespace().next()?;
    Some((cost.to_string(), pt.to_string(), rest.to_string()))
}

/// Settle the rules text and frame layers these classes change. Called after the raster frame.
pub(crate) fn frame(build: &mut Builder, card: &CardData, class: Class, plan: &mut Plan) {
    let text = build.text_group();
    match class {
        Class::Leveler => {
            let group = build.named(text.as_deref(), &["Leveler Text"]);
            plan.rules = build.named(group.as_deref(), &["Rules Text - Level Up"]);
            plan.textbox = build.named(group.as_deref(), &["Textbox Reference - Level Text"]).and_then(|id| build.area(&id));
            plan.pt_layer = build.named(group.as_deref(), &["Top Power / Toughness"]);
            plan.pt_ref = false;
            plan.oracle = leveler(&card.oracle_text).map(|l| l.level_up);
        }
        Class::Mutate => {
            // The first line is the mutate cost, set apart above the rules.
            plan.oracle = Some(card.oracle_text.split_once('\n').map_or(String::new(), |(_, rest)| rest.to_string()));
        }
        Class::Prototype => {
            let Some((cost, _, rest)) = prototype(&card.oracle_text) else { return };
            plan.oracle = Some(rest);
            let color = card.color_identity.first().cloned().unwrap_or_else(|| "Artifact".into());
            let size = if cost.matches('{').count() <= 2 { "2" } else { "3" };
            for path in [vec!["Prototype Textbox", color.as_str()], vec!["Prototype Manabox", "Shape", size], vec!["Prototype Manabox", color.as_str()], vec!["Prototype PT Box", color.as_str()]] {
                match build.named(None, &path) {
                    Some(id) => build.show(&id),
                    None => build.missing(path[0], path[path.len() - 1]),
                }
            }
        }
        _ => {}
    }
}

/// Text in an area, fitted to it and centered, as Proxyshop's `FormattedTextArea`.
fn area_text(build: &mut Builder, id: &str, text: &str, area: Option<[f64; 4]>, format: &RulesFormat, role: &str) {
    let formatted = format_rules_text(text, "", format);
    for symbol in &formatted.unknown_symbols {
        build.warn(format!("The text has a symbol there is no glyph for: {symbol}"));
    }
    let mut more = json!({});
    if let (Some(area), Some(layer)) = (area, build.text(id)) {
        let step = 0.4 * build.doc.dpi / 72.0;
        more = json!({ "box": { "x": layer.bounds.x, "y": area[1], "w": layer.bounds.w, "h": area[3] - area[1] }, "fit": FitMode::ShrinkHeight, "fitStep": step, "verticalAlign": VerticalAlign::Center });
    }
    build.write(id, &RichText { runs: formatted.content.runs, paragraphs: formatted.content.paragraphs }, role, more);
}

/// Write what these classes add to the text.
pub(crate) fn text(build: &mut Builder, card: &CardData, class: Class, format: &RulesFormat, remove_reminder: bool) {
    let text = build.text_group();
    let area = |build: &mut Builder, group: Option<&str>, name: &str| build.named(group, &[name]).and_then(|id| build.area(&id));
    match class {
        Class::Leveler => {
            let Some(levels) = leveler(&card.oracle_text) else {
                build.warn("The rules text does not read as a leveler's (LEVEL x-y / LEVEL z+).".into());
                return;
            };
            let group = build.named(text.as_deref(), &["Leveler Text"]);
            let fields = [("Middle Level", &levels.middle_level), ("Middle Power / Toughness", &levels.middle_pt), ("Bottom Level", &levels.bottom_level), ("Bottom Power / Toughness", &levels.bottom_pt)];
            for (name, value) in fields {
                if let Some(id) = build.named(group.as_deref(), &[name]) {
                    build.write(&id, &plain(value), "card.level", json!({}));
                }
            }
            for (name, reference, value) in [("Rules Text - Levels X-Y", "Textbox Reference - Level X-Y", &levels.middle_text), ("Rules Text - Levels Z+", "Textbox Reference - Levels Z+", &levels.bottom_text)] {
                let value = if remove_reminder { strip_reminder_text(value) } else { value.clone() };
                let at = area(build, group.as_deref(), reference);
                if let Some(id) = build.named(group.as_deref(), &[name]) {
                    area_text(build, &id, &value, at, format, "card.levelRules");
                }
            }
        }
        Class::Mutate => {
            let line = card.oracle_text.split('\n').next().unwrap_or("");
            let line = if remove_reminder { strip_reminder_text(line) } else { line.to_string() };
            let at = area(build, text.as_deref(), "Mutate Reference");
            if let Some(id) = build.named(text.as_deref(), &["Mutate"]) {
                area_text(build, &id, &line, at, format, "card.mutate");
            }
        }
        Class::AdventureVector => {
            let Some(other) = card.other_face.clone() else { return };
            let get = |build: &Builder, name: &str| build.named(text.as_deref(), &[name]);
            let mut cost_left = None;
            if let Some(id) = get(build, "Mana Cost - Adventure") {
                let formatted = format_rules_text(&other.mana_cost, "", format);
                build.write(&id, &RichText { runs: formatted.content.runs, paragraphs: Vec::new() }, "card.adventureMana", json!({}));
                cost_left = build.layout(&id).and_then(|l| l.ink).map(|ink| ink[0]);
            }
            if let Some(id) = get(build, "Card Name - Adventure") {
                // Shrunk to stay clear of the adventure's cost.
                let mut more = json!({});
                if let (Some(right), Some(layer)) = (cost_left, build.text(&id)) {
                    let gap = (build.doc.width as f64 / 3264.0 * 30.0).floor();
                    let left = layer.origin.map_or(layer.bounds.x, |o| o.x) - layer.style.size;
                    if right - gap > left + layer.style.size {
                        more = json!({ "box": { "x": left, "y": layer.bounds.y, "w": right - gap - left, "h": layer.bounds.h }, "fit": "shrinkWidth", "fitStep": 0.4 * build.doc.dpi / 72.0 });
                    }
                }
                build.write(&id, &plain(&other.name), "card.adventureName", more);
            }
            if let Some(id) = get(build, "Typeline - Adventure") {
                build.write(&id, &plain(&other.type_line), "card.adventureType", json!({}));
            }
            let oracle = if remove_reminder { strip_reminder_text(&other.oracle_text) } else { other.oracle_text.clone() };
            let at = area(build, text.as_deref(), "Textbox Reference - Adventure");
            if let Some(id) = get(build, "Rules Text - Adventure") {
                let formatted = format_rules_text(&oracle, &other.flavor_text, &RulesFormat { centered: false, ..format.clone() });
                let mut more = json!({});
                if let (Some(a), Some(layer)) = (at, build.text(&id)) {
                    more = json!({ "box": { "x": layer.bounds.x, "y": a[1], "w": layer.bounds.w, "h": a[3] - a[1] }, "fit": FitMode::ShrinkHeight, "fitStep": 0.4 * build.doc.dpi / 72.0, "verticalAlign": VerticalAlign::Center });
                }
                build.write(&id, &formatted.content, "card.adventureRules", more);
            }
        }
        Class::Prototype => {
            let Some((cost, pt, _)) = prototype(&card.oracle_text) else {
                build.warn("The rules text has no prototype line.".into());
                return;
            };
            if let Some(id) = build.named(text.as_deref(), &["Prototype Mana Cost"]) {
                let formatted = format_rules_text(&cost, "", format);
                build.write(&id, &RichText { runs: formatted.content.runs, paragraphs: Vec::new() }, "card.prototypeCost", json!({}));
            }
            if let Some(id) = build.named(text.as_deref(), &["Prototype Power / Toughness"]) {
                build.write(&id, &plain(&pt), "card.prototypePt", json!({}));
            }
            // Without reminder text the prototype line is just the word, larger (Proxyshop sets it to 9 pt).
            if remove_reminder {
                let color = card.color_identity.first().cloned().unwrap_or_else(|| "Artifact".into());
                let at = build.named(None, &["Prototype Textbox", &color]).and_then(|id| build.area(&id));
                if let Some(id) = build.named(text.as_deref(), &["Prototype Rules Text"]) {
                    if let Some(layer) = build.text(&id) {
                        let mut style = layer.style;
                        style.size = 9.0 * build.doc.dpi / 72.0;
                        build.set(&id, json!({ "style": style }));
                    }
                    area_text(build, &id, "Prototype", at, format, "card.prototype");
                }
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leveler_and_prototype_text_split_as_proxyshop_splits_it() {
        let levels = leveler("Level up {1}{W} ({1}{W}: Put a level counter on this. Level up only as a sorcery.)\nLEVEL 2-6\n3/3\nFirst strike\nLEVEL 7+\n4/4\nDouble strike").unwrap();
        assert_eq!(levels.middle_level, "2-6");
        assert_eq!((levels.middle_pt.as_str(), levels.middle_text.as_str()), ("3/3", "First strike"));
        assert_eq!((levels.bottom_level.as_str(), levels.bottom_pt.as_str(), levels.bottom_text.as_str()), ("7+", "4/4", "Double strike"));
        assert!(levels.level_up.starts_with("Level up"));
        let (cost, pt, rest) = prototype("Prototype {1}{B}{B} \u{2014} 3/3 (You may cast this spell with different mana cost, color, and size.)\nMenace").unwrap();
        assert_eq!((cost.as_str(), pt.as_str(), rest.as_str()), ("{1}{B}{B}", "3/3", "Menace"));
    }
}
