//! Filling the empty space around a card's art.
//!
//! Art is rarely the shape of the card. On a full-art or extended frame the
//! picture stops short and the rest has to be made up so it looks as if the
//! picture simply carried on. Proxyshop hands that to Photoshop's
//! Content-Aware Fill; this crate does the same job itself.
//!
//! The fill never touches the art (rule 4): it is a separate image, made at a
//! reduced size, that the card engine puts on its own layer underneath.

pub mod lama;
pub mod patchmatch;
pub mod sdcpp;
#[cfg(all(feature = "onnx", feature = "sdcpp"))]
pub mod tiers;
pub mod upscale;

/// What the ONNX Runtime library is called on this system.
pub const RUNTIME_FILE: &str = if cfg!(target_os = "windows") { "onnxruntime.dll" } else if cfg!(target_os = "macos") { "libonnxruntime.dylib" } else { "libonnxruntime.so" };

/// Which ONNX Runtime build suits this system, as PyPI names its wheels: (platform, machine).
pub fn runtime_build() -> (&'static str, &'static str) {
    let platform = if cfg!(target_os = "windows") { "win" } else if cfg!(target_os = "macos") { "macosx" } else { "manylinux" };
    let machine = if cfg!(target_arch = "aarch64") { if cfg!(target_os = "macos") { "arm64" } else { "aarch64" } } else if cfg!(target_os = "windows") { "amd64" } else { "x86_64" };
    (platform, machine)
}

/// Where ONNX Runtime is kept in the cache (or where `ORT_DYLIB_PATH` says it is).
pub fn runtime_path(cache: &std::path::Path) -> std::path::PathBuf {
    std::env::var_os("ORT_DYLIB_PATH").map(std::path::PathBuf::from).unwrap_or_else(|| cache.join("onnxruntime").join(RUNTIME_FILE))
}

/// Art as it sits on a card: straight-alpha RGBA pixels and where they go.
pub struct Placed<'a> {
    pub width: u32,
    pub height: u32,
    pub rgba: &'a [u8],
    /// Document position of the art's top-left corner and its scale.
    pub x: f64,
    pub y: f64,
    pub scale: f64,
}

/// A finished fill: a picture of the card area at a reduced size, clear where the art is.
pub struct Filled {
    pub width: u32,
    pub height: u32,
    /// Straight-alpha RGBA: opaque where the fill is, clear where the art is.
    pub rgba: Vec<u8>,
    /// How many document pixels one pixel of the fill covers.
    pub scale: f64,
}

/// The card area at working size: the trusted art, shrunk, and a map of what is missing.
pub(crate) struct Working {
    pub width: u32,
    pub height: u32,
    /// Three bytes a pixel.
    pub rgb: Vec<u8>,
    pub hole: Vec<bool>,
    /// How many document pixels one working pixel covers.
    pub scale: f64,
}

/// Shrink the card area to about `work_width` across. Pixels inside `keep`
/// that the art fully covers are known; everything else is missing.
pub(crate) fn working(art: &Placed, canvas: (u32, u32), keep: [f64; 4], work_width: u32) -> Working {
    let scale = (canvas.0 as f64 / work_width.max(16) as f64).max(1.0);
    let (w, h) = ((canvas.0 as f64 / scale).ceil() as u32, (canvas.1 as f64 / scale).ceil() as u32);
    let mut rgb = vec![0u8; (w * h * 3) as usize];
    let mut hole = vec![true; (w * h) as usize];
    // Each working pixel is the average of the art under it, where it lies inside the kept area and the art is opaque there.
    let per_art = scale / art.scale;
    let taps = (per_art.ceil() as i32).clamp(1, 8);
    for y in 0..h {
        for x in 0..w {
            let (cx, cy) = ((x as f64 + 0.5) * scale, (y as f64 + 0.5) * scale);
            if cx < keep[0] || cy < keep[1] || cx >= keep[2] || cy >= keep[3] {
                continue;
            }
            let (mut sum, mut n, mut clear) = ([0u32; 3], 0u32, false);
            for ty in 0..taps {
                for tx in 0..taps {
                    // Sample points spread evenly over the working pixel's footprint.
                    let dx = ((x as f64 + (tx as f64 + 0.5) / taps as f64) * scale - art.x) / art.scale;
                    let dy = ((y as f64 + (ty as f64 + 0.5) / taps as f64) * scale - art.y) / art.scale;
                    if dx < 0.0 || dy < 0.0 || dx >= art.width as f64 || dy >= art.height as f64 {
                        clear = true;
                        continue;
                    }
                    let i = ((dy as u32 * art.width + dx as u32) * 4) as usize;
                    if art.rgba[i + 3] < 250 {
                        clear = true;
                        continue;
                    }
                    for c in 0..3 {
                        sum[c] += art.rgba[i + c] as u32;
                    }
                    n += 1;
                }
            }
            // A pixel the art only partly covers is not trusted.
            if n > 0 && !clear {
                let o = (y * w + x) as usize;
                hole[o] = false;
                for c in 0..3 {
                    rgb[o * 3 + c] = (sum[c] / n) as u8;
                }
            }
        }
    }
    Working { width: w, height: h, rgb, hole, scale }
}

