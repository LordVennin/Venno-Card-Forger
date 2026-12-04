// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
//
// Ported from Proxyshop src/data/manifest.yml and plugins/*/manifest.yml (the
// templates its downloader offers and their Google Drive ids) and
// src/_loader.py (url_google_drive).

//! Proxyshop's templates, downloaded as its own downloader does: each is a 7z
//! archive with one PSD in it, kept on Google Drive by Proxyshop's authors.
//! The app downloads the archive into the cache, takes the PSD out, and
//! imports it; the archive and the PSD are then thrown away.

use crate::{Client, Error, FetchError, Transport};
use std::io::Write;
use std::path::{Path, PathBuf};

/// One template Proxyshop's downloader offers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    /// Its file name without `.psd`, which is also its package's name once imported.
    pub file: &'static str,
    /// Its Google Drive file id.
    pub drive: &'static str,
    /// Proxyshop's description, when it has one.
    pub about: &'static str,
    /// The archive's size when this list was made, for showing and for progress. A template
    /// that has been updated since may differ, so it is not checked against.
    pub bytes: u64,
}

/// Every template in Proxyshop's downloader, in its order, then its plugins' (whose sizes are 0: not known).
pub const CATALOG: &[Entry] = &[
    Entry { file: "normal", drive: "1t0vFPIKctuGmLMvWd3UG8k_mC-_W8LYe", about: "Normal M15-style frame, with additional support for Fullart and Stargazing treatments.", bytes: 176172154 },
    Entry { file: "normal-classic", drive: "1y5_W7Fr-TrRBIVaTdUmpa24Q9p-nPtg0", about: "Classic frame based on 1997-era MTG cards.", bytes: 113810338 },
    Entry { file: "classic-remastered", drive: "1DYbRMtKRZs5EeRYLl6i5lodzMyhTnIdI", about: "A remastered take on the classic 1997 frame treatment, assets provided by iDerp.", bytes: 295927384 },
    Entry { file: "classic-modern", drive: "1BgakdZ4pKk48LIReoOBN00DhyKX2PeOd", about: "A rendition of iDerp's 'Classic Remastered' template using modern frame structure.", bytes: 265678302 },
    Entry { file: "normal-extended", drive: "1iqMrsHlTOeOxCWPFcPaHlXK8x9yjfJ4d", about: "Normal M15-style frame with an extended art border treatment.", bytes: 110036843 },
    Entry { file: "etched", drive: "13wJYra-Nx7NIvl78h6N8l7lEbxNj0V0y", about: "Based on the 'Etched' showcase introduced in Commander Legends.", bytes: 20078933 },
    Entry { file: "masterpiece", drive: "1h15KM_BVNMxAAvqXkCfXksEwTyQPfgIP", about: "Based on the 'Invention' showcase introduced in Kaladesh.", bytes: 54451502 },
    Entry { file: "znrexp", drive: "1b5y4wqNvLuvKeqyQb6QrXDJVxjpuVLHX", about: "Based on the newer 'Expedition' showcase frame introduced in Zendikar Rising.", bytes: 41384545 },
    Entry { file: "borderless-vector", drive: "1mJ7JLD-aayTvhcrY9_Q21S3i3qAWeb7v", about: "Based on the 'Borderless' box-topper showcase used in most masters sets.", bytes: 6491201 },
    Entry { file: "miracle", drive: "1WXfMLkIk4S75210k1l7Z9B6gpol4RqHj", about: "A normal M15-style frame for 'Miracle' cards.", bytes: 135792026 },
    Entry { file: "snow", drive: "1cqpVFgFnpOq9I43iy2OqnozuvullGCez", about: "A normal M15-style frame for 'Snow' cards.", bytes: 157195146 },
    Entry { file: "universes-beyond", drive: "1UufcIernCbNX0-xNxajVlTc2dLqUkqr6", about: "Based on the 'Universes Beyond' frame treatment used in MTG crossover products.", bytes: 73646610 },
    Entry { file: "lord-of-the-rings", drive: "1jFQgCYqev2LpHSFkraaWJIP9q51G8py-", about: "Based on the 'Lord of the Rings' showcase introduced in Tales of Middle-earth.", bytes: 21678052 },
    Entry { file: "tf-front", drive: "13TCpRzvOHfxahpXu568AJ-EZzDDjehi7", about: "", bytes: 98316987 },
    Entry { file: "tf-back", drive: "1j__OIXyejP-3H7aWm3IyuILgcj3ASq_L", about: "", bytes: 123542778 },
    Entry { file: "mdfc-front", drive: "1_4sinFiSjIN8ayW8gpsxkwgGAa-FPc6H", about: "", bytes: 120018906 },
    Entry { file: "mdfc-back", drive: "189N6G0uPEPAoGQya6ov8g9ZDG4A6lZUA", about: "", bytes: 96240528 },
    Entry { file: "ixalan", drive: "1e_VX3nJ5c6bZMObMLt5c1jJGiaaw5-4d", about: "", bytes: 17401369 },
    Entry { file: "mutate", drive: "1A5YNZA9Z9eE_jdDIPFJCqp_AxcEiAcdL", about: "", bytes: 80983599 },
    Entry { file: "normal-vector", drive: "16Ll3t_u9VwnNRfbhpvV12CL1iwWbyDG0", about: "", bytes: 258956466 },
    Entry { file: "leveler", drive: "1tLrYbTphadzxxyICtaRSqzRUfpekJckf", about: "", bytes: 36524397 },
    Entry { file: "vertical-mode", drive: "1ytlBqIywu7gyTrgM9-hKj-apKe6v18Ek", about: "A powerful Vector template that can render both Saga and Class cards in Normal and Universes Beyond treatment.", bytes: 183318678 },
    Entry { file: "split", drive: "1J8CFOqxxiopOMBbEmNjayNJvGsH6uyvn", about: "", bytes: 69966977 },
    Entry { file: "battle", drive: "1_Je_F91VgancyC6EH9JAKc35cwB9HoqJ", about: "", bytes: 33882428 },
    Entry { file: "prototype", drive: "1XwUYcjX18nRUFcWR6OjEyE_H6pHz1uOE", about: "", bytes: 76468022 },
    Entry { file: "pw", drive: "1hlXvORM3z7bqURPyDG3VYDUeqq94ek81", about: "", bytes: 31867065 },
    Entry { file: "pw-extended", drive: "1MjIF48qTyAzax7LRdtGAvZLcWTZBIzCB", about: "", bytes: 17448940 },
    Entry { file: "pw-tf-front", drive: "1fwhWb4BHRRjs2KoGZhLMGtQ3ngmeeQ-o", about: "", bytes: 29777091 },
    Entry { file: "pw-tf-front-extended", drive: "1TtHwTkDhWl5jJi3b_OiMa-E4izhfcTK7", about: "", bytes: 18928512 },
    Entry { file: "pw-tf-back", drive: "10_rHVPO7iIbmSlGAxgK0zMz7_lhJeaMf", about: "", bytes: 29384903 },
    Entry { file: "pw-tf-back-extended", drive: "1H1chKvKFiFYDrnN226zshNo0wQNDIQIX", about: "", bytes: 19036624 },
    Entry { file: "pw-mdfc-front", drive: "1hQBlgYaGIWIgCf4hkZRjcvMN9VJCkbVe", about: "", bytes: 30008441 },
    Entry { file: "pw-mdfc-front-extended", drive: "1ddzLx-ookhyrjjJnOGp8pzW29FHVSbYQ", about: "", bytes: 17352378 },
    Entry { file: "pw-mdfc-back", drive: "1J_giOHB_07SK0LPpxH4n9Me6CyJqslvj", about: "", bytes: 26610816 },
    Entry { file: "pw-mdfc-back-extended", drive: "1BwX6vwoH-HNnAjz8408_PujankJceFox", about: "", bytes: 13967418 },
    Entry { file: "token", drive: "1oWzk6MSv5wQMVJJE3VossKWs1BylBvKP", about: "", bytes: 2522238 },
    Entry { file: "planar", drive: "1MGSgSkvUGe6M8-TEI8cMby_eU3i1uR_E", about: "", bytes: 4064980 },
    // Proxyshop's plugins (plugins/*/manifest.yml): their templates are drawn by the plugins' own
    // classes, which the card engine does not have; they are imported and edited as layers, and
    // build cards as the frames they resemble. Their sizes are not in the manifests.
    Entry { file: "silvan-extended", drive: "1RloUNFCkOJE1QUwJ0YDtfysCDBYlY9kn", about: "SilvanMTG plugin: Silvan's original Extended template.", bytes: 0 },
    Entry { file: "silvan-extended-mdfc-front", drive: "17ONVdUMGAv-lj0od_iNjgWT7mmW9725M", about: "SilvanMTG plugin: Silvan's Extended template, in MDFC (Front) treatment.", bytes: 0 },
    Entry { file: "silvan-extended-mdfc-back", drive: "10sx3CLO7det1oQl3gfuBoD016bHkPQEa", about: "SilvanMTG plugin: Silvan's Extended template, in MDFC (Back) treatment.", bytes: 0 },
    Entry { file: "investigamer-sketch", drive: "1uFfDl5VUYiu77ct6rsDPBRJK0-9ap8Zb", about: "Investigamer plugin: based on the Sketch showcase frame introduced in Modern Horizons.", bytes: 0 },
    Entry { file: "investigamer-kaldheim", drive: "16XtBeZT_teePRDvythLu8JvHKjSND5TW", about: "Investigamer plugin: based on the Legendary Viking showcase frame introduced in Kaldheim.", bytes: 0 },
    Entry { file: "investigamer-phyrexian", drive: "1mEb4BXZI1v0dqwGOwgmrHFOaytVoJlkQ", about: "Investigamer plugin: based on the Phyrexian showcase Secret Lair.", bytes: 0 },
    Entry { file: "investigamer-colorshifted", drive: "14-DkMK2PEoU4aNHWPxsoau_t_xAKhgb7", about: "Investigamer plugin: based on the Colorshifted frame introduced in Planar Chaos.", bytes: 0 },
    Entry { file: "investigamer-double-feature", drive: "1D88pzyudnGnUglWL7H-K5AlWjLPcaHfE", about: "Investigamer plugin: based on the showcase frame of the Double Feature promo set.", bytes: 0 },
    Entry { file: "investigamer-crimson-fang", drive: "1scPZCVzKezjrjfvGso3IejJgFBYDMvfn", about: "Investigamer plugin: based on the Crimson Fang showcase frame introduced in Crimson Vow.", bytes: 0 },
];

