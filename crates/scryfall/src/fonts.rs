// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
//
// Ported from Proxyshop README.md (the fonts its templates need, which it
// keeps in its repository's fonts/ folder).

//! The card fonts Proxyshop's templates use, fetched from Proxyshop's own
//! repository into a folder of the user's. None of them is ours to hand out
//! (Beleren and Proxyglyph are Wizards of the Coast's, Plantin is Monotype's,
//! Gotham is Hoefler & Co.'s), so they are never part of a release: the app
//! asks for whichever are missing, and a source that has gone away only means
//! fewer fonts. Users can always add font files by hand instead.

use crate::{Client, Transport};
use std::path::Path;

/// The fonts in Proxyshop's `fonts/` folder that cards are drawn with, by file name.
pub const PROXYSHOP_FONTS: &[&str] = &[
    "BelerenProxy-Bold.ttf",
    "Beleren Small Caps.ttf",
    "Proxyglyph.ttf",
    "PlantinMTProRg.TTF",
    "PlantinMTProRgIt.TTF",
    "PlantinMTProBold.TTF",
    "PlantinMTProSemiBdIt.TTF",
    "Gotham-Medium.otf",
    "MagictheGathering.TTF",
    "Matrix-Bold.ttf",
    "mana.ttf",
];

/// Where Proxyshop's repository serves one of its fonts.
pub fn font_url(name: &str) -> String {
    format!("https://raw.githubusercontent.com/Investigamer/Proxyshop/main/fonts/{}", name.replace(' ', "%20"))
}

/// Whether bytes are a font file (TrueType, OpenType or a collection), not, say, an error page.
pub fn is_font_data(bytes: &[u8]) -> bool {
    bytes.starts_with(&[0, 1, 0, 0]) || bytes.starts_with(b"OTTO") || bytes.starts_with(b"true") || bytes.starts_with(b"ttcf")
}

/// What [`Client::fetch_fonts`] did.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize)]
pub struct FontFetch {
    /// Fonts downloaded just now.
    pub got: Vec<String>,
    /// Fonts that could not be had (no network, the file gone, not a font).
    pub failed: Vec<String>,
    /// How many were there already.
    pub had: usize,
}

impl<T: Transport> Client<T> {
    /// Download into `dir` whichever of [`PROXYSHOP_FONTS`] it does not have. Never fails as a
    /// whole: what could not be had is listed, and nothing broken is left in the folder.
    pub fn fetch_fonts(&mut self, dir: &Path) -> FontFetch {
        let mut out = FontFetch::default();
        if std::fs::create_dir_all(dir).is_err() {
            out.failed = PROXYSHOP_FONTS.iter().map(|n| n.to_string()).collect();
            return out;
        }
        for name in PROXYSHOP_FONTS {
            let target = dir.join(name);
            if target.exists() {
                out.had += 1;
                continue;
            }
            let partial = dir.join(format!(".{name}.download"));
            let fetched = self.transport.download(&font_url(name), &partial).is_ok();
            let good = fetched && std::fs::read(&partial).is_ok_and(|bytes| is_font_data(&bytes));
            if good && std::fs::rename(&partial, &target).is_ok() {
                out.got.push(name.to_string());
            } else {
                let _ = std::fs::remove_file(&partial);
                out.failed.push(name.to_string());
            }
        }
        out
    }
}
