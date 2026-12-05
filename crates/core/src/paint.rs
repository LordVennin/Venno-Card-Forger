//! The brush engine: round brush, eraser, smudge and mixer brush on a decoded image.
//!
//! A stroke is a series of overlapping dabs. Opacity applies to the stroke as
//! a whole, as in Photoshop: each pixel remembers the strongest dab that has
//! touched it during the stroke, and its color is always recomputed from the
//! pixel as it was before the stroke began. Going over the same spot twice in
//! one stroke therefore does not build up.
//!
//! Smudging and the mixer brush are the exception: each dab lays down the
//! color the stroke is carrying and then picks up what shows under it, so the
//! stroke drags color along, and they work on the pixels as the previous dab
//! left them. The mixer brush also carries paint of its own (a color, or a
//! patch of the picture loaded into it), mixed with what it picks up, which
//! runs out along the stroke.

use crate::raster::{Image, Raster, Region};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Undo data is kept per block of this many pixels, so a long thin stroke stores only what it crossed.
pub const PATCH: i32 = 256;

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Brush {
    /// Diameter in pixels.
    pub size: f32,
    /// 0..1. At 1 the brush has a crisp, anti-aliased edge; lower values fade from that share of the radius outward.
    pub hardness: f32,
    /// 0..1, for the whole stroke.
    pub opacity: f32,
    /// Straight sRGB, 0..255. Ignored when erasing.
    pub color: [u8; 3],
    /// Erase (reduce alpha) instead of painting.
    pub erase: bool,
    /// With `erase` on a layer that is erased through its mask: bring back what was erased.
    #[serde(default)]
    pub restore: bool,
    /// Distance between dabs as a fraction of the diameter.
    pub spacing: f32,
    /// Smudge: drag the colors under the brush along the stroke instead of painting one color.
    pub smudge: bool,
    /// 0..1, when smudging: how much of the color it carries each dab lays down and keeps.
    pub strength: f32,
    /// Mixer brush: paint with the color (or the patch loaded into the stroke, [`Stroke::with_load`])
    /// mixed with the colors already there. `opacity` is its flow, how strongly each dab lays down.
    pub mixer: bool,
    /// 0..1, mixer brush: how much of the color it picks up it keeps carrying (higher: longer streaks).
    pub wet: f32,
    /// 0..1, mixer brush: how much paint it holds (higher: the stroke runs dry later; 1 never does).
    pub load: f32,
    /// 0..1, mixer brush: how much of what it lays down is the color picked up, not its own paint.
    pub mix: f32,
    /// Blur, sharpen, dodge or burn what shows under the brush (at `strength` each dab), laid down
    /// on the stroke's own layer, as a smudge is.
    #[serde(default)]
    pub tone: Option<ToneTool>,
    /// Paint the layer's effects mask (where its effects show) instead of the layer: brushing
    /// shows the effects there, erasing hides them. See `LayerBase::effects_mask`.
    #[serde(default)]
    pub effects: bool,
}

/// The brushes that change what shows under them rather than paint a color.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ToneTool {
    /// Softens: each dab lays down the average of a small square around each pixel.
    Blur,
    /// Steepens edges: each pixel pushed away from that average.
    Sharpen,
    /// Lightens the middle tones, leaving black and white.
    Dodge,
    /// Darkens the middle tones, leaving black and white.
    Burn,
}

/// Paint loaded into a mixer brush: a square patch of straight RGBA, laid down centered on
/// each dab (scaled to the brush), as Photoshop's mixer brush loads a patch of the picture.
#[derive(Clone, Debug, PartialEq)]
pub struct Load {
    pub side: i32,
    pub rgba: Vec<u8>,
}

impl Default for Brush {
    fn default() -> Self {
        Brush { size: 40.0, hardness: 0.8, opacity: 1.0, color: [0, 0, 0], erase: false, restore: false, spacing: 0.1, smudge: false, strength: 0.5, mixer: false, wet: 0.5, load: 0.5, mix: 0.5, tone: None, effects: false }
    }
}

pub struct Stroke {
    brush: Brush,
    /// The `PATCH`-sized blocks of the image the stroke has touched, each with the image's
    /// pixels there as they were when the stroke first reached it, and the strongest dab
    /// coverage each of its pixels has received so far (0..255). Kept only for blocks the
    /// stroke touches: copying a card-sized image at every pen-down took tens of milliseconds.
    patches: BTreeMap<(i32, i32), Block>,
    /// Everything this stroke has touched, in image pixels.
    dirty: Option<Region>,
    last: Option<(f32, f32)>,
    /// Distance travelled since the last dab.
    carry: f32,
    /// When smudging or mixing: the color carried from dab to dab.
    smear: Option<Smear>,
    /// Mixer brush: the patch of paint loaded, if one was, and how much paint is left (1 to 0).
    reservoir: Option<Load>,
    paint_left: f32,
    /// For a smudge or mixer stroke falling behind the pointer: how much wider to space its dabs
    /// for now (1 to 2.5), see [`Stroke::hurry`].
    hurry: f32,
}

/// The color a smudge carries: a square of premultiplied RGBA (0..1) centered on the last dab.
struct Smear {
    /// Half the square's side, less one: the brush's radius and a little more.
    reach: i32,
    /// For a large brush the color is carried on a coarser grid, a node every `step` pixels
    /// (`grid` nodes across), and blended between nodes where it is laid down: a smudge is soft,
    /// and picking up every pixel of a large brush at every dab made it lag.
    step: i32,
    grid: i32,
    color: Vec<[f32; 4]>,
    /// For each place across (or down) the square: the two nodes it lies between and how far along.
    between: Vec<(usize, usize, f32)>,
}

/// Brushes up to this wide carry their color at full detail; larger ones on a coarser grid.
const FINE_CARRY: f32 = 96.0;

impl Smear {
    /// Where a grid node sits in the square.
    fn node(&self, g: i32) -> i32 {
        (g * self.step + self.step / 2).min(2 * self.reach)
    }

    fn new(reach: i32, step: i32) -> Smear {
        let side = 2 * reach + 1;
        let grid = (side + step - 1) / step;
        let between = (0..side)
            .map(|q| {
                let v = ((q - step / 2) as f32 / step as f32).clamp(0.0, (grid - 1) as f32);
                let i = v.floor() as usize;
                (i, (i + 1).min(grid as usize - 1), v - i as f32)
            })
            .collect();
        Smear { reach, step, grid, color: vec![[0.0f32; 4]; (grid * grid) as usize], between }
    }

