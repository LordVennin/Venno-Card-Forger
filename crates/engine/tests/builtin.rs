//! Cardsmith's own templates (`templates/builtin`, made by `tools/builtin-templates.ts`): every
//! kind of card the normal frames draw is built on each, with nothing missing.

use cardsmith_cards::layout::{card_data, CardInput};
use cardsmith_core::commands::apply;
use cardsmith_core::text::Fonts;
use cardsmith_engine::{build_card, Options, Template};
use serde_json::{json, Value};
use std::path::PathBuf;

const FONT: &[u8] = include_bytes!("../../core/tests/fixtures/blocks.ttf");
const TEMPLATES: [&str; 5] = ["cardsmith-normal", "cardsmith-fullart", "cardsmith-extended", "cardsmith-classic", "cardsmith-classic-extended"];

fn template(id: &str) -> Template {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../templates/builtin").join(id);
    let read = |name: &str| std::fs::read_to_string(dir.join(name)).unwrap_or_else(|e| panic!("{id}/{name}: {e} (run tools/builtin-templates.ts)"));
    Template::from_json(&read("doc.json"), &read("manifest.json")).unwrap()
}

fn card(more: Value) -> cardsmith_cards::layout::CardData {
    let mut data = json!({ "object": "card", "layout": "normal", "name": "Test", "mana_cost": "{1}{G}", "type_line": "Creature — Elf", "oracle_text": "Flying", "flavor_text": "Words.", "power": "2", "toughness": "2", "colors": ["G"], "color_identity": ["G"], "set": "tst", "collector_number": "7", "rarity": "rare", "artist": "Someone", "lang": "en" });
    data.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
    card_data(&data, &CardInput { name: data["name"].as_str().unwrap().into(), ..CardInput::default() })
}

#[test]
fn every_kind_of_normal_card_builds_on_each_builtin_template() {
    let mut fonts = Fonts::new();
    fonts.add(FONT.to_vec()).unwrap();
    let cards = [
        ("mono creature", json!({})),
        ("legendary", json!({ "type_line": "Legendary Creature — Elf", "mana_cost": "{U}", "colors": ["U"], "color_identity": ["U"] })),
        ("gold", json!({ "mana_cost": "{B}{G}", "colors": ["B", "G"], "color_identity": ["B", "G"], "type_line": "Enchantment", "power": null, "toughness": null })),
        ("hybrid", json!({ "mana_cost": "{G/W}", "colors": ["G", "W"], "color_identity": ["G", "W"], "type_line": "Instant", "power": null, "toughness": null })),
        ("land", json!({ "mana_cost": "", "colors": [], "color_identity": ["B", "R"], "type_line": "Land", "oracle_text": "{T}: Add {B} or {R}.", "power": null, "toughness": null })),
        ("vehicle", json!({ "mana_cost": "{4}", "colors": [], "color_identity": [], "type_line": "Artifact — Vehicle", "power": "3", "toughness": "3" })),
        ("indicator", json!({ "mana_cost": "", "colors": ["G"], "color_indicator": ["G"], "type_line": "Land Creature — Forest Dryad", "power": "1", "toughness": "1" })),
    ];
    for id in TEMPLATES {
        let template = template(id);
        for (case, more) in &cards {
            let built = build_card(&template, &card(more.clone()), &fonts, &Options { font_italic: "Blocks-Regular".into(), ..Options::default() }).unwrap_or_else(|e| panic!("{id} / {case}: {e}"));
            // Font warnings aside (the test font stands in for every face), nothing is missing.
            let missing: Vec<&String> = built.warnings.iter().filter(|w| !w.contains("font")).collect();
            assert!(missing.is_empty(), "{id} / {case}: {missing:?}");
            let mut doc = template.doc.clone();
            apply(&mut doc, &built.edit).unwrap_or_else(|e| panic!("{id} / {case}: {e}"));
        }
    }
}