/// A template in the catalog by its file name.
pub fn entry(file: &str) -> Option<&'static Entry> {
    CATALOG.iter().find(|e| e.file == file)
}

/// Where Google Drive serves a file, skipping its "too large to scan for viruses" page.
pub fn drive_url(id: &str) -> String {
    format!("https://drive.usercontent.google.com/download?id={id}&export=download&confirm=t")
}

impl<T: Transport> Client<T> {
    /// Download a template's archive into the cache, telling `progress` how many bytes have
    /// come of how many (when known). `progress` returns false to stop.
    pub fn template_archive(
        &mut self,
        entry: &Entry,
        progress: &mut dyn FnMut(u64, Option<u64>) -> bool,
    ) -> Result<PathBuf, Error> {
        let dir = self.cache.join("templates");
        std::fs::create_dir_all(&dir)
            .map_err(|e| Error::Other(format!("{}: {e}", dir.display())))?;
        let archive = dir.join(format!("{}.7z", entry.file));
        self.transport
            .download_progress(&drive_url(entry.drive), &archive, progress)
            .map_err(|e| match e {
                FetchError::Unreachable(why) => Error::Offline(why),
                FetchError::NotFound(_) => Error::Other(format!(
                    "{} is no longer where Proxyshop's list says it is.",
                    entry.file
                )),
                FetchError::Other(why) => Error::Other(why),
            })?;
        Ok(archive)
    }
}