    /// The carried color along a row of the square, at each node across: between the rows of nodes above and below.
    fn row(&self, qy: i32, out: &mut Vec<[f32; 4]>) {
        let g = self.grid as usize;
        out.clear();
        if self.step == 1 {
            out.extend_from_slice(&self.color[qy as usize * g..(qy as usize + 1) * g]);
            return;
        }
        let (y0, y1, t) = self.between[qy as usize];
        out.extend((0..g).map(|x| {
            let (a, b) = (self.color[y0 * g + x], self.color[y1 * g + x]);
            [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t, a[3] + (b[3] - a[3]) * t]
        }));
    }

    /// From a row made by [`Smear::row`], the carried color at a place across.
    #[inline]
    fn across(&self, row: &[[f32; 4]], qx: i32) -> [f32; 4] {
        if self.step == 1 {
            return row[qx as usize];
        }
        let (x0, x1, t) = self.between[qx as usize];
        let (a, b) = (row[x0], row[x1]);
        [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t, a[3] + (b[3] - a[3]) * t]
    }
}


struct Block {
    /// The part of the image this block covers (a whole block, cut at the image's edge).
    region: Region,
    before: Vec<u8>,
    coverage: Vec<u8>,
}

fn union(a: Option<Region>, b: Region) -> Region {
    match a {
        None => b,
        Some(a) => {
            let x = a.x.min(b.x);
            let y = a.y.min(b.y);
            Region::new(x, y, (a.x + a.w).max(b.x + b.w) - x, (a.y + a.h).max(b.y + b.h) - y)
        }
    }
}

impl Stroke {
    pub fn new(image: &Image, brush: Brush) -> Stroke {
        let _ = image;
        Stroke { brush, patches: BTreeMap::new(), dirty: None, last: None, carry: 0.0, smear: None, reservoir: None, paint_left: 1.0, hurry: 1.0 }
    }

    /// Everything the stroke has changed so far, in image pixels.
    pub fn dirty(&self) -> Option<Region> {
        self.dirty
    }

    /// The blocks of the image the stroke has touched, each cut to the image.
    pub fn patches(&self, image: &Image) -> Vec<Region> {
        let _ = image;
        self.patches.values().map(|block| block.region).collect()
    }

    /// The blocks of the image the stroke has touched, each with its pixels as they were before the stroke, for undo.
    pub fn before(&self) -> Vec<(Region, Vec<u8>)> {
        self.patches.values().map(|block| (block.region, block.before.clone())).collect()
    }

    /// Extend the stroke to (x, y) in image pixels. `pressure` (0..1) scales
    /// the brush diameter. Returns the area changed by this call.
    pub fn line_to(&mut self, image: &mut Image, x: f32, y: f32, pressure: f32) -> Option<Region> {
        self.line_to_over(image, x, y, pressure, None)
    }

    /// Mixer brush: paint with this patch instead of the brush's color.
    pub fn with_load(mut self, load: Option<Load>) -> Stroke {
        self.reservoir = load.filter(|l| l.side > 0 && l.rgba.len() == (l.side * l.side * 4) as usize);
        self
    }

    /// A smudge or mixer stroke that is falling behind the pointer spaces its dabs wider, up to
    /// two and a half times (Photoshop's usual quarter of the brush), so it keeps up instead of
    /// running on after the hand has stopped. `1` is the brush's own spacing. Other strokes ignore it.
    pub fn hurry(&mut self, by: f32) {
        self.hurry = by.clamp(1.0, 2.5);
    }

    /// Whether this stroke smudges or mixes, and so needs to see what is beneath its layer ([`Stroke::reach`]).
    pub fn smudges(&self) -> bool {
        self.brush.smudge || self.brush.mixer || self.brush.tone.is_some()
    }

    /// The part of the image (and beyond it) a smudge to (x, y) will look at: what lies beneath
    /// the layer there is to be given to [`Stroke::line_to_over`].
    pub fn reach(&self, x: f32, y: f32) -> Region {
        self.reach_through(&[(x, y)])
    }

