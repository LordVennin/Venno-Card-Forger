//! A card being made in an open document.
//!
//! [`build_card`](crate::build_card) turns a pristine template into a card.
//! In the editor the card is built again and again as its fields change, in a
//! document that has a history and that the user may have touched. The
//! workbench does that: each build is one undoable step that takes the
//! previous build out and puts the new one in, and a fill that arrives later
//! (they take seconds to make) is added only if the card it was made for is
//! still the one showing.
//!
//! Which build is showing is written in the document itself (`card._build`),
//! so undo and redo need no bookkeeping here.

use crate::{build_card, svg, Art, ArtFit, ArtSpace, FillPlan, Options, Template};
use cardsmith_cards::layout::{card_data, process_card_data, CardData, CardInput};
use cardsmith_core::commands::{apply, Edit};
use cardsmith_core::doc::Doc;
use cardsmith_core::render::decode_image;
use cardsmith_core::session::Session;
use cardsmith_core::tree;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;

/// What to build: the card, and what the engine cannot work out from it.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct BuildRequest {
    /// Where the art's file is, for whoever makes fills from it. The engine does
    /// not read it; it is kept with the card so a reopened one still knows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub art_path: Option<String>,
    /// The card, ready for the engine...
    #[serde(default)]
    pub card: Option<CardData>,
    /// ...or Scryfall's JSON for it (as looked up, or as edited in the card
    /// form), from which the card is read here, so that the frame follows
    /// whatever was changed. `name` says which face of a two-faced card.
    #[serde(default)]
    pub scryfall: Option<Value>,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub artist: String,
    #[serde(default)]
    pub creator: String,
    /// The set symbol as SVG text, already the one for the card's rarity.
    #[serde(default)]
    pub symbol_svg: Option<String>,
    /// A basic land's land-type symbol as SVG text.
    #[serde(default)]
    pub watermark_svg: Option<String>,
    #[serde(default)]
    pub set_size: Option<u32>,
    /// Whether the card's text casts a shadow; left out, the template decides.
    #[serde(default)]
    pub text_shadows: Option<bool>,
    /// Which of the template's looks ("Fullart", "Stargazing"); left out, the first that draws the card.
    #[serde(default)]
    pub style: Option<String>,
    #[serde(default)]
    pub remove_flavor: bool,
    #[serde(default)]
    pub remove_reminder: bool,
    #[serde(default)]
    pub hide_flavor_divider: bool,
    #[serde(default)]
    pub vertical_fullart: bool,
    /// Credit lines written by hand, whole, by the role of the layer they go in ("card.collector", "card.legal", "card.artist").
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub lines: BTreeMap<String, String>,
}

/// Where the art sits and what of it to trust, for whoever makes the fill.
#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FillInfo {
    /// The art's image, to make the fill from.
    pub art_asset: String,
    pub art_position: (f64, f64),
    pub art_scale: f64,
    pub canvas: (u32, u32),
    pub keep: [f64; 4],
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    /// Names this build, or for [`Workbench::fit_fill`] the art's new place. Give it back with the fill made for it.
    pub build: u64,
    pub warnings: Vec<String>,
    /// Present when the art leaves space that should be filled.
    pub fill: Option<FillInfo>,
    /// The art sits exactly where it did, so the fill already made for it was
    /// kept and no new one is needed (unless a different one is wanted).
    pub fill_kept: bool,
    /// The credit lines the card shows (collector number, set and artist), each as one line
    /// of text to edit whole; give an edited one back in [`BuildRequest::lines`].
    #[serde(default)]
    pub lines: Vec<CreditLine>,
    /// The text layers drawn from the card's fields, for typing them on the card.
    #[serde(default)]
    pub texts: Vec<crate::TextSource>,
}

/// A credit line on the card, as the user edits it.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct CreditLine {
    /// The role of its layer: "card.collector", "card.legal", "card.artist" or "card.set".
    pub role: String,
    /// The layer's name in the template.
    pub name: String,
    /// The line as plain text, the artist's brush written as [`crate::BRUSH`].
    pub text: String,
}

const CREDIT_ROLES: [&str; 4] = ["card.collector", "card.legal", "card.artist", "card.set"];

