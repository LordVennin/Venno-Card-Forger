// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
//
// Ported from Proxyshop src/templates/planeswalker.py (PlaneswalkerMod and its
// templates), src/layouts.py (PlaneswalkerLayout: pw_size, pw_abilities),
// src/enums/mtg.py (planeswalkers_tall, CardTextPatterns.PLANESWALKER),
// src/helpers/text.py (scale_text_layers_to_height) and
// src/helpers/position.py (spread_layers_over_reference, space_layers_apart,
// clear_reference_vertical_multi, check_reference_overlap).

//! Planeswalkers: each ability is its own text layer with a loyalty icon and a
//! colon beside it. The abilities are shrunk together until they fit the
//! box, spread over it, kept clear of the starting loyalty in the corner, and
//! every other ability sits on a darker band between ragged lines.

use super::stack::{copy_into, duplicate, height, ink, scale_to_height, set_size, spread};
use super::{plain, Builder, Plan};
use crate::classes::Class;
use cardsmith_cards::layout::CardData;
use cardsmith_cards::rules_text::{format_rules_text, RulesFormat};
use cardsmith_core::commands::Edit;
use cardsmith_core::doc::{build::rect_path, Layer, RichText};
use cardsmith_core::tree;
use serde_json::json;

/// Planeswalkers printed with the tall ability box whatever their number of abilities.
const TALL: [&str; 2] = ["Gideon Blackblade", "Comet, Stellar Pup"];

/// One line of a planeswalker's rules text.
#[derive(Clone, Debug, PartialEq)]
pub struct Ability {
    pub text: String,
    /// "+", "-" or "0" for a loyalty ability, with its cost ("+1", "-3", "0").
    pub icon: Option<String>,
    pub cost: String,
}

/// Proxyshop's `pw_abilities`: a line with a colon within its first five characters is a loyalty ability.
pub fn abilities(oracle: &str) -> Vec<Ability> {
    oracle
        .replace('\u{2212}', "-")
        .lines()
        .map(|line| match line.find(": ") {
            Some(at) if at > 0 && at < 5 => Ability { text: line[at + 1..].trim_start().to_string(), icon: Some(line[..1].to_string()), cost: line[..at].to_string() },
            _ => Ability { text: line.to_string(), icon: None, cost: String::new() },
        })
        .collect()
}

/// The group the frame lives in: the short box for three abilities or fewer.
fn size(card: &CardData, abilities: usize) -> u8 {
    if TALL.contains(&card.name.as_str()) || abilities > 3 {
        4
    } else {
        3
    }
}

/// Switch on the planeswalker's frame, and settle where its text layers are.
pub(crate) fn frame(build: &mut Builder, card: &CardData, class: Class) -> Plan {
    let mut plan = Plan::new(build, card);
    let list = abilities(&card.oracle_text);
    let group = build.named(None, &[&format!("pw-{}", size(card, list.len()))]);
    let Some(group) = group else {
        build.warn("The template has no planeswalker frame group (\"pw-3\" or \"pw-4\").".into());
        return plan;
    };
    build.show(&group);
    let f = &card.frame;
    let background = if !card.is_vehicle && f.background == "Vehicle" { "Artifact" } else { f.background.as_str() };
    let borderless = matches!(class, Class::PlaneswalkerBorderless | Class::PlaneswalkerTransformBorderless | Class::PlaneswalkerMdfcBorderless);
    let mut parts = vec![("Name & Title Boxes", f.twins.as_str()), ("Pinlines", f.pinlines.as_str())];
    if !borderless {
        parts.push(("Background", background));
    }
    if !card.color_indicator.is_empty() {
        // Proxyshop picks the dot by the pinlines' colors.
        parts.push(("Color Indicator", f.pinlines.as_str()));
    }
    for (part, key) in parts {
        match build.named(Some(&group), &[part, key]) {
            Some(id) => build.show(&id),
            None => build.missing(part, key),
        }
    }
    let text = build.named(Some(&group), &["Text and Icons"]);
    plan.text_root = text.clone();
    plan.rules = None;
    plan.pt_ref = false;
    plan.textbox = text.as_deref().and_then(|t| build.named(Some(t), &["Textbox Reference"])).and_then(|id| build.area(&id));
    plan.expansion = text.as_deref().and_then(|t| build.named(Some(t), &["Expansion Reference"]));
    // Two-faced planeswalkers keep their name where it is.
    plan.name_shifted = false;
    plan.planeswalker = true;
    plan
}

/// Proxyshop's `check_reference_overlap`: how far above the box's top the text's ink inside the box reaches down (negative when it does).
fn overlap(build: &mut Builder, id: &str, area: [f64; 4]) -> f64 {
    let Some(layout) = build.layout(id) else { return 0.0 };
    let lowest = layout.line_ink.iter().flatten().filter(|ink| ink[2] > area[0] && ink[0] < area[2] && ink[3] > area[1] && ink[1] < area[3]).map(|ink| ink[3].min(area[3])).fold(f64::NAN, f64::max);
    if lowest.is_nan() {
        0.0
    } else {
        area[1] - lowest
    }
}