    /// [`Stroke::reach`] for a stroke carried on through several points in turn.
    pub fn reach_through(&self, points: &[(f32, f32)]) -> Region {
        let pad = (self.brush.size / 2.0).ceil() + 3.0;
        let first = points.first().copied().unwrap_or((0.0, 0.0));
        let (lx, ly) = self.last.unwrap_or(first);
        let (mut x0, mut y0, mut x1, mut y1) = (lx, ly, lx, ly);
        for &(x, y) in points {
            (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
        }
        let (x0, y0) = ((x0 - pad).floor() as i32, (y0 - pad).floor() as i32);
        let (x1, y1) = ((x1 + pad).ceil() as i32, (y1 + pad).ceil() as i32);
        Region::new(x0, y0, x1 - x0 + 1, y1 - y0 + 1)
    }

    /// [`Stroke::line_to`], with what lies beneath the layer (straight RGBA, in image pixels):
    /// a smudge picks up the layer as it shows over that. Painting and erasing ignore it.
    pub fn line_to_over(&mut self, image: &mut Image, x: f32, y: f32, pressure: f32, under: Option<&Raster>) -> Option<Region> {
        let radius = (self.brush.size * pressure.clamp(0.0, 1.0) / 2.0).max(0.5);
        let hurry = if self.smudges() { self.hurry } else { 1.0 };
        let step = (self.brush.size * self.brush.spacing * hurry).max(1.0);
        let mut changed = None;
        match self.last {
            None => changed = self.dab(image, x, y, radius, under).map(|r| union(changed, r)),
            Some((lx, ly)) => {
                let (dx, dy) = (x - lx, y - ly);
                let length = dx.hypot(dy);
                let mut travelled = step - self.carry;
                while travelled <= length {
                    let t = travelled / length;
                    if let Some(r) = self.dab(image, lx + dx * t, ly + dy * t, radius, under) {
                        changed = Some(union(changed, r));
                    }
                    travelled += step;
                }
                self.carry = length - (travelled - step);
            }
        }
        self.last = Some((x, y));
        if let Some(r) = changed {
            self.dirty = Some(union(self.dirty, r));
        }
        changed
    }

    /// Remember, for undo, the blocks of the image `area` touches that the stroke has not touched before.
    fn keep_before(&mut self, image: &Image, area: &Region) {
        let whole = Region::new(0, 0, image.w, image.h);
        for py in area.y.div_euclid(PATCH)..=(area.y + area.h - 1).div_euclid(PATCH) {
            for px in area.x.div_euclid(PATCH)..=(area.x + area.w - 1).div_euclid(PATCH) {
                self.patches.entry((px, py)).or_insert_with(|| {
                    let region = Region::new(px * PATCH, py * PATCH, PATCH, PATCH).intersect(&whole).expect("a dab is inside the image");
                    Block { region, before: crop(&image.data, image.w, &region), coverage: Vec::new() }
                });
            }
        }
    }

    /// One smudge or mixer dab: lay down paint through the brush's shape, then pick up what
    /// now shows under the square the color is carried in. A smudge lays down what it carries,
    /// at `strength`, and keeps `strength` of it. A mixer brush lays down its own paint mixed
    /// with what it carries (`mix`, more of what it carries as its paint runs out), at its flow
    /// (`opacity`), and keeps `wet` of what it carries.
    fn wet_dab(&mut self, image: &mut Image, cx: f32, cy: f32, radius: f32, under: Option<&Raster>) -> Option<Region> {
        let whole = Region::new(0, 0, image.w, image.h);
        let area = Region::new((cx - radius - 1.0).floor() as i32, (cy - radius - 1.0).floor() as i32, (radius * 2.0 + 3.0).ceil() as i32, (radius * 2.0 + 3.0).ceil() as i32).intersect(&whole);
        let reach = (self.brush.size / 2.0).ceil() as i32 + 2;
        let side = 2 * reach + 1;
        let (ox, oy) = (cx.floor() as i32 - reach, cy.floor() as i32 - reach);
        let b = &self.brush;
        // `wet`: how much of the canvas color mixed in is carried from where the brush has been, not the pixel's own.
        let (flow, keep, mix, wet) = if b.mixer {
            (b.opacity.clamp(0.0, 1.0), b.wet.clamp(0.0, 1.0), 1.0 - (1.0 - b.mix.clamp(0.0, 1.0)) * self.paint_left, b.wet.clamp(0.0, 1.0))
        } else {
            (b.strength.clamp(0.0, 1.0), b.strength.clamp(0.0, 1.0), 1.0, 1.0)
        };
        let (inner, fade) = (radius * b.hardness.clamp(0.0, 1.0), radius * (1.0 - b.hardness.clamp(0.0, 1.0)));
        let own = premultiplied(&[b.color[0], b.color[1], b.color[2], 255]);
        if self.smear.as_ref().is_none_or(|s| s.reach != reach) {
            // The first dab picks up what is under it.
            let step = if self.brush.size <= FINE_CARRY { 1 } else { (self.brush.size / FINE_CARRY).ceil() as i32 };
            let mut smear = Smear::new(reach, step);
            let grid = smear.grid;
            if step == 1 {
                for qy in 0..side {
                    let row = (qy * side) as usize;
                    shows_row(image, under, oy + qy, ox, &mut smear.color[row..row + side as usize]);
                }
            } else {
                for gy in 0..grid {
                    for gx in 0..grid {
                        let at = shows_at(image, under, ox + smear.node(gx), oy + smear.node(gy));
                        smear.color[(gy * grid + gx) as usize] = at;
                    }
                }
            }
            self.smear = Some(smear);
        }
        if let Some(area) = &area {
            self.keep_before(image, area);
        }
        // The brush's own paint at a place in the square: the loaded patch, scaled to the brush, or its color.
        let reservoir = self.reservoir.as_ref();
        let paint = |qx: i32, qy: i32| -> [f32; 4] {
            match reservoir {
                Some(load) => {
                    let (lx, ly) = ((qx * load.side / side).min(load.side - 1), (qy * load.side / side).min(load.side - 1));
                    premultiplied(&load.rgba[((ly * load.side + lx) * 4) as usize..][..4])
                }
                None => own,
            }
        };
        // Work goes only where it can matter: a row at a time, over the brush's disc (a square holds a
        // quarter more that is never laid down).
        let span = |dy: f32, r: f32| -> f32 { if dy.abs() > r { -1.0 } else { (r * r - dy * dy).sqrt() } };
        let mut row: Vec<[f32; 4]> = Vec::with_capacity(side as usize);
        let mut carry_row: Vec<[f32; 4]> = Vec::with_capacity(side as usize);
        let solid = (radius - 0.5).min(inner).max(0.0);
        let solid2 = solid * solid;
        if let Some(area) = area {
            let smear = self.smear.as_ref().expect("made above");
            for y in area.y..area.y + area.h {
                let dy = y as f32 + 0.5 - cy;
                let half = span(dy, radius + 1.0);
                if half < 0.0 {
                    continue;
                }
                let x0 = ((cx - half - 0.5).floor() as i32).max(area.x).max(ox);
                let x1 = ((cx + half + 0.5).ceil() as i32).min(area.x + area.w).min(ox + side);
                if x1 <= x0 {
                    continue;
                }
                let qy = y - oy;
                if qy < 0 || qy >= side {
                    continue;
                }
                // The carried color along this row of the square.
                smear.row(qy, &mut carry_row);
                // What shows along this part of the row, before the dab: what a dry brush blends with.
                row.clear();
                row.resize((x1 - x0) as usize, [0.0; 4]);
                if wet < 1.0 {
                    shows_row(image, under, y, x0, &mut row);
                }
                let line = (y * image.w) as usize * 4;
                for x in x0..x1 {
                    let dx = x as f32 + 0.5 - cx;
                    let d2 = dx * dx + dy * dy;
                    // Inside the brush's solid middle the coverage is whole: no square root needed.
                    let k = if d2 <= solid2 { flow } else { coverage(d2.sqrt(), radius, inner, fade) * flow };
                    if k < 1.0 / 512.0 {
                        continue;
                    }
                    let qx = x - ox;
                    let i = line + x as usize * 4;
                    let mut px = premultiplied(&image.data[i..i + 4]);
                    // The canvas color mixed in: carried from where the brush has been, as wet as the brush is.
                    let carried = smear.across(&carry_row, qx);
                    let canvas = if wet >= 1.0 { carried } else { mixed(row[(x - x0) as usize], carried, wet) };
                    let laid = if mix >= 1.0 { canvas } else { mixed(paint(qx, qy), canvas, mix) };
                    for c in 0..4 {
                        px[c] += (laid[c] - px[c]) * k;
                    }
                    image.data[i..i + 4].copy_from_slice(&straight(px));
                }
            }
        }
        // Pick up: the carried color keeps its share of itself and takes the rest from what shows now,
        // over the disc the largest dab of this brush can lay down (the rest of the square never is).
        let mut smear = self.smear.take().expect("made above");
        let lift = reach as f32;
        if smear.step > 1 {
            // A large brush: only the grid's nodes, each one pixel of what shows.
            let grid = smear.grid;
            for gy in 0..grid {
                let ny = smear.node(gy);
                for gx in 0..grid {
                    let nx = smear.node(gx);
                    let (dx, dy) = ((nx - reach) as f32, (ny - reach) as f32);
                    if dx * dx + dy * dy > (lift + smear.step as f32) * (lift + smear.step as f32) {
                        continue;
                    }
                    let now = shows_at(image, under, ox + nx, oy + ny);
                    let carried = &mut smear.color[(gy * grid + gx) as usize];
                    for c in 0..4 {
                        carried[c] = carried[c] * keep + now[c] * (1.0 - keep);
                    }
                }
            }
        }
        for qy in 0..side {
            if smear.step > 1 {
                break;
            }
            let half = span(qy as f32 - reach as f32, lift);
            if half < 0.0 {
                continue;
            }
            let qx0 = ((reach as f32 - half).floor() as i32).max(0);
            let qx1 = ((reach as f32 + half).ceil() as i32 + 1).min(side);
            row.clear();
            row.resize((qx1 - qx0) as usize, [0.0; 4]);
            shows_row(image, under, oy + qy, ox + qx0, &mut row);
            let start = (qy * side + qx0) as usize;
            for (carried, now) in smear.color[start..start + row.len()].iter_mut().zip(&row) {
                for c in 0..4 {
                    carried[c] = carried[c] * keep + now[c] * (1.0 - keep);
                }
            }
        }
        self.smear = Some(smear);
        // The mixer's own paint runs out, the sooner the less it holds.
        if self.brush.mixer {
            self.paint_left *= 1.0 - (1.0 - self.brush.load.clamp(0.0, 1.0)) * 0.08;
        }
        area
    }

    /// One blur, sharpen, dodge or burn dab: what shows under the brush (the layer over what is
    /// beneath it) is changed, and the change is laid down on the layer through the brush's shape,
    /// `strength` of the way.
    fn tone_dab(&mut self, tool: ToneTool, image: &mut Image, cx: f32, cy: f32, radius: f32, under: Option<&Raster>) -> Option<Region> {
        let whole = Region::new(0, 0, image.w, image.h);
        let area = Region::new((cx - radius - 1.0).floor() as i32, (cy - radius - 1.0).floor() as i32, (radius * 2.0 + 3.0).ceil() as i32, (radius * 2.0 + 3.0).ceil() as i32).intersect(&whole)?;
        self.keep_before(image, &area);
        // Each pixel is passed over by about one dab per step the brush moves across it, and each
        // works on what the last left: share the strength out so one pass does about that much.
        let steps = (self.brush.size / (self.brush.size * self.brush.spacing * self.hurry).max(1.0)).max(1.0);
        let strength = 1.0 - (1.0 - self.brush.strength.clamp(0.0, 0.95)).powf(1.0 / steps);
        let inner = radius * self.brush.hardness.clamp(0.0, 1.0);
        let fade = radius - inner;
        // Blurring looks at a small square around each pixel, which grows a little with the brush.
        let k = if matches!(tool, ToneTool::Blur | ToneTool::Sharpen) { ((radius / 6.0).round() as i32).clamp(1, 12) } else { 0 };
        let (aw, ah) = (area.w as usize, area.h as usize);
        let (w, h) = (aw + 2 * k as usize, ah + 2 * k as usize);
        let mut src = vec![[0f32; 4]; w * h];
        for (row, line) in src.chunks_exact_mut(w).enumerate() {
            shows_row(image, under, area.y - k + row as i32, area.x - k, line);
        }
        // The average over the square, by a running sum along rows and then down columns.
        let blurred = (k > 0).then(|| {
            let n = (2 * k + 1) as f32;
            let mut across = vec![[0f32; 4]; aw * h];
            for row in 0..h {
                let line = &src[row * w..(row + 1) * w];
                let mut sum = [0f32; 4];
                for v in &line[..2 * k as usize] {
                    (0..4).for_each(|c| sum[c] += v[c]);
                }
                for x in 0..aw {
                    let (add, drop) = (line[x + 2 * k as usize], (x > 0).then(|| line[x - 1]));
                    (0..4).for_each(|c| sum[c] += add[c] - drop.map_or(0.0, |d| d[c]));
                    across[row * aw + x] = sum.map(|v| v / n);
                }
            }
            let mut out = vec![[0f32; 4]; aw * ah];
            for x in 0..aw {
                let mut sum = [0f32; 4];
                for row in 0..2 * k as usize {
                    (0..4).for_each(|c| sum[c] += across[row * aw + x][c]);
                }
                for y in 0..ah {
                    let add = across[(y + 2 * k as usize) * aw + x];
                    let drop = (y > 0).then(|| across[(y - 1) * aw + x]);
                    (0..4).for_each(|c| sum[c] += add[c] - drop.map_or(0.0, |d| d[c]));
                    out[y * aw + x] = sum.map(|v| v / n);
                }
            }
            out
        });
        let stride = image.w as usize;
        for y in 0..ah {
            let py = area.y + y as i32;
            let dy = py as f32 + 0.5 - cy;
            for x in 0..aw {
                let px = area.x + x as i32;
                let dx = px as f32 + 0.5 - cx;
                let a = coverage((dx * dx + dy * dy).sqrt(), radius, inner, fade) * strength;
                if a <= 0.0 {
                    continue;
                }
                let shown = src[(y + k as usize) * w + x + k as usize];
                if shown[3] <= 0.0 {
                    continue;
                }
                let target = match tool {
                    ToneTool::Blur => blurred.as_ref().map_or(shown, |b| b[y * aw + x]),
                    ToneTool::Sharpen => {
                        let b = blurred.as_ref().map_or(shown, |b| b[y * aw + x]);
                        let alpha = shown[3];
                        [0, 1, 2, 3].map(|c| if c == 3 { alpha } else { (shown[c] * 2.0 - b[c]).clamp(0.0, alpha) })
                    }
                    ToneTool::Dodge | ToneTool::Burn => {
                        // A curve on how light the color is (the middle moves, black and white stay),
                        // keeping its hue: burning moves the color toward black, dodging toward white,
                        // as far as its lightness moved.
                        let alpha = shown[3];
                        let rgb = [0, 1, 2].map(|c| (shown[c] / alpha).clamp(0.0, 1.0));
                        let l = 0.299 * rgb[0] + 0.587 * rgb[1] + 0.114 * rgb[2];
                        let out = if tool == ToneTool::Dodge {
                            let to = l.powf(0.6);
                            let k = if l < 1.0 { (1.0 - to) / (1.0 - l) } else { 1.0 };
                            rgb.map(|c| 1.0 - (1.0 - c) * k)
                        } else {
                            let to = l.powf(1.0 / 0.6);
                            let k = if l > 0.0 { to / l } else { 1.0 };
                            rgb.map(|c| c * k)
                        };
                        [out[0] * alpha, out[1] * alpha, out[2] * alpha, alpha]
                    }
                };
                let i = (py as usize * stride + px as usize) * 4;
                let laid = mixed(premultiplied(&image.data[i..i + 4]), target, a);
                image.data[i..i + 4].copy_from_slice(&straight(laid));
            }
        }
        Some(area)
    }

    fn dab(&mut self, image: &mut Image, cx: f32, cy: f32, radius: f32, under: Option<&Raster>) -> Option<Region> {
        if let Some(tool) = self.brush.tone.filter(|_| !self.brush.erase) {
            return self.tone_dab(tool, image, cx, cy, radius, under);
        }
        if self.brush.smudge || self.brush.mixer {
            return self.wet_dab(image, cx, cy, radius, under);
        }
        let area = Region::new((cx - radius - 1.0).floor() as i32, (cy - radius - 1.0).floor() as i32, (radius * 2.0 + 3.0).ceil() as i32, (radius * 2.0 + 3.0).ceil() as i32)
            .intersect(&Region::new(0, 0, image.w, image.h))?;
        let whole = Region::new(0, 0, image.w, image.h);
        let inner = radius * self.brush.hardness.clamp(0.0, 1.0);
        let fade = radius - inner;
        let opacity = self.brush.opacity.clamp(0.0, 1.0);
        let color = self.brush.color.map(|c| c as f32);
        let stride = image.w as usize;
        for py in area.y.div_euclid(PATCH)..=(area.y + area.h - 1).div_euclid(PATCH) {
            for px in area.x.div_euclid(PATCH)..=(area.x + area.w - 1).div_euclid(PATCH) {
                let block = self.patches.entry((px, py)).or_insert_with(|| {
                    // First touch: remember this block as it is, before anything is painted on it.
                    let region = Region::new(px * PATCH, py * PATCH, PATCH, PATCH).intersect(&whole).expect("a dab is inside the image");
                    Block { region, before: crop(&image.data, image.w, &region), coverage: vec![0; region.area()] }
                });
                let Some(part) = area.intersect(&block.region) else { continue };
                for y in part.y..part.y + part.h {
                    let dy = y as f32 + 0.5 - cy;
                    for x in part.x..part.x + part.w {
                        let dx = x as f32 + 0.5 - cx;
                        let c = coverage((dx * dx + dy * dy).sqrt(), radius, inner, fade);
                        let c8 = (c * 255.0 + 0.5) as u8;
                        let b = block.region.index(x, y);
                        if c8 <= block.coverage[b] {
                            continue;
                        }
                        block.coverage[b] = c8;
                        let a = c8 as f32 / 255.0 * opacity;
                        let before = &block.before[b * 4..b * 4 + 4];
                        let i = (y as usize * stride + x as usize) * 4;
                        let px = &mut image.data[i..i + 4];
                        if self.brush.erase {
                            px[3] = (before[3] as f32 * (1.0 - a) + 0.5) as u8;
                        } else {
                            // Straight-alpha source-over of the brush color onto the original pixel.
                            let keep = before[3] as f32 / 255.0 * (1.0 - a);
                            let out = a + keep;
                            if out > 0.0 {
                                for k in 0..3 {
                                    px[k] = ((color[k] * a + before[k] as f32 * keep) / out + 0.5) as u8;
                                }
                            }
                            px[3] = (out * 255.0 + 0.5) as u8;
                        }
                    }
                }
            }
        }
        Some(area)
    }
}

/// How much of a pixel `d` from a dab's center the dab covers: an anti-aliased disc,
/// with a smooth falloff from `inner` outward over `fade` when the brush is soft.
fn coverage(d: f32, radius: f32, inner: f32, fade: f32) -> f32 {
    let mut c = (radius - d + 0.5).clamp(0.0, 1.0);
    if fade > 0.0 && d > inner {
        let t = ((d - inner) / fade).min(1.0);
        c = c.min(1.0 - t * t * (3.0 - 2.0 * t));
    }
    c
}

/// What shows along part of a row, from `x0` for `out.len()` pixels: the layer over what lies
/// beneath it (`under`, where given), premultiplied. Outside both, nothing.
fn shows_row(image: &Image, under: Option<&Raster>, y: i32, x0: i32, out: &mut [[f32; 4]]) {
    let x1 = x0 + out.len() as i32;
    for v in out.iter_mut() {
        *v = [0.0; 4];
    }
    if let Some(u) = under {
        let r = u.region;
        if y >= r.y && y < r.y + r.h {
            let (a, b) = (x0.max(r.x), x1.min(r.x + r.w));
            if a < b {
                let start = r.index(a, y) * 4;
                for (k, px) in u.data[start..start + (b - a) as usize * 4].chunks_exact(4).enumerate() {
                    out[(a - x0) as usize + k] = premultiplied(px);
                }
            }
        }
    }
    if y >= 0 && y < image.h {
        let (a, b) = (x0.max(0), x1.min(image.w));
        if a < b {
            let start = ((y * image.w + a) * 4) as usize;
            for (k, px) in image.data[start..start + (b - a) as usize * 4].chunks_exact(4).enumerate() {
                let layer = premultiplied(px);
                let o = &mut out[(a - x0) as usize + k];
                let keep = 1.0 - layer[3];
                *o = [layer[0] + o[0] * keep, layer[1] + o[1] * keep, layer[2] + o[2] * keep, layer[3] + o[3] * keep];
            }
        }
    }
}

/// `a` and `b` (premultiplied) mixed, `t` of the way to `b`.
fn mixed(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t, a[3] + (b[3] - a[3]) * t]
}