/// The credit lines showing in a document, top to bottom as the layers list has them.
fn credit_lines(doc: &Doc, symbol_font: &str) -> Vec<CreditLine> {
    let mut lines = Vec::new();
    fn walk(group: &cardsmith_core::doc::GroupLayer, symbol_font: &str, lines: &mut Vec<CreditLine>) {
        for layer in group.children.iter().rev().filter(|l| l.base().visible) {
            match layer {
                cardsmith_core::doc::Layer::Group(g) => walk(g, symbol_font, lines),
                cardsmith_core::doc::Layer::Text(t) => {
                    if let Some(role) = t.base.role.as_deref().filter(|r| CREDIT_ROLES.contains(r)) {
                        lines.push(CreditLine { role: role.to_string(), name: t.base.name.clone(), text: crate::credit_text(&t.content, symbol_font) });
                    }
                }
                _ => {}
            }
        }
    }
    walk(&doc.root, symbol_font, &mut lines);
    lines
}

pub struct Workbench {
    template: Template,
    art: Option<Art>,
    /// How to take each build out again, and what its art has to cover.
    inverses: BTreeMap<u64, Edit>,
    spaces: BTreeMap<u64, ArtSpace>,
    /// The fill each build or move of the art asked for, by the number reported with it.
    plans: BTreeMap<u64, FillPlan>,
    /// The document as each recent build left it, to tell afterwards what was changed by hand.
    built: BTreeMap<u64, Doc>,
    next: u64,
}

const FILL_LAYER: &str = "card-fill";

impl Workbench {
    pub fn new(template: Template) -> Workbench {
        Workbench { template, art: None, inverses: BTreeMap::new(), spaces: BTreeMap::new(), plans: BTreeMap::new(), built: BTreeMap::new(), next: 1 }
    }

    /// The document to open a session with: the template as imported.
    pub fn doc(&self) -> Doc {
        self.template.doc.clone()
    }

    /// The looks the template offers ("Normal", "Fullart", "Stargazing"); one or none means there is nothing to choose.
    pub fn styles(&self) -> Vec<String> {
        crate::classes::styles(&self.template.file).iter().map(|s| s.name.to_string()).collect()
    }

    pub fn template_id(&self) -> &str {
        &self.template.id
    }

    /// The build showing in a document, if any.
    fn showing(doc: &Doc) -> Option<u64> {
        doc.card.as_ref()?.get("_build")?.as_u64()
    }

    /// Use this picture as the card's art from the next build on. Returns its size.
    pub fn set_art(&mut self, session: &mut Session, bytes: Vec<u8>) -> Result<(u32, u32), String> {
        let image = decode_image(&bytes).ok_or("That file is not a picture this app can read (PNG, JPEG or WebP).")?;
        let id = format!("card-art-{}", self.next);
        self.next += 1;
        // Each picture gets its own asset, so undoing to a card built with an earlier one shows that one.
        session.stash_asset(&id, bytes);
        let size = (image.w as u32, image.h as u32);
        self.art = Some(Art { path: format!("assets/{id}.png"), asset: id, width: size.0, height: size.1 });
        Ok(size)
    }

    pub fn clear_art(&mut self) {
        self.art = None;
    }

    /// The card a request describes and the choices that go with it.
    fn prepare(&self, request: &BuildRequest) -> Result<(CardData, Options), String> {
        let card = match (&request.card, &request.scryfall) {
            (Some(card), _) => card.clone(),
            (None, Some(scryfall)) => {
                let name = if request.name.is_empty() { scryfall["name"].as_str().unwrap_or_default().split(" // ").next().unwrap_or_default().to_string() } else { request.name.clone() };
                // Settled again in case it came straight from Scryfall (a pasted card); settling is safe to repeat.
                let mut scryfall = scryfall.clone();
                process_card_data(&mut scryfall, &name, &mut |_| None);
                card_data(&scryfall, &CardInput { name, artist: request.artist.clone(), creator: request.creator.clone() })
            }
            (None, None) => return Err("There is no card to build.".into()),
        };
        let read = |svg: &Option<String>| svg.as_deref().and_then(|text| svg::parse_svg(text).ok());
        let options = Options {
            flavor_divider: !request.hide_flavor_divider,
            remove_flavor: request.remove_flavor,
            remove_reminder: request.remove_reminder,
            vertical_fullart: request.vertical_fullart,
            art: self.art.clone(),
            symbol: read(&request.symbol_svg),
            basic_watermark: read(&request.watermark_svg),
            set_size: request.set_size,
            text_shadows: request.text_shadows,
            style: request.style.clone(),
            lines: request.lines.clone(),
            ..Options::default()
        };
        Ok((card, options))
    }