/// Proxyshop's `clear_reference_vertical_multi`: move the abilities up, or shrink them, until the last clears the starting loyalty.
#[allow(clippy::too_many_arguments)]
fn clear_loyalty(build: &mut Builder, ids: &[String], area: [f64; 4], loyalty: [f64; 4], space: f64, uniform: bool, mut size: f64, step: f64) {
    for _ in 0..200 {
        let movable = ids.len().saturating_sub(1).max(1) as f64;
        let heights: f64 = ids.iter().map(|id| height(build, id)).sum();
        let total_space = (area[3] - area[1]) - heights;
        let last_top = ids.last().and_then(|id| ink(build, id)).map_or(area[3], |a| a[1]);
        let inside = if uniform { total_space / (ids.len() + 1) as f64 } else { ((total_space - space) - (area[3] - last_top)) / movable };
        let leftover = (inside - space) * movable;
        let delta = overlap(build, ids.last().expect("abilities"), loyalty);
        if delta >= 0.0 {
            return;
        }
        let rest = &ids[1..];
        let total_move: f64 = (0..rest.len()).map(|n| delta.abs() * ((rest.len() - n) as f64 / rest.len() as f64)).sum();
        if total_move < leftover {
            // Shift them up, the lowest most.
            for (n, id) in rest.iter().rev().enumerate() {
                build.translate(id, 0.0, delta * ((rest.len() - n) as f64 / rest.len() as f64));
            }
            return;
        }
        size -= step;
        set_size(build, ids, size);
        spread(build, ids, area, if uniform { None } else { Some(space) }, false);
    }
}

/// Write the abilities and the starting loyalty, place them, and lay the bands between them.
pub(crate) fn text(build: &mut Builder, card: &CardData, plan: &Plan, format: &RulesFormat) {
    if !plan.planeswalker {
        return;
    }
    let Some(loyalty_group) = build.named(None, &["Loyalty Graphics"]) else {
        build.warn("The template has no \"Loyalty Graphics\" group.".into());
        return;
    };
    let get = |build: &Builder, name: &str| build.named(Some(&loyalty_group), &[name]);
    let (ability_text, static_text, colon_text) = (get(build, "Ability Text"), get(build, "Static Text"), get(build, "Colon"));
    let scale = build.doc.width as f64 / 3264.0;

    // ---- one layer per ability ---------------------------------------------------------

    let mut layers: Vec<String> = Vec::new();
    let mut icons: Vec<Option<(String, String)>> = Vec::new();
    for (i, ability) in abilities(&card.oracle_text).iter().enumerate() {
        let source = if ability.icon.is_some() { &ability_text } else { &static_text };
        let Some(source) = source.clone() else { continue };
        let Some(id) = duplicate(build, &source, &format!("card-ability-{i}")) else { continue };
        let formatted = format_rules_text(&ability.text, "", format);
        for symbol in &formatted.unknown_symbols {
            build.warn(format!("An ability has a symbol there is no glyph for: {symbol}"));
        }
        build.write(&id, &RichText { runs: formatted.content.runs, paragraphs: formatted.content.paragraphs }, "card.ability", json!({}));
        layers.push(id);
        // The loyalty icon with its cost, and the colon after it.
        let icon = ability.icon.as_deref().and_then(|icon| {
            let template = get(build, icon).or_else(|| get(build, "0"))?;
            let copy = duplicate(build, &template, &format!("card-ability-{i}-icon"))?;
            build.show(&copy);
            if let Some(cost) = build.named(Some(&copy), &["Cost"]) {
                build.write(&cost, &plain(&ability.cost), "card.loyaltyCost", json!({}));
            }
            let colon = colon_text.as_deref().and_then(|c| duplicate(build, c, &format!("card-ability-{i}-colon")))?;
            build.show(&colon);
            Some((copy, colon))
        });
        icons.push(icon);
    }

    // ---- the starting loyalty ----------------------------------------------------------

    let starting = build.named(Some(&loyalty_group), &["Starting Loyalty"]);
    match (&starting, card.loyalty.is_empty()) {
        (Some(group), false) => {
            if let Some(text) = build.named(Some(group), &["Text"]) {
                build.write(&text, &plain(&card.loyalty), "card.loyalty", json!({}));
            }
        }
        (Some(group), true) => build.hide(group),
        _ => {}
    }
    if layers.is_empty() {
        return;
    }

    // ---- fit and place -----------------------------------------------------------------

    let Some(area) = plan.textbox else {
        build.warn("The planeswalker frame has no textbox reference.".into());
        return;
    };
    let space = (64.0 * scale).floor();
    let room = (area[3] - area[1]) - space * (layers.len() + 1) as f64;
    let size = scale_to_height(build, &layers, room, 0.4 * build.doc.dpi / 72.0);
    let uniform = layers.len() < 3 || card.loyalty.is_empty();
    spread(build, &layers, area, if uniform { None } else { Some(space) }, true);
    let loyalty_area = (!card.loyalty.is_empty()).then(|| get(build, "Loyalty Reference")).flatten().and_then(|id| build.area(&id));
    if let Some(loyalty) = loyalty_area {
        let size = size.or_else(|| build.text(&layers[0]).map(|t| t.style.size)).unwrap_or(10.0);
        clear_loyalty(build, &layers, area, loyalty, space, uniform, size, 0.2 * build.doc.dpi / 72.0);
    }
    // Each colon centered on its ability's ink, and its icon moved with it.
    for (id, icon) in layers.iter().zip(&icons) {
        let Some((icon, colon)) = icon else { continue };
        if let (Some(text), Some(mark)) = (ink(build, id), ink(build, colon)) {
            let dy = ((text[1] + text[3]) / 2.0 - (mark[1] + mark[3]) / 2.0).round();
            build.translate(colon, 0.0, dy);
            build.translate(icon, 0.0, dy);
        }
    }

    // ---- bands between the abilities ---------------------------------------------------

    ragged_lines(build, plan, &layers);
}