fn premultiplied(px: &[u8]) -> [f32; 4] {
    const BY: f32 = 1.0 / 255.0;
    let a = px[3] as f32 * BY;
    let k = a * BY;
    [px[0] as f32 * k, px[1] as f32 * k, px[2] as f32 * k, a]
}

fn straight(px: [f32; 4]) -> [u8; 4] {
    let a = px[3].clamp(0.0, 1.0);
    if a <= 0.0 {
        return [0, 0, 0, 0];
    }
    let by = 255.0 / a;
    let c = |v: f32| (v * by).clamp(0.0, 255.0) as u8;
    [c(px[0] + 0.5 / by), c(px[1] + 0.5 / by), c(px[2] + 0.5 / by), (a * 255.0 + 0.5) as u8]
}

/// What shows at one pixel: the layer over what lies beneath it, premultiplied.
fn shows_at(image: &Image, under: Option<&Raster>, x: i32, y: i32) -> [f32; 4] {
    let mut one = [[0.0f32; 4]];
    shows_row(image, under, y, x, &mut one);
    one[0]
}

/// Copy a rectangle of pixels out of an image.
pub fn crop(data: &[u8], stride: i32, region: &Region) -> Vec<u8> {
    let mut out = Vec::with_capacity(region.area() * 4);
    for y in region.y..region.y + region.h {
        let start = (y as usize * stride as usize + region.x as usize) * 4;
        out.extend_from_slice(&data[start..start + region.w as usize * 4]);
    }
    out
}