impl Working {
    /// Nothing is missing, or nothing is known: there is no fill to make.
    pub fn nothing_to_do(&self) -> bool {
        !self.hole.iter().any(|m| *m) || self.hole.iter().all(|m| *m)
    }

    /// The finished fill: the made-up picture where there was none, and nothing
    /// where the art is. Only a rim of it reaches under the art's edge (three
    /// working pixels), so that no gap shows at the art's softened edge and
    /// rounded corners. The art itself is not copied into the fill: at this
    /// reduced size it would be a blurred double of it, there to be seen the
    /// moment the art is moved, scaled or cut out.
    pub fn finish(self) -> Filled {
        const RIM: i32 = 3;
        let (w, h) = (self.width as i32, self.height as i32);
        // How far each pixel is from the nearest missing one, up to the rim's width, in two passes.
        let far = RIM + 1;
        let mut reach = vec![far; (w * h) as usize];
        for pass in 0..2 {
            let order: Box<dyn Iterator<Item = i32>> = if pass == 0 { Box::new(0..w * h) } else { Box::new((0..w * h).rev()) };
            for i in order {
                let (x, y) = (i % w, i / w);
                let mut best = if self.hole[i as usize] { 0 } else { reach[i as usize] };
                let (dx, dy) = if pass == 0 { (-1, -1) } else { (1, 1) };
                if (0..w).contains(&(x + dx)) {
                    best = best.min(reach[(i + dx) as usize] + 1);
                }
                if (0..h).contains(&(y + dy)) {
                    best = best.min(reach[(i + dy * w) as usize] + 1);
                }
                reach[i as usize] = best;
            }
        }
        let rgba = self.rgb.chunks_exact(3).zip(&reach).flat_map(|(p, &d)| if d <= RIM { [p[0], p[1], p[2], 255] } else { [0, 0, 0, 0] }).collect();
        Filled { width: self.width, height: self.height, rgba, scale: self.scale }
    }
}

/// Fill everything on a `canvas` (width, height in document pixels) outside
/// `keep` (left, top, right, bottom: the part of the art that is trusted) by
/// PatchMatch, working at about `work_width` pixels across.
///
/// The result covers the whole canvas: the art, shrunk, inside `keep`, and
/// made-up picture everywhere else. Returns None when there is nothing to
/// fill or nothing to fill from.
pub fn fill_edges(art: &Placed, canvas: (u32, u32), keep: [f64; 4], work_width: u32, seed: u64) -> Option<Filled> {
    let mut work = working(art, canvas, keep, work_width);
    if work.nothing_to_do() {
        return None;
    }
    patchmatch::inpaint(work.width, work.height, &mut work.rgb, &work.hole, seed, None);
    Some(work.finish())
}

// ---- providers and falling back ---------------------------------------------------

/// What a provider is asked to do.
pub struct FillRequest<'a> {
    pub art: Placed<'a>,
    /// Document size in pixels.
    pub canvas: (u32, u32),
    /// The trusted part of the art (left, top, right, bottom); everything outside it is filled.
    pub keep: [f64; 4],
    /// The same seed gives the same fill; another seed gives a variation.
    pub seed: u64,
    /// What should be there, for providers that take a description.
    pub prompt: Option<&'a str>,
}

/// Whether a provider can run here, and if not, why (in words for the user).
#[derive(Clone, Debug, PartialEq)]
pub struct Availability {
    pub ok: bool,
    pub reason: Option<String>,
    /// Graphics memory it wants, when it wants any.
    pub vram_mb: Option<u32>,
}

/// One way of making a fill. Every provider returns the same thing, a picture
/// of the whole card area, so the layer made from it is the same whichever
/// was used.
pub trait FillProvider {
    /// "patchmatch", "lama", "sdcpp", "comfyui".
    fn id(&self) -> &'static str;
    fn available(&self) -> Availability;
    /// None means there was nothing to fill.
    fn fill(&mut self, request: &FillRequest) -> Result<Option<Filled>, String>;
}

/// Tier 1: PatchMatch on the CPU. Always available.
pub struct PatchMatch {
    /// Width of the picture it works on. The fill is that size, stretched over the card.
    pub work_width: u32,
}