    /// Take up a card that was built in an earlier session and saved: the
    /// document open in `session` must be one this template's card was built
    /// into. The build it records is made again from the bare template, which
    /// tells what the engine did from what was changed by hand since, so the
    /// card's fields can be edited as before and hand changes are kept.
    /// Returns the request the card was built from, for the card form.
    pub fn resume(template: Template, session: &Session) -> Result<(Workbench, BuildRequest), String> {
        let doc = session.doc();
        let noted = doc.card.as_ref().ok_or("This document is not a card built on a template.")?;
        let build = noted.get("_build").and_then(Value::as_u64).ok_or("This card was saved before cards kept a record of how they were built.")?;
        let request: BuildRequest = noted.get("_request").cloned().ok_or("This card was saved before cards kept a record of how they were built.".to_string()).and_then(|r| serde_json::from_value(r).map_err(|e| e.to_string()))?;
        let mut bench = Workbench::new(template);
        // The art is whatever picture the card's art layer shows.
        if let Some(cardsmith_core::doc::Layer::Art(art)) = tree::find(doc, "card-art") {
            if let Some((id, asset)) = art.asset.as_ref().and_then(|id| doc.assets.get(id).map(|a| (id, a))) {
                bench.art = Some(Art { asset: id.clone(), path: asset.path.clone(), width: asset.width.unwrap_or(1), height: asset.height.unwrap_or(1) });
            }
        }
        let (card, options) = bench.prepare(&request)?;
        let built = build_card(&bench.template, &card, session.fonts(), &options)?;
        let mut scratch = bench.template.doc.clone();
        let inverse = apply(&mut scratch, &built.edit).map_err(|e| e.to_string())?;
        bench.inverses.insert(build, inverse);
        bench.built.insert(build, scratch);
        if let Some(space) = built.space {
            bench.spaces.insert(build, space);
        }
        // Past every number already used for a build or a picture in this document.
        let used = doc.assets.keys().filter_map(|id| id.rsplit('-').next()?.parse::<u64>().ok()).max().unwrap_or(0);
        bench.next = build.max(used) + 1;
        Ok((bench, request))
    }

