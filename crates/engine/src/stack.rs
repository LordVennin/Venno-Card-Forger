// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
//
// Ported from Proxyshop src/helpers/text.py (scale_text_layers_to_height) and
// src/helpers/position.py (spread_layers_over_reference, space_layers_apart,
// position_between_layers).

//! Layers stacked in a box: planeswalker abilities, saga chapters, class
//! levels. Copies of a template layer are made, shrunk together until they
//! fit, and spread over the box.

use super::Builder;
use cardsmith_core::commands::Edit;
use cardsmith_core::doc::Layer;
use cardsmith_core::tree;
use serde_json::{json, Value};

/// Copy a template layer, with a new id, just above where it is.
pub(crate) fn duplicate(build: &mut Builder, id: &str, new_id: &str) -> Option<String> {
    let layer = tree::find(&build.doc, id)?.clone();
    let mut value = serde_json::to_value(&layer).ok()?;
    renumber(&mut value, new_id);
    let layer: Layer = serde_json::from_value(value).ok()?;
    let path = tree::locate(&build.doc, id)?;
    let (at, parent) = path.split_last()?;
    let parent = if parent.is_empty() { build.doc.root.base.id.clone() } else { tree::layer_at(&build.doc, parent).id().to_string() };
    build.edit(Edit::AddLayer { parent, layer, index: Some(at + 1) });
    Some(new_id.to_string())
}

/// Give a copied layer, and everything in it, ids of its own.
fn renumber(value: &mut Value, id: &str) {
    value["id"] = json!(id);
    if let Some(children) = value["children"].as_array_mut() {
        for (i, child) in children.iter_mut().enumerate() {
            renumber(child, &format!("{id}-{i}"));
        }
    }
}

/// Where a layer's ink is, top and bottom.
pub(crate) fn ink(build: &mut Builder, id: &str) -> Option<[f64; 4]> {
    build.area(id)
}

pub(crate) fn height(build: &mut Builder, id: &str) -> f64 {
    ink(build, id).map_or(0.0, |a| a[3] - a[1])
}

/// Set the font size of text layers (and so their leading, which is a multiple of it).
pub(crate) fn set_size(build: &mut Builder, ids: &[String], size: f64) {
    for id in ids {
        if let Some(text) = build.text(id) {
            let mut style = text.style;
            style.size = size;
            build.set(id, json!({ "style": style }));
        }
    }
}

/// Proxyshop's `scale_text_layers_to_height`: shrink all the layers together until their heights fit.
pub(crate) fn scale_to_height(build: &mut Builder, ids: &[String], room: f64, step: f64) -> Option<f64> {
    let total = |build: &mut Builder| ids.iter().map(|id| height(build, id)).sum::<f64>();
    if total(build) <= room {
        return None;
    }
    let mut size = build.text(ids.first()?)?.style.size;
    while total(build) > room && size > step {
        size -= step;
        set_size(build, ids, size);
    }
    // Half a step back up, if that still fits.
    set_size(build, ids, size + step / 2.0);
    if total(build) > room {
        set_size(build, ids, size);
    } else {
        size += step / 2.0;
    }
    Some(size)
}

/// Proxyshop's `spread_layers_over_reference` and `space_layers_apart`.
pub(crate) fn spread(build: &mut Builder, ids: &[String], area: [f64; 4], gap: Option<f64>, outside_matching: bool) {
    let room = area[3] - area[1];
    let heights: f64 = ids.iter().map(|id| height(build, id)).sum();
    let outside = gap.unwrap_or((room - heights) / (ids.len() + 1) as f64);
    if let Some(first) = ids.first().and_then(|id| ink(build, id)) {
        build.translate(&ids[0], 0.0, area[1] + outside - first[1]);
    }
    let inside = match gap {
        Some(gap) => {
            let (ignored, spaces) = if outside_matching { (2.0, ids.len().saturating_sub(1)) } else { (1.0, ids.len()) };
            (room - heights - ignored * gap) / spaces.max(1) as f64
        }
        None => outside,
    };
    for pair in ids.windows(2) {
        if let (Some(above), Some(below)) = (ink(build, &pair[0]), ink(build, &pair[1])) {
            build.translate(&pair[1], 0.0, above[3] + inside - below[1]);
        }
    }
}

/// Copy a layer into a group, at its top, visible.
pub(crate) fn copy_into(build: &mut Builder, id: &str, group: &str, new_id: &str) -> Option<String> {
    let mut value = serde_json::to_value(tree::find(&build.doc, id)?).ok()?;
    renumber(&mut value, new_id);
    value["visible"] = json!(true);
    let layer: Layer = serde_json::from_value(value).ok()?;
    let count = match tree::find(&build.doc, group)? {
        Layer::Group(g) => g.children.len(),
        _ => return None,
    };
    build.edit(Edit::AddLayer { parent: group.to_string(), layer, index: Some(count) });
    Some(new_id.to_string())
}


/// Proxyshop's `spread_layers_over_reference` with both gaps given: `gap` above the first layer, `inside` between them.
pub(crate) fn spread_gaps(build: &mut Builder, ids: &[String], area: [f64; 4], gap: f64, inside: f64) {
    if let Some(first) = ids.first().and_then(|id| ink(build, id)) {
        build.translate(&ids[0], 0.0, area[1] + gap - first[1]);
    }
    space_apart(build, ids, inside);
}

/// Proxyshop's `space_layers_apart`: each layer `gap` below the one above it.
pub(crate) fn space_apart(build: &mut Builder, ids: &[String], gap: f64) {
    for pair in ids.windows(2) {
        if let (Some(above), Some(below)) = (ink(build, &pair[0]), ink(build, &pair[1])) {
            build.translate(&pair[1], 0.0, above[3] + gap - below[1]);
        }
    }
}

/// Proxyshop's `position_between_layers`: a layer centered in the gap between two others.
pub(crate) fn between(build: &mut Builder, id: &str, above: &str, below: &str) {
    if let (Some(a), Some(b), Some(at)) = (ink(build, above), ink(build, below), build.area(id)) {
        let target = a[3] + (b[1] - a[3]) / 2.0;
        build.translate(id, 0.0, (target - (at[1] + at[3]) / 2.0).round());
    }
}