/// Take the PSD out of a template's archive into `dir`, telling `progress` how many bytes have
/// been written of how many. Returns the PSD's path. `progress` returns false to stop.
pub fn extract_psd(
    archive: &Path,
    dir: &Path,
    progress: &mut dyn FnMut(u64, u64) -> bool,
) -> Result<PathBuf, Error> {
    let bad = |why: String| {
        Error::Other(format!(
            "{} could not be unpacked: {why}",
            archive.display()
        ))
    };
    let file = std::fs::File::open(archive).map_err(|e| bad(e.to_string()))?;
    let mut reader = sevenz_rust2::SevenZReader::new(file, sevenz_rust2::Password::empty())
        .map_err(|e| bad(e.to_string()))?;
    std::fs::create_dir_all(dir).map_err(|e| Error::Other(format!("{}: {e}", dir.display())))?;
    let mut found: Option<PathBuf> = None;
    let mut stopped = false;
    let mut failure: Option<String> = None;
    reader
        .for_each_entries(|entry, data| {
            let name = entry
                .name()
                .rsplit(['/', '\\'])
                .next()
                .unwrap_or("")
                .to_string();
            let is_psd = name.to_ascii_lowercase().ends_with(".psd")
                || name.to_ascii_lowercase().ends_with(".psb");
            if entry.is_directory() || !is_psd || found.is_some() {
                // Read past what is not wanted: entries of a solid archive come one after another.
                std::io::copy(data, &mut std::io::sink())?;
                return Ok(true);
            }
            let target = dir.join(&name);
            let partial = target.with_extension("partial");
            let mut out = std::fs::File::create(&partial)?;
            let (total, mut done) = (entry.size(), 0u64);
            let mut buffer = vec![0u8; 1 << 20];
            loop {
                let n = data.read(&mut buffer)?;
                if n == 0 {
                    break;
                }
                out.write_all(&buffer[..n])?;
                done += n as u64;
                if !progress(done, total) {
                    stopped = true;
                    drop(out);
                    let _ = std::fs::remove_file(&partial);
                    return Ok(false);
                }
            }
            drop(out);
            if let Err(e) = std::fs::rename(&partial, &target) {
                failure = Some(e.to_string());
                return Ok(false);
            }
            found = Some(target);
            Ok(true)
        })
        .map_err(|e| bad(e.to_string()))?;
    if stopped {
        return Err(Error::Other("Stopped.".into()));
    }
    if let Some(why) = failure {
        return Err(bad(why));
    }
    found.ok_or_else(|| bad("it has no PSD in it".into()))
}
