// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
//
// Ported from Proxyshop src/utils/hexapi.py (get_sets, process_data_sets,
// update_hexproof_cache) and src/layouts.py (NormalLayout.symbol_code,
// symbol_svg, card_count).

//! Set symbols and set data from hexproof.io, the service Proxyshop uses.
//!
//! Two things come from it. The **symbols package** is a zip of SVG drawings:
//! `set/<CODE>/<R>.svg`, one per set and rarity, already in the rarity's
//! colors, plus watermarks. The **set data** says which symbol a set uses
//! (many sets share one) and how many cards it has.
//!
//! Both are kept in the cache folder and refreshed weekly when the network is
//! there; without it, whatever is on disk is used. Nothing from the package is
//! ever part of the repository or of a saved document's template.

use crate::{Client, Error, FetchError, Transport, FRESH};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

const API: &str = "https://api.hexproof.io";

/// What hexproof.io knows about a set that a card needs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetInfo {
    /// The folder of the symbols package this set's symbol is in, upper case. "DEFAULT" when it has none of its own.
    pub symbol: String,
    /// The number printed after the slash on a collector line, when known.
    pub size: Option<u32>,
}

/// A symbol of the package and the sets that use it.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct SymbolEntry {
    /// Its folder in the package, upper case: what [`Client::symbol_svgs`] takes.
    pub symbol: String,
    /// The sets that use it, newest first; none for a symbol the set data does not mention.
    pub sets: Vec<SetEntry>,
}

/// A set, for a list to choose from.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct SetEntry {
    pub code: String,
    pub name: String,
    /// The day it came out, "2007-07-13".
    pub released: String,
    /// "core", "expansion", "masters", "token", ...
    pub kind: String,
}

fn fresh(path: &Path) -> bool {
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|at| SystemTime::now().duration_since(at).ok())
        .is_some_and(|age| age < FRESH)
}

impl<T: Transport> Client<T> {
    fn symbols_dir(&self) -> PathBuf {
        self.cache.join("symbols")
    }

    /// Symbol folder and size of a set, by its code. Unknown sets use the default symbol.
    pub fn set_info(&mut self, set: &str) -> SetInfo {
        let unknown = SetInfo {
            symbol: "DEFAULT".into(),
            size: None,
        };
        let Ok(sets) = self.get_json(&format!("{API}/sets/")) else {
            return unknown;
        };
        let data = &sets[set.to_lowercase().as_str()];
        if !data.is_object() {
            return unknown;
        }
        let count = |key: &str| data[key].as_u64().map(|n| n as u32);
        SetInfo {
            symbol: data["code_symbol"]
                .as_str()
                .unwrap_or("DEFAULT")
                .to_uppercase(),
            size: count("count_printed")
                .or(count("count_cards"))
                .filter(|n| *n > 0),
        }
    }

    /// Every set, newest first, for choosing one by name.
    pub fn sets(&mut self) -> Result<Vec<SetEntry>, Error> {
        let sets = self.get_json(&format!("{API}/sets/"))?;
        let text =
            |set: &serde_json::Value, key: &str| set[key].as_str().unwrap_or_default().to_string();
        let mut all: Vec<SetEntry> = sets
            .as_object()
            .map(|sets| {
                sets.iter()
                    .map(|(code, set)| SetEntry {
                        code: code.clone(),
                        name: text(set, "name"),
                        released: text(set, "date_released"),
                        kind: text(set, "type"),
                    })
                    .collect()
            })
            .unwrap_or_default();
        all.sort_by(|a, b| b.released.cmp(&a.released).then(a.name.cmp(&b.name)));
        Ok(all)
    }

    /// Make sure the symbols package is unpacked in the cache, downloading it
    /// if it is missing or more than a week old. Returns the folder it is in.
    pub fn symbols(&mut self) -> Result<PathBuf, Error> {
        self.symbols_now(false)
    }

    /// Download the symbols package and the set data again even when they are recent (the app's
    /// Download button). Without the network, what is on disk is kept.
    pub fn refresh_symbols(&mut self) -> Result<PathBuf, Error> {
        let dir = self.symbols_now(true)?;
        self.get_json_again(&format!("{API}/sets/"))?;
        Ok(dir)
    }

    /// When the symbols package was last downloaded, if it has been.
    pub fn symbols_downloaded(&self) -> Option<SystemTime> {
        std::fs::metadata(self.symbols_dir().join("manifest.json"))
            .and_then(|m| m.modified())
            .ok()
    }

    /// Every symbol in the downloaded package, with the sets that use it (newest first), the
    /// symbols of newer sets first. Nothing is downloaded for this but the set data, when missing.
    pub fn symbol_list(&mut self) -> Vec<SymbolEntry> {
        let Ok(folders) = std::fs::read_dir(self.symbols_dir().join("set")) else {
            return Vec::new();
        };
        let mut list: Vec<SymbolEntry> = folders
            .filter_map(|f| f.ok())
            .filter(|f| f.path().is_dir())
            .map(|f| SymbolEntry {
                symbol: f.file_name().to_string_lossy().into_owned(),
                sets: Vec::new(),
            })
            .collect();
        let data = self.get_json(&format!("{API}/sets/")).unwrap_or_default();
        let mut sets: Vec<(&String, &serde_json::Value)> = data
            .as_object()
            .map(|o| o.iter().collect())
            .unwrap_or_default();
        sets.sort_by(|a, b| {
            b.1["date_released"]
                .as_str()
                .cmp(&a.1["date_released"].as_str())
        });
        let text =
            |set: &serde_json::Value, key: &str| set[key].as_str().unwrap_or_default().to_string();
        for (code, set) in sets {
            // As symbol_svg looks: a folder of the set's own when its data names the default, else the one named.
            let named = set["code_symbol"]
                .as_str()
                .unwrap_or("default")
                .to_uppercase();
            let own = code.to_uppercase();
            let folder = if named == "DEFAULT" && list.iter().any(|e| e.symbol == own) {
                own
            } else {
                named
            };
            if let Some(entry) = list.iter_mut().find(|e| e.symbol == folder) {
                entry.sets.push(SetEntry {
                    code: code.clone(),
                    name: text(set, "name"),
                    released: text(set, "date_released"),
                    kind: text(set, "type"),
                });
            }
        }
        let newest = |e: &SymbolEntry| {
            e.sets
                .first()
                .map(|s| s.released.clone())
                .unwrap_or_default()
        };
        list.sort_by(|a, b| newest(b).cmp(&newest(a)).then(a.symbol.cmp(&b.symbol)));
        list
    }