impl FillProvider for PatchMatch {
    fn id(&self) -> &'static str {
        "patchmatch"
    }

    fn available(&self) -> Availability {
        Availability { ok: true, reason: None, vram_mb: None }
    }

    fn fill(&mut self, request: &FillRequest) -> Result<Option<Filled>, String> {
        Ok(fill_edges(&request.art, request.canvas, request.keep, self.work_width, request.seed))
    }
}

/// The outcome of trying providers in order.
pub struct Outcome {
    /// None when there was nothing to fill.
    pub filled: Option<Filled>,
    /// The provider that made it.
    pub provider: &'static str,
    /// One line for each provider that was passed over or failed, saying why.
    pub notices: Vec<String>,
}

/// Try each provider in turn, best first, and use the first that works. A
/// provider that is not available, or fails, is passed over with a notice,
/// as Proxyshop falls back from Generative Fill to Content-Aware Fill.
pub fn fill_with_fallback(providers: &mut [&mut dyn FillProvider], request: &FillRequest) -> Result<Outcome, String> {
    let mut notices = Vec::new();
    for provider in providers.iter_mut() {
        let state = provider.available();
        if !state.ok {
            notices.push(format!("{} is not available: {}", provider.id(), state.reason.unwrap_or_else(|| "no reason given".into())));
            continue;
        }
        match provider.fill(request) {
            Ok(filled) => return Ok(Outcome { filled, provider: provider.id(), notices }),
            Err(why) => notices.push(format!("{} failed: {why}", provider.id())),
        }
    }
    Err(if notices.is_empty() { "There is no fill provider to try.".into() } else { notices.join("; ") })
}

/// A patch that paints over part of a picture.
pub struct Patch {
    /// Where its top-left corner goes in the picture, in the picture's pixels.
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
    /// Straight-alpha RGBA: opaque, or for a brushed shape as opaque as the shape.
    pub rgba: Vec<u8>,
    /// How many of the picture's pixels one pixel of the patch covers.
    pub scale: f64,
}

/// The surroundings of a rectangle of a picture, with the rectangle itself
/// cut out, ready to be filled: the picture to give a provider, where it was
/// cut from, and how wide to work. The surroundings reach as far out as the
/// rectangle is big, so there is as much to copy from as there is to fill.
pub struct Cutout {
    pub rgba: Vec<u8>,
    pub width: u32,
    pub height: u32,
    /// The surroundings' top-left corner in the picture.
    pub origin: (u32, u32),
    /// The rectangle, within the surroundings: left, top, right, bottom.
    pub hole: [u32; 4],
    /// For a brushed shape ([`cut_out_shape`]): how much of each pixel of the rectangle is in it
    /// (0..255, row by row), which the patch keeps as its alpha.
    pub shape: Option<Vec<u8>>,
}

/// Cut `hole` (left, top, right, bottom, in the picture's pixels) out of a
/// picture. None if the rectangle is empty or covers the whole picture.
pub fn cut_out(width: u32, height: u32, rgba: &[u8], hole: [f64; 4]) -> Option<Cutout> {
    let clamp = |v: f64, max: u32| v.round().clamp(0.0, max as f64) as u32;
    let (x0, y0, x1, y1) = (clamp(hole[0], width), clamp(hole[1], height), clamp(hole[2], width), clamp(hole[3], height));
    if x1 <= x0 || y1 <= y0 || (x0 == 0 && y0 == 0 && x1 == width && y1 == height) {
        return None;
    }
    let margin = (x1 - x0).max(y1 - y0).max(64);
    let (cx0, cy0) = (x0.saturating_sub(margin), y0.saturating_sub(margin));
    let (cx1, cy1) = ((x1 + margin).min(width), (y1 + margin).min(height));
    let (w, h) = (cx1 - cx0, cy1 - cy0);
    let mut out = Vec::with_capacity((w * h * 4) as usize);
    for y in cy0..cy1 {
        let row = ((y * width + cx0) * 4) as usize;
        out.extend_from_slice(&rgba[row..row + (w * 4) as usize]);
    }
    for y in y0..y1 {
        for x in x0..x1 {
            out[(((y - cy0) * w + (x - cx0)) * 4 + 3) as usize] = 0;
        }
    }
    Some(Cutout { rgba: out, width: w, height: h, origin: (cx0, cy0), hole: [x0 - cx0, y0 - cy0, x1 - cx0, y1 - cy0], shape: None })
}