    /// Build the card into the session's document as one undoable step,
    /// replacing the build that is showing, if one is.
    pub fn build(&mut self, session: &mut Session, request: &BuildRequest) -> Result<Report, String> {
        let (card, options) = self.prepare(request)?;
        let built = build_card(&self.template, &card, session.fonts(), &options)?;
        let mut warnings = built.warnings;
        let texts = built.sources;
        if request.symbol_svg.is_some() && options.symbol.is_none() {
            warnings.push("The set symbol could not be read, so the card has none.".into());
        }

        // The engine's edit is always made from the bare template, so what takes it out
        // again is what undoes it there. Layers added by hand are not touched by either.
        let mut scratch = self.template.doc.clone();
        let inverse = apply(&mut scratch, &built.edit).map_err(|e| e.to_string())?;

        let build = self.next;
        self.next += 1;
        let mut edits = Vec::new();
        let showing = Self::showing(session.doc());
        let fill_now = tree::find(session.doc(), FILL_LAYER).cloned();
        if let Some(inverse) = showing.and_then(|n| self.inverses.get(&n)) {
            // The fill was added after the build it belongs to, so it comes out first.
            if fill_now.is_some() {
                edits.push(Edit::RemoveLayer { id: FILL_LAYER.into() });
            }
            edits.push(inverse.clone());
        } else if showing.is_some() {
            return Err("This document holds a card built in an earlier session. Open its template again to change the card.".into());
        }
        edits.push(built.edit);
        // What was changed by hand on the card's layers since the last build (the art dragged
        // somewhere, a text restyled, a layer hidden) is put back on top of the new build,
        // wherever the new build did not itself change the same thing.
        if let Some(before) = showing.and_then(|n| self.built.get(&n)) {
            edits.extend(by_hand(before, session.doc(), &scratch));
        }
        // Where the art ends up, hand moves included, says what fill the card needs. A fill made
        // for art in that same place is still right (typing in the rules box must not make it
        // again): it comes out with the old build and goes straight back in. So does any fill
        // while the art is turned, which fills are not worked out for.
        let mut after = session.doc().clone();
        apply(&mut after, &Edit::Batch { edits: edits.clone() }).map_err(|e| format!("The card could not be rebuilt, because a layer it sets was changed by hand ({e}). Undo that change, or open the template again."))?;
        let fit = built.space.as_ref().map_or(ArtFit::Unknown, |space| space.fit(&after));
        let kept = fill_now.filter(|layer| match &fit {
            ArtFit::Fill(plan) => FillPlan::made_for(layer) == Some(&plan.record()),
            ArtFit::Unknown => built.space.is_some(),
            ArtFit::Covered => false,
        });
        let fill_kept = kept.is_some();
        if let (Some(layer), Some((parent, index))) = (kept, crate::beneath_art(&after)) {
            edits.push(Edit::AddLayer { parent, layer, index: Some(index) });
        }
        let mut noted = serde_json::to_value(&card).map_err(|e| e.to_string())?;
        noted["_build"] = json!(build);
        // How it was built, so a saved card can be taken up again.
        noted["_request"] = serde_json::to_value(request).map_err(|e| e.to_string())?;
        edits.push(Edit::SetDocProps { props: json!({ "card": noted }).as_object().cloned().unwrap_or_default() });

        let label = if showing.is_some() { format!("Update {}", card.name) } else { format!("Build {}", card.name) };
        session.execute(Edit::Batch { edits }, &label).map_err(|e| format!("The card could not be rebuilt, because a layer it sets was changed by hand ({e}). Undo that change, or open the template again."))?;
        self.inverses.insert(build, inverse);
        self.built.insert(build, scratch);
        // Enough to step back through a long run of edits; older builds are simply rebuilt plainly.
        while self.built.len() > 24 {
            self.built.pop_first();
        }
        if let Some(space) = built.space {
            self.spaces.insert(build, space);
        }
        let fill = match fit {
            ArtFit::Fill(plan) => Some(self.remember(build, plan)),
            _ => None,
        };
        let lines = credit_lines(session.doc(), &options.font_symbol);
        Ok(Report { build, warnings, fill, fill_kept, lines, texts })
    }

    /// Keep a plan under the number reported with it, for when its fill arrives.
    fn remember(&mut self, key: u64, plan: FillPlan) -> FillInfo {
        let info = FillInfo { art_asset: plan.art_asset.clone(), art_position: plan.art_position, art_scale: plan.art_scale, canvas: plan.canvas, keep: plan.keep };
        self.plans.insert(key, plan);
        // Fills take seconds; plans older than a good many moves of the art are not waited for.
        while self.plans.len() > 64 {
            self.plans.pop_first();
        }
        info
    }

    /// The credit lines the card in a session shows, as a build reports them.
    pub fn credit_lines(&self, session: &Session) -> Vec<CreditLine> {
        credit_lines(session.doc(), &Options::default().font_symbol)
    }