/// Write a rectangle of pixels, as produced by `crop`, back into an image.
pub fn paste(image: &mut Image, region: &Region, pixels: &[u8]) {
    let width = region.w as usize * 4;
    for (row, y) in (region.y..region.y + region.h).enumerate() {
        let start = (y as usize * image.w as usize + region.x as usize) * 4;
        image.data[start..start + width].copy_from_slice(&pixels[row * width..(row + 1) * width]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn blank(w: i32, h: i32, rgba: [u8; 4]) -> Image {
        Image { w, h, data: rgba.repeat((w * h) as usize) }
    }
    fn px(image: &Image, x: i32, y: i32) -> [u8; 4] {
        let i = ((y * image.w + x) * 4) as usize;
        image.data[i..i + 4].try_into().unwrap()
    }
    fn hard(size: f32) -> Brush {
        Brush { size, hardness: 1.0, color: [255, 0, 0], ..Brush::default() }
    }

    fn smudge(size: f32, strength: f32) -> Brush {
        Brush { size, hardness: 1.0, smudge: true, strength, ..Brush::default() }
    }

    fn mixer(size: f32, wet: f32, load: f32, mix: f32) -> Brush {
        Brush { size, hardness: 1.0, mixer: true, wet, load, mix, opacity: 1.0, color: [255, 0, 0], ..Brush::default() }
    }

    #[test]
    fn the_mixer_brush_paints_its_load_and_runs_dry_along_the_stroke() {
        // Dry (no wet), all its own paint (no mix), never running out: plain red paint.
        let mut image = blank(200, 20, [255, 255, 255, 255]);
        let mut stroke = Stroke::new(&image, mixer(12.0, 0.0, 1.0, 0.0));
        stroke.line_to(&mut image, 10.0, 10.0, 1.0);
        stroke.line_to(&mut image, 190.0, 10.0, 1.0);
        assert_eq!((px(&image, 20, 10), px(&image, 180, 10)), ([255, 0, 0, 255], [255, 0, 0, 255]));
        // Little paint loaded: strong at the start, faded to the white beneath by the end.
        let mut image = blank(200, 20, [255, 255, 255, 255]);
        let mut stroke = Stroke::new(&image, mixer(12.0, 0.0, 0.2, 0.0));
        stroke.line_to(&mut image, 10.0, 10.0, 1.0);
        stroke.line_to(&mut image, 190.0, 10.0, 1.0);
        let (start, end) = (px(&image, 14, 10), px(&image, 186, 10));
        assert!(start[1] < 60 && end[1] > 200, "{start:?} {end:?}");
        // A loaded patch is painted as it is, not the brush's color: half blue, half green.
        let mut patch = vec![0u8; 16 * 16 * 4];
        for (i, px) in patch.chunks_exact_mut(4).enumerate() {
            px.copy_from_slice(if i % 16 < 8 { &[0, 0, 255, 255] } else { &[0, 255, 0, 255] });
        }
        let mut image = blank(60, 30, [255, 255, 255, 255]);
        let mut stroke = Stroke::new(&image, mixer(16.0, 0.0, 1.0, 0.0)).with_load(Some(Load { side: 16, rgba: patch }));
        stroke.line_to(&mut image, 30.0, 15.0, 1.0);
        assert_eq!((px(&image, 26, 15), px(&image, 34, 15)), ([0, 0, 255, 255], [0, 255, 0, 255]));
    }

    #[test]
    fn a_wet_mixer_brush_drags_the_colors_it_crosses_into_its_paint() {
        // Red on the left, white on the right; white paint, half mixed, stroked from the red into the white.
        let stroke_with = |wet: f32| {
            let mut image = blank(80, 20, [255, 255, 255, 255]);
            for y in 0..20 {
                for x in 0..40 {
                    let i = ((y * 80 + x) * 4) as usize;
                    image.data[i..i + 4].copy_from_slice(&[255, 0, 0, 255]);
                }
            }
            let mut stroke = Stroke::new(&image, Brush { color: [255, 255, 255], ..mixer(12.0, wet, 1.0, 0.5) });
            for x in [30.0, 40.0, 50.0, 60.0] {
                stroke.line_to(&mut image, x, 10.0, 1.0);
            }
            image
        };
        let (wet, dry) = (stroke_with(0.9), stroke_with(0.0));
        // Past the border a wet brush carries red into the white; a dry one leaves it white.
        assert_eq!(px(&dry, 44, 10), [255, 255, 255, 255]);
        assert!(px(&wet, 44, 10)[1] < 230, "{:?}", px(&wet, 44, 10));
        // Inside the red, both lighten it with their white paint.
        assert!(px(&dry, 32, 10)[1] > 60 && px(&wet, 32, 10)[1] > 0);
    }

    #[test]
    fn smudging_drags_color_along_the_stroke() {
        // Red on the left half, white on the right: a stroke from red into white carries red over.
        let mut image = blank(80, 20, [255, 255, 255, 255]);
        for y in 0..20 {
            for x in 0..40 {
                let i = ((y * 80 + x) * 4) as usize;
                image.data[i..i + 4].copy_from_slice(&[255, 0, 0, 255]);
            }
        }
        let before = image.data.clone();
        let mut stroke = Stroke::new(&image, smudge(12.0, 0.8));
        for x in [30.0, 40.0, 50.0, 60.0] {
            stroke.line_to(&mut image, x, 10.0, 1.0);
        }
        // Just past the border the white is now reddish; far past the stroke it is untouched.
        let [r, g, _, a] = px(&image, 46, 10);
        assert!(r == 255 && g < 200 && a == 255, "{:?}", px(&image, 46, 10));
        assert_eq!(px(&image, 76, 10), [255, 255, 255, 255]);
        assert_eq!(px(&image, 46, 1), [255, 255, 255, 255]);
        // The color thins out along the stroke.
        assert!(px(&image, 58, 10)[1] > px(&image, 46, 10)[1]);
        // Undo data holds the image as it was.
        for (region, pixels) in stroke.before() {
            assert_eq!(crop(&before, 80, &region), pixels);
        }
        // Strength 0 carries nothing.
        let mut image = blank(80, 20, [255, 255, 255, 255]);
        image.data[..4].copy_from_slice(&[255, 0, 0, 255]);
        let still = image.data.clone();
        let mut stroke = Stroke::new(&image, smudge(12.0, 0.0));
        stroke.line_to(&mut image, 2.0, 2.0, 1.0);
        stroke.line_to(&mut image, 40.0, 2.0, 1.0);
        assert!(image.data == still);
    }

    #[test]
    fn a_large_smudge_carries_its_color_on_a_coarser_grid_and_still_drags_it_smoothly() {
        // The small brush's test, five times larger: red on the left, white on the right.
        let mut image = blank(400, 100, [255, 255, 255, 255]);
        for y in 0..100 {
            for x in 0..200 {
                let i = ((y * 400 + x) * 4) as usize;
                image.data[i..i + 4].copy_from_slice(&[255, 0, 0, 255]);
            }
        }
        let mut stroke = Stroke::new(&image, smudge(150.0, 0.8));
        for x in [150.0, 200.0, 250.0, 300.0] {
            stroke.line_to(&mut image, x, 50.0, 1.0);
        }
        // Red carried into the white past the border; untouched beyond the stroke's reach.
        let [r, g, _, a] = px(&image, 230, 50);
        assert!(r == 255 && g < 200 && a == 255, "{:?}", px(&image, 230, 50));
        assert_eq!(px(&image, 395, 50), [255, 255, 255, 255]);
        // Smooth: neighbouring pixels along the stroke differ little (no blocks from the coarser grid).
        for x in 210..290 {
            let (a, b) = (px(&image, x, 50)[1] as i32, px(&image, x + 1, 50)[1] as i32);
            assert!((a - b).abs() <= 12, "a step of {} at x = {x}", (a - b).abs());
        }
    }

    #[test]
    fn smudging_into_transparency_leaves_no_dark_fringe_and_picks_up_what_is_beneath() {
        // Blue on the left of a transparent image: smudged right, it fades out as blue, never toward black.
        let mut image = blank(80, 20, [0, 0, 0, 0]);
        for y in 0..20 {
            for x in 0..30 {
                let i = ((y * 80 + x) * 4) as usize;
                image.data[i..i + 4].copy_from_slice(&[0, 0, 255, 255]);
            }
        }
        let mut stroke = Stroke::new(&image, smudge(12.0, 0.8));
        for x in [24.0, 34.0, 44.0] {
            stroke.line_to(&mut image, x, 10.0, 1.0);
        }
        let [r, g, b, a] = px(&image, 36, 10);
        assert!(a > 0 && b == 255 && r == 0 && g == 0, "{:?}", [r, g, b, a]);
        // On an empty layer over a picture, the picture's colors are what is smudged: green beneath, dragged onto the layer.
        let mut layer = blank(80, 20, [0, 0, 0, 0]);
        let mut under = Raster::new(Region::new(-10, -10, 100, 40));
        for y in -10..30 {
            for x in -10..90 {
                let i = under.region.index(x, y) * 4;
                under.data[i..i + 4].copy_from_slice(if x < 30 { &[0, 200, 0, 255] } else { &[255, 255, 255, 255] });
            }
        }
        let mut stroke = Stroke::new(&layer, smudge(12.0, 0.8));
        for x in [24.0, 34.0, 44.0] {
            stroke.line_to_over(&mut layer, x, 10.0, 1.0, Some(&under));
        }
        let [r, g, b, a] = px(&layer, 36, 10);
        assert!(a > 100 && g > r && g > b, "{:?}", [r, g, b, a]);
        // Where the green was already showing, the layer adds green over green: no change to what is seen.
        let [r, g, b, _] = px(&layer, 20, 10);
        assert!(r == 0 && b == 0 && g == 200, "{:?}", [r, g, b]);
    }

    /// An empty paint layer over a picture of black on the left half and white on the right, with a gray band.
    fn over_stripes() -> (Image, Raster) {
        let layer = blank(60, 30, [0, 0, 0, 0]);
        let mut under = Raster::new(Region::new(-20, -20, 100, 70));
        for y in -20..50 {
            for x in -20..80 {
                let i = under.region.index(x, y) * 4;
                let v = if (20..24).contains(&y) { 128 } else if x < 30 { 0 } else { 255 };
                under.data[i..i + 4].copy_from_slice(&[v, v, v, 255]);
            }
        }
        (layer, under)
    }
    fn shows(layer: &Image, under: &Raster, x: i32, y: i32) -> [u8; 4] {
        straight(shows_at(layer, Some(under), x, y))
    }
    fn tone(tool: ToneTool, strength: f32) -> Brush {
        Brush { size: 16.0, hardness: 1.0, tone: Some(tool), strength, ..Brush::default() }
    }

    #[test]
    fn the_blur_brush_softens_an_edge_on_its_own_layer() {
        let (mut layer, under) = over_stripes();
        let mut stroke = Stroke::new(&layer, tone(ToneTool::Blur, 1.0));
        assert!(stroke.smudges(), "it needs to see what is beneath");
        // Brushed back and forth over the edge a few times, as blurring is done.
        for y in [6.0, 14.0, 6.0, 14.0, 6.0, 14.0, 6.0, 14.0, 10.0] {
            stroke.line_to_over(&mut layer, 30.0, y, 1.0, Some(&under));
        }
        // Black and white meet in gray steps at the edge; far from it nothing changes.
        let (left, right) = (shows(&layer, &under, 28, 10)[0], shows(&layer, &under, 31, 10)[0]);
        assert!(left > 20 && left < 128 && right > 128 && right < 235, "{left} {right}");
        assert_eq!(shows(&layer, &under, 5, 10), [0, 0, 0, 255]);
        assert_eq!(px(&layer, 5, 10)[3], 0, "the layer is untouched away from the brush");
    }

    #[test]
    fn the_sharpen_brush_steepens_an_edge() {
        let (mut layer, under) = over_stripes();
        // Along the gray band (rows 20 to 23) on black: the band's edge is pushed away from the black
        // beside it, and the black beside it gets no lighter.
        let mut stroke = Stroke::new(&layer, tone(ToneTool::Sharpen, 1.0));
        stroke.line_to_over(&mut layer, 10.0, 22.0, 1.0, Some(&under));
        stroke.line_to_over(&mut layer, 20.0, 22.0, 1.0, Some(&under));
        assert!(shows(&layer, &under, 15, 20)[0] > 150, "{:?}", shows(&layer, &under, 15, 20));
        assert_eq!(shows(&layer, &under, 15, 19)[0], 0);
    }

    #[test]
    fn dodge_lightens_and_burn_darkens_the_middle_tones_but_not_black_or_white() {
        for (tool, lighter) in [(ToneTool::Dodge, true), (ToneTool::Burn, false)] {
            let (mut layer, under) = over_stripes();
            let mut stroke = Stroke::new(&layer, tone(tool, 1.0));
            stroke.line_to_over(&mut layer, 10.0, 22.0, 1.0, Some(&under));
            stroke.line_to_over(&mut layer, 50.0, 22.0, 1.0, Some(&under));
            let gray = shows(&layer, &under, 20, 22)[0];
            assert!(if lighter { gray > 140 } else { gray < 116 }, "{tool:?}: {gray}");
            assert_eq!(shows(&layer, &under, 20, 17)[0], 0, "{tool:?} leaves black");
            assert_eq!(shows(&layer, &under, 40, 17)[0], 255, "{tool:?} leaves white");
        }
    }

    #[test]
    fn a_single_dab_is_a_disc_with_an_anti_aliased_edge() {
        let mut image = blank(40, 40, [0, 0, 0, 0]);
        let mut stroke = Stroke::new(&image, hard(20.0));
        // Centered on the middle of pixel (20,20), so distances along the row are whole numbers.
        let dirty = stroke.line_to(&mut image, 20.5, 20.5, 1.0).unwrap();
        assert_eq!(px(&image, 20, 20), [255, 0, 0, 255]);
        assert_eq!(px(&image, 29, 20), [255, 0, 0, 255]); // 9 px from the center, inside the 10 px radius
        assert_eq!(px(&image, 30, 20)[3], 128); // exactly on the edge: half covered
        assert_eq!(px(&image, 31, 20)[3], 0);
        assert_eq!(px(&image, 10, 20)[3], 128); // symmetric
        assert!(dirty.w <= 24 && dirty.x >= 8);
    }

    #[test]
    fn a_line_is_continuous_and_reports_what_it_touched() {
        let mut image = blank(100, 40, [0, 0, 0, 0]);
        let mut stroke = Stroke::new(&image, hard(10.0));
        stroke.line_to(&mut image, 10.0, 20.0, 1.0);
        let dirty = stroke.line_to(&mut image, 90.0, 20.0, 1.0).unwrap();
        for x in 10..90 {
            assert_eq!(px(&image, x, 20), [255, 0, 0, 255], "gap at x={x}");
        }
        assert_eq!(px(&image, 50, 30)[3], 0);
        assert!(dirty.x <= 12 && dirty.x + dirty.w >= 94);
        assert_eq!(stroke.dirty().unwrap().y, 14);
    }

    #[test]
    fn opacity_applies_to_the_whole_stroke_and_does_not_build_up() {
        let mut image = blank(60, 20, [255, 255, 255, 255]);
        let mut stroke = Stroke::new(&image, Brush { opacity: 0.5, color: [0, 0, 0], ..hard(10.0) });
        // Back and forth over the same pixels.
        for x in [10.0, 50.0, 10.0, 50.0] {
            stroke.line_to(&mut image, x, 10.0, 1.0);
        }
        assert_eq!(px(&image, 30, 10), [128, 128, 128, 255]);
    }

    #[test]
    fn painting_over_transparency_uses_straight_alpha() {
        let mut image = blank(20, 20, [0, 0, 255, 128]);
        let mut stroke = Stroke::new(&image, Brush { opacity: 0.5, ..hard(10.0) });
        stroke.line_to(&mut image, 10.0, 10.0, 1.0);
        let [r, _, b, a] = px(&image, 10, 10);
        // alpha = .5 + .502·.5 ≈ .751; red share .5/.751, blue share .251/.751
        assert_eq!(a, 192);
        assert!(r.abs_diff(170) <= 1 && b.abs_diff(85) <= 1, "{r} {b}");
    }

    #[test]
    fn the_eraser_reduces_alpha_and_keeps_color() {
        let mut image = blank(40, 20, [10, 20, 30, 200]);
        let mut stroke = Stroke::new(&image, Brush { erase: true, opacity: 0.5, ..hard(10.0) });
        stroke.line_to(&mut image, 10.0, 10.0, 1.0);
        assert_eq!(px(&image, 10, 10), [10, 20, 30, 100]);
        assert_eq!(px(&image, 30, 10), [10, 20, 30, 200]);
        let mut full = Stroke::new(&image, Brush { erase: true, ..hard(10.0) });
        full.line_to(&mut image, 30.0, 10.0, 1.0);
        assert_eq!(px(&image, 30, 10)[3], 0);
    }

    #[test]
    fn a_soft_brush_fades_toward_its_edge_and_pressure_shrinks_it() {
        let mut image = blank(60, 60, [0, 0, 0, 0]);
        let mut stroke = Stroke::new(&image, Brush { size: 40.0, hardness: 0.0, color: [255, 0, 0], ..Brush::default() });
        stroke.line_to(&mut image, 30.0, 30.0, 1.0);
        let a: Vec<u8> = [30, 35, 40, 45, 49].iter().map(|&x| px(&image, x, 30)[3]).collect();
        assert!(a.windows(2).all(|w| w[0] > w[1]), "{a:?}");
        assert!(a[0] > 250 && a[4] < 20);

        let mut small = blank(60, 60, [0, 0, 0, 0]);
        Stroke::new(&small, hard(40.0)).line_to(&mut small, 30.0, 30.0, 0.5);
        assert_eq!(px(&small, 38, 30)[3], 255); // inside the halved 10 px radius
        assert_eq!(px(&small, 45, 30)[3], 0); // outside it, though inside the full radius
    }

    #[test]
    fn strokes_clip_to_the_image_and_can_be_undone_from_a_crop() {
        let mut image = blank(30, 30, [9, 9, 9, 255]);
        let original = image.data.clone();
        let mut stroke = Stroke::new(&image, hard(20.0));
        assert!(stroke.line_to(&mut image, 100.0, 100.0, 1.0).is_none()); // entirely outside
        stroke.line_to(&mut image, 100.0, 100.0, 1.0);
        stroke.line_to(&mut image, 0.0, 0.0, 1.0); // comes in from outside
        let dirty = stroke.dirty().unwrap();
        assert!(dirty.x >= 0 && dirty.y >= 0 && dirty.x + dirty.w <= 30 && dirty.y + dirty.h <= 30);
        assert_ne!(image.data, original);
        // The touched blocks, each kept as it was, put everything back; and they are the blocks reported.
        let kept = stroke.before();
        assert_eq!(kept.iter().map(|(region, _)| *region).collect::<Vec<_>>(), stroke.patches(&image));
        for (patch, before) in kept {
            paste(&mut image, &patch, &before);
        }
        assert_eq!(image.data, original);
    }
}