/// Cut a brushed shape out of a picture, for spot healing: `mask` (`size` pixels, row by row,
/// 0..255) lies with its top-left corner at `at` in the picture's pixels, and every pixel it
/// touches is filled from the surroundings. The patch keeps the mask as its alpha, so it blends
/// in at a soft brush's edge. None if the shape is empty or misses the picture.
pub fn cut_out_shape(width: u32, height: u32, rgba: &[u8], at: (i64, i64), size: (u32, u32), mask: &[u8]) -> Option<Cutout> {
    if mask.len() < (size.0 * size.1) as usize {
        return None;
    }
    // The shape's bounds, within the picture.
    let (mut x0, mut y0, mut x1, mut y1) = (u32::MAX, u32::MAX, 0u32, 0u32);
    let inside = |mx: u32, my: u32| -> Option<(u32, u32)> {
        let (x, y) = (at.0 + mx as i64, at.1 + my as i64);
        (x >= 0 && y >= 0 && x < width as i64 && y < height as i64).then_some((x as u32, y as u32))
    };
    for my in 0..size.1 {
        for mx in 0..size.0 {
            if mask[(my * size.0 + mx) as usize] == 0 {
                continue;
            }
            if let Some((x, y)) = inside(mx, my) {
                (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1));
            }
        }
    }
    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    let mut cut = cut_out(width, height, rgba, [x0 as f64, y0 as f64, x1 as f64, y1 as f64])?;
    // Only the shape is a hole: the rest of the rectangle goes back to the picture's own pixels.
    let (hw, hh) = (x1 - x0, y1 - y0);
    let mut shape = vec![0u8; (hw * hh) as usize];
    for y in y0..y1 {
        for x in x0..x1 {
            let (mx, my) = (x as i64 - at.0, y as i64 - at.1);
            let m = if mx >= 0 && my >= 0 && (mx as u32) < size.0 && (my as u32) < size.1 { mask[(my as u32 * size.0 + mx as u32) as usize] } else { 0 };
            shape[((y - y0) * hw + (x - x0)) as usize] = m;
            if m == 0 {
                let (cx, cy) = (x - cut.origin.0, y - cut.origin.1);
                let i = ((cy * cut.width + cx) * 4) as usize;
                let o = ((y * width + x) * 4) as usize;
                cut.rgba[i + 3] = rgba[o + 3];
            }
        }
    }
    cut.shape = Some(shape);
    Some(cut)
}

impl Cutout {
    /// The request that fills the rectangle from its surroundings.
    pub fn request<'a>(&'a self, seed: u64, prompt: Option<&'a str>) -> FillRequest<'a> {
        let art = Placed { width: self.width, height: self.height, rgba: &self.rgba, x: 0.0, y: 0.0, scale: 1.0 };
        FillRequest { art, canvas: (self.width, self.height), keep: [0.0, 0.0, self.width as f64, self.height as f64], seed, prompt }
    }

    /// How wide to work: the surroundings' own size, up to a limit that keeps it quick.
    pub fn work_width(&self) -> u32 {
        self.width.min(1024)
    }

    /// The part of a finished fill that covers the rectangle (for a brushed shape, only the
    /// shape: clear elsewhere), as a patch for the picture.
    pub fn patch(&self, filled: &Filled) -> Patch {
        let s = filled.scale;
        let (x0, y0) = ((self.hole[0] as f64 / s).floor() as u32, (self.hole[1] as f64 / s).floor() as u32);
        let (x1, y1) = (((self.hole[2] as f64 / s).ceil() as u32).min(filled.width), ((self.hole[3] as f64 / s).ceil() as u32).min(filled.height));
        let (w, h) = (x1.saturating_sub(x0).max(1), y1.saturating_sub(y0).max(1));
        let mut rgba = Vec::with_capacity((w * h * 4) as usize);
        for y in y0..y0 + h {
            let row = ((y.min(filled.height - 1) * filled.width + x0) * 4) as usize;
            rgba.extend_from_slice(&filled.rgba[row..row + (w * 4) as usize]);
        }
        if let Some(shape) = &self.shape {
            // A brushed shape: the patch is as opaque as the shape is at each of its pixels.
            let (hw, hh) = (self.hole[2] - self.hole[0], self.hole[3] - self.hole[1]);
            for py in 0..h {
                for px in 0..w {
                    let hx = ((x0 + px) as f64 + 0.5) * s - self.hole[0] as f64;
                    let hy = ((y0 + py) as f64 + 0.5) * s - self.hole[1] as f64;
                    let m = if hx >= 0.0 && hy >= 0.0 && (hx as u32) < hw && (hy as u32) < hh { shape[(hy as u32 * hw + hx as u32) as usize] } else { 0 };
                    let a = &mut rgba[((py * w + px) * 4 + 3) as usize];
                    *a = ((*a as u32 * m as u32 + 127) / 255) as u8;
                }
            }
        }
        Patch { x: self.origin.0 + (x0 as f64 * s).round() as u32, y: self.origin.1 + (y0 as f64 * s).round() as u32, width: w, height: h, rgba, scale: s }
    }
}