    /// The SVGs of some symbols in a rarity, from the downloaded package only: the mythic one for
    /// an odd rarity a symbol has no drawing in, none for a symbol not there.
    pub fn symbol_svgs(&self, symbols: &[String], rarity_letter: &str) -> Vec<Option<String>> {
        let dir = self.symbols_dir().join("set");
        let plain = |s: &str| {
            !s.is_empty()
                && s.chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        };
        if !plain(rarity_letter) {
            return vec![None; symbols.len()];
        }
        let file = |code: &str, rarity: &str| {
            std::fs::read_to_string(dir.join(code).join(format!("{rarity}.svg"))).ok()
        };
        symbols
            .iter()
            .map(|code| {
                if plain(code) {
                    file(code, rarity_letter).or_else(|| file(code, "M"))
                } else {
                    None
                }
            })
            .collect()
    }

    fn symbols_now(&mut self, again: bool) -> Result<PathBuf, Error> {
        let dir = self.symbols_dir();
        let stamp = dir.join("manifest.json");
        if !again && fresh(&stamp) {
            return Ok(dir);
        }
        let have = stamp.exists();
        std::fs::create_dir_all(&dir)
            .map_err(|e| Error::Other(format!("{}: {e}", dir.display())))?;
        let archive = dir.join("package.zip");
        match self
            .transport
            .download(&format!("{API}/symbols/package/"), &archive)
        {
            Ok(()) => {
                unpack(&archive, &dir)?;
                let _ = std::fs::remove_file(&archive);
                // The manifest's own date is old; note when we fetched it.
                let _ = std::fs::File::open(&stamp).and_then(|f| f.set_modified(SystemTime::now()));
                Ok(dir)
            }
            Err(_) if have => Ok(dir),
            Err(FetchError::Unreachable(why)) => Err(Error::Offline(why)),
            Err(FetchError::NotFound(_)) => Err(Error::Other(
                "hexproof.io has no symbols package at the usual address".into(),
            )),
            Err(FetchError::Other(why)) => Err(Error::Other(why)),
        }
    }

    /// The SVG of a set's symbol in a rarity ("C", "U", "R", "M", "T"...), as
    /// text. Looks, as Proxyshop does, in the set's own folder, then the folder
    /// its set data names, then that folder's mythic symbol for odd rarities,
    /// then the default symbol.
    pub fn symbol_svg(&mut self, set: &str, rarity_letter: &str) -> Option<String> {
        let dir = self.symbols().ok()?.join("set");
        let info = self.set_info(set);
        let file = |code: &str, rarity: &str| {
            std::fs::read_to_string(dir.join(code).join(format!("{rarity}.svg"))).ok()
        };
        let odd = !matches!(rarity_letter, "C" | "U" | "R" | "M");
        let own = if info.symbol == "DEFAULT" {
            file(&set.to_uppercase(), rarity_letter)
        } else {
            None
        };
        own.or_else(|| file(&info.symbol, rarity_letter))
            .or_else(|| if odd { file(&info.symbol, "M") } else { None })
            .or_else(|| file("DEFAULT", rarity_letter))
    }
}

impl<T: Transport> Client<T> {
    /// The SVG of a watermark from the symbols package, by name ("mountain", "boros"), as text.
    pub fn watermark_svg(&mut self, name: &str) -> Option<String> {
        // A name is a file name, never a path.
        if name.is_empty()
            || !name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            return None;
        }
        std::fs::read_to_string(
            self.symbols()
                .ok()?
                .join("watermark")
                .join(format!("{}.svg", name.to_lowercase())),
        )
        .ok()
    }
}

/// Unpack a zip into a folder. Entries that would land outside the folder are skipped.
fn unpack(archive: &Path, into: &Path) -> Result<(), Error> {
    let bad = |e: String| Error::Other(format!("The symbols package could not be unpacked: {e}"));
    let file = std::fs::File::open(archive).map_err(|e| bad(e.to_string()))?;
    let mut zip = zip::ZipArchive::new(file).map_err(|e| bad(e.to_string()))?;
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).map_err(|e| bad(e.to_string()))?;
        let Some(inside) = entry.enclosed_name() else {
            continue;
        };
        let target = into.join(inside);
        if entry.is_dir() {
            std::fs::create_dir_all(&target).map_err(|e| bad(e.to_string()))?;
            continue;
        }
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|e| bad(e.to_string()))?;
        }
        let mut out = std::fs::File::create(&target).map_err(|e| bad(e.to_string()))?;
        std::io::copy(&mut entry, &mut out).map_err(|e| bad(e.to_string()))?;
    }
    Ok(())
}