/// Proxyshop's `pw_ability_mask`: ragged lines between the abilities, every other gap filled dark.
fn ragged_lines(build: &mut Builder, plan: &Plan, layers: &[String]) {
    let Some(root) = plan.text_root.as_deref().and_then(|t| build.parent_of(t)) else { return };
    let Some(lines_group) = build.named(Some(&root), &["Textbox", "Ability Dividers", "Ragged Lines"]) else { return };
    let masks = build.named(None, &["Masks"]);
    let (top, bottom) = (build.named(masks.as_deref(), &["Top"]), build.named(masks.as_deref(), &["Bottom"]));
    let (Some(top), Some(bottom)) = (top, bottom) else { return };
    // Lines in pairs: a top line, then a bottom line, then a new pair.
    let mut pairs: Vec<Vec<String>> = Vec::new();
    for i in 0..layers.len().saturating_sub(1) {
        let source = if pairs.last().is_some_and(|p| p.len() == 1) { &bottom } else { &top };
        let Some(line) = copy_into(build, source, &lines_group, &format!("card-ragged-{i}")) else { continue };
        // Midway between the two abilities it separates.
        if let (Some(above), Some(below), Some(at)) = (ink(build, &layers[i]), ink(build, &layers[i + 1]), build.area(&line)) {
            let target = above[3] + (below[1] - above[3]) / 2.0;
            build.translate(&line, 0.0, target - (at[1] + at[3]) / 2.0);
        }
        match pairs.last_mut() {
            Some(pair) if pair.len() == 1 => pair.push(line),
            _ => pairs.push(vec![line]),
        }
    }
    // Dark between each top line and the bottom line after it, or the foot of the card.
    for (i, pair) in pairs.iter().enumerate() {
        let Some(upper) = build.area(&pair[0]) else { continue };
        let lower = pair.get(1).and_then(|id| build.area(id)).map_or(build.doc.height as f64, |a| a[1]) + 1.0;
        let path = rect_path(upper[0] - 200.0, upper[3] - 1.0, upper[2] - upper[0] + 400.0, lower - upper[3] + 1.0);
        let layer = json!({ "kind": "shape", "id": format!("card-ragged-fill-{i}"), "name": "Ability band", "visible": true, "opacity": 1, "blend": "normal", "clip": false, "path": { "d": path }, "fill": { "type": "solid", "color": [0, 0, 0, 1] } });
        let at = tree::locate(&build.doc, &pair[0]).and_then(|p| p.last().copied()).unwrap_or(0);
        if let Ok(layer) = serde_json::from_value::<Layer>(layer) {
            build.edit(Edit::AddLayer { parent: lines_group.clone(), layer, index: Some(at) });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abilities_split_into_loyalty_and_static_lines() {
        let text = "+1: Draw a card.\n\u{2212}3: Destroy target creature.\nCreatures you control get +1/+1.\n0: Untap it.";
        let list = abilities(text);
        assert_eq!(list[0], Ability { text: "Draw a card.".into(), icon: Some("+".into()), cost: "+1".into() });
        assert_eq!(list[1], Ability { text: "Destroy target creature.".into(), icon: Some("-".into()), cost: "-3".into() });
        assert_eq!(list[2], Ability { text: "Creatures you control get +1/+1.".into(), icon: None, cost: String::new() });
        assert_eq!(list[3].icon.as_deref(), Some("0"));
        // "−X:" is a loyalty ability too; a long line with a colon later on is not.
        assert_eq!(abilities("\u{2212}X: Deal X damage.")[0].cost, "-X");
        assert_eq!(abilities("Whenever you cast a spell: draw.")[0].icon, None);
    }
}