    /// The art was moved, scaled or swapped by hand: work out what it now
    /// leaves uncovered. When it leaves something, the report says what to
    /// fill (unless the fill there was made for art in this very place), and
    /// the fill is made and added as for a build; the one there stays until
    /// then. When it covers everything again, the fill and the art's mask are
    /// taken away, as one undoable step. None when the document holds no card
    /// built here, or the art is turned.
    pub fn fit_fill(&mut self, session: &mut Session) -> Result<Option<Report>, String> {
        let Some(showing) = Self::showing(session.doc()) else { return Ok(None) };
        let Some(space) = self.spaces.get(&showing) else { return Ok(None) };
        match space.fit(session.doc()) {
            ArtFit::Unknown => Ok(None),
            ArtFit::Covered => {
                let mut edits = Vec::new();
                if tree::find(session.doc(), FILL_LAYER).is_some() {
                    edits.push(Edit::RemoveLayer { id: FILL_LAYER.into() });
                }
                if tree::find(session.doc(), "card-art").is_some_and(|art| art.base().vector_mask.is_some()) {
                    edits.push(Edit::SetLayerProps { id: "card-art".into(), props: json!({ "vectorMask": null }).as_object().cloned().unwrap_or_default() });
                }
                if !edits.is_empty() {
                    session.execute(Edit::Batch { edits }, "Remove the fill").map_err(|e| e.to_string())?;
                }
                Ok(Some(Report { build: showing, warnings: Vec::new(), fill: None, fill_kept: false, lines: Vec::new(), texts: Vec::new() }))
            }
            ArtFit::Fill(plan) => {
                let fill_kept = tree::find(session.doc(), FILL_LAYER).and_then(FillPlan::made_for) == Some(&plan.record());
                let key = self.next;
                self.next += 1;
                let info = self.remember(key, plan);
                Ok(Some(Report { build: key, warnings: Vec::new(), fill: Some(info), fill_kept, lines: Vec::new(), texts: Vec::new() }))
            }
        }
    }

    /// Add a finished fill (PNG bytes of the whole card area) for a build, on
    /// its own layer beneath the art. Returns false, changing nothing, when
    /// that build is no longer the one showing.
    pub fn add_fill(&mut self, session: &mut Session, build: u64, png: Vec<u8>, source: &str, params: Value) -> Result<bool, String> {
        // The card may have been rebuilt while the fill was being made. If its art has
        // not moved, the fill is as good for the card now showing.
        let Some(showing) = Self::showing(session.doc()) else { return Ok(false) };
        let made_for = self.plans.get(&build).ok_or("That build needs no fill.")?.record();
        // Whatever happened meanwhile (a rebuild, the art moved and moved back, undo), the fill
        // is as good as long as the art sits where it was made for.
        let plan = match self.spaces.get(&showing).map(|space| space.fit(session.doc())) {
            Some(ArtFit::Fill(plan)) if plan.record() == made_for => plan,
            _ => return Ok(false),
        };
        let image = decode_image(&png).ok_or("The fill is not a readable picture.")?;
        let asset = format!("card-fill-{}", self.next);
        self.next += 1;
        let scale = plan.canvas.0 as f64 / image.w as f64;
        let mut edits = Vec::new();
        // A second fill for the same card (another tier, another seed) replaces the first.
        if tree::find(session.doc(), FILL_LAYER).is_some() {
            edits.push(Edit::RemoveLayer { id: FILL_LAYER.into() });
        }
        edits.push(plan.edit(&asset, &format!("assets/{asset}.png"), image.w as u32, image.h as u32, scale, source, params)?);
        session.stash_asset(&asset, png);
        session.execute(Edit::Batch { edits }, "Fill around the art").map_err(|e| e.to_string())?;
        Ok(true)
    }
}

/// Edits that carry hand-made changes over to a new build: for every layer
/// the last build and the new one both have, each property that differs now
/// from what the last build left, and that the new build leaves as the last
/// one did. Where the engine itself changes a property, the engine's value stands.
fn by_hand(last_build: &Doc, now: &Doc, new_build: &Doc) -> Vec<Edit> {
    let fields = |layer: &cardsmith_core::doc::Layer| {
        let mut own = serde_json::to_value(layer).ok().and_then(|v| v.as_object().cloned()).unwrap_or_default();
        own.remove("children");
        own
    };
    let mut edits = Vec::new();
    tree::walk(&last_build.root, &mut |layer| {
        let (Some(mine), Some(theirs)) = (tree::find(now, layer.id()), tree::find(new_build, layer.id())) else { return };
        let (base, mine, theirs) = (fields(layer), fields(mine), fields(theirs));
        let mut props = serde_json::Map::new();
        for key in base.keys().chain(mine.keys()) {
            if key == "id" || key == "kind" || props.contains_key(key) {
                continue;
            }
            if mine.get(key) != base.get(key) && theirs.get(key) == base.get(key) {
                props.insert(key.clone(), mine.get(key).cloned().unwrap_or(Value::Null));
            }
        }
        if !props.is_empty() {
            edits.push(Edit::SetLayerProps { id: layer.id().to_string(), props });
        }
    });
    edits
}
