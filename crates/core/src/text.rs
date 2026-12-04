//! Text layout: from a text layer and loaded fonts to glyph outlines.
//!
//! Shaping (kerning, ligatures) is done by rustybuzz. Line breaking, leading,
//! alignment and fitting are done here, following Photoshop's rules for point
//! text and box text, because the templates were laid out with them.
//!
//! Card symbols need nothing special: a symbol is a few characters of a symbol
//! font, each with its own color, that the font stacks on top of one another.

use crate::doc::{Color, FitMode, Rect, TextAlign, TextLayer, VerticalAlign};
use rustybuzz::ttf_parser::{self, GlyphId};
use serde::Serialize;
use std::rc::Rc;

/// One face of a loaded font file.
#[derive(Clone)]
struct FontFace {
    /// PostScript name, as text layers refer to it.
    name: String,
    /// The name with case, spaces and punctuation removed, for forgiving lookups.
    key: String,
    bytes: Rc<Vec<u8>>,
    index: u32,
}

/// The fonts available for rendering. Fonts are not part of a document: the
/// user supplies them, and a document only names the ones it needs.
///
/// Cloning is cheap: the font files themselves are shared.
#[derive(Default, Clone)]
pub struct Fonts {
    faces: Vec<FontFace>,
    /// Changes whenever a font is added, so cached layouts can be told apart.
    version: u64,
}

fn key_of(name: &str) -> String {
    name.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

/// The PostScript name stored in a font face.
fn postscript_name(face: &ttf_parser::Face) -> Option<String> {
    face.names().into_iter().filter(|n| n.name_id == ttf_parser::name_id::POST_SCRIPT_NAME).find_map(|n| {
        // Unicode names decode directly; old Mac-encoded ones are plain ASCII in practice.
        n.to_string().or_else(|| n.name.is_ascii().then(|| String::from_utf8_lossy(n.name).into_owned()))
    })
}

impl Fonts {
    pub fn new() -> Fonts {
        Fonts::default()
    }

    /// Load a font file (TTF, OTF or a collection). Returns the PostScript
    /// names it provides, or an error if it is not a usable font.
    pub fn add(&mut self, bytes: Vec<u8>) -> crate::Result<Vec<String>> {
        let bytes = Rc::new(bytes);
        let count = ttf_parser::fonts_in_collection(&bytes).unwrap_or(1);
        let mut names = Vec::new();
        for index in 0..count {
            let Ok(face) = ttf_parser::Face::parse(&bytes, index) else { continue };
            let Some(name) = postscript_name(&face) else { continue };
            // A font loaded twice replaces the earlier copy.
            self.faces.retain(|f| f.name != name);
            self.faces.push(FontFace { key: key_of(&name), name: name.clone(), bytes: bytes.clone(), index });
            names.push(name);
        }
        if names.is_empty() {
            return Err(crate::err!("Not a usable font file"));
        }
        self.version += 1;
        Ok(names)
    }

    /// PostScript names of every loaded face.
    pub fn names(&self) -> Vec<&str> {
        self.faces.iter().map(|f| f.name.as_str()).collect()
    }

    pub fn version(&self) -> u64 {
        self.version
    }

    fn find(&self, name: &str) -> Option<usize> {
        self.faces.iter().position(|f| f.name == name).or_else(|| {
            let key = key_of(name);
            self.faces.iter().position(|f| f.key == key)
        })
    }
}

/// The result of laying out one text layer.
pub struct TextLayout {
    /// Glyph outlines in document pixels, in paint order: one path per stretch of glyphs of one color.
    pub parts: Vec<(Color, tiny_skia::Path)>,
    /// Bounds of the ink, in document pixels: (left, top, right, bottom).
    pub ink: Option<[f64; 4]>,
    /// Fonts the layer asks for that are not loaded. Their runs are not drawn.
    pub missing: Vec<String>,
    /// The factor the text was shrunk by to fit (1 when it was not).
    pub scale: f64,
    pub lines: usize,
    /// Bounds of each paragraph's ink, in order (None for an empty paragraph).
    /// The card engine places the flavor divider between two of these.
    pub paragraph_ink: Vec<Option<[f64; 4]>>,
    /// Bounds of each line's ink, top to bottom (None for an empty line). The
    /// card engine uses these to keep rules text clear of the P/T box.
    pub line_ink: Vec<Option<[f64; 4]>>,
}

/// A shaped glyph, measured at the layer's own sizes (before any fitting).
struct Glyph {
    face: usize,
    id: u16,
    /// Pixels per font unit for this glyph.
    k: f64,
    /// Horizontal stretch.
    sx: f64,
    advance: f64,
    offset: (f64, f64),
    size: f64,
    color: Color,
    /// The glyph is white space: it can end a line and does not count toward its width there.
    space: bool,
    /// Ink bounds in font units (x_min, y_min, x_max, y_max), if the glyph has any.
    bbox: Option<[f64; 4]>,
    /// Which character of the layer's text (all its runs as one, counted in characters) the
    /// glyph's cluster starts at.
    at: usize,
}

struct Line {
    start: usize,
    end: usize,
    /// Width without trailing white space.
    width: f64,
    /// The largest font size on the line, which sets its leading.
    size: f64,
    /// First line of a paragraph (other than the first paragraph).
    new_paragraph: bool,
    /// Which paragraph the line belongs to, and whether it is that paragraph's first line.
    paragraph: usize,
    first: bool,
}

/// The left indent of a line, in pixels.
fn indent_of(layer: &TextLayer, paragraph: usize, first: bool) -> f64 {
    layer.content.paragraphs.get(paragraph).map_or(0.0, |p| p.indent.unwrap_or(0.0) + if first { p.first_line_indent.unwrap_or(0.0) } else { 0.0 })
}

struct Shaped {
    glyphs: Vec<Glyph>,
    /// Glyph index ranges, one per paragraph.
    paragraphs: Vec<(usize, usize)>,
    /// Character ranges, one per paragraph (the "\n" between two is in neither).
    paragraph_chars: Vec<(usize, usize)>,
    /// How many characters the text has.
    chars: usize,
    missing: Vec<String>,
}

fn shape(layer: &TextLayer, fonts: &Fonts, faces: &[rustybuzz::Face]) -> Shaped {
    let style = &layer.style;
    let scale_x = style.scale_x.unwrap_or(1.0);
    let tracking = style.tracking.unwrap_or(0.0) / 1000.0;
    let mut glyphs = Vec::new();
    let mut paragraphs = Vec::new();
    let mut paragraph_chars = Vec::new();
    let mut missing: Vec<String> = Vec::new();
    let mut start = 0;
    // Characters so far, and where the paragraph being read began.
    let (mut chars, mut char_start) = (0, 0);

    for run in &layer.content.runs {
        let font = run.font.as_deref().unwrap_or(&style.font);
        let size = run.size.unwrap_or(style.size);
        let color = run.color.unwrap_or(style.color);
        let tracking = run.tracking.map_or(tracking, |t| t / 1000.0);
        let face_index = fonts.find(font);
        if face_index.is_none() && !missing.iter().any(|m| m == font) {
            missing.push(font.to_string());
        }
        for (i, piece) in run.text.split('\n').enumerate() {
            if i > 0 {
                paragraphs.push((start, glyphs.len()));
                paragraph_chars.push((char_start, chars));
                start = glyphs.len();
                chars += 1;
                char_start = chars;
            }
            let base = chars;
            chars += piece.chars().count();
            let Some(f) = face_index else { continue };
            if piece.is_empty() {
                continue;
            }
            // Byte offsets (rustybuzz's clusters) to character offsets.
            let offsets: Vec<usize> = piece.char_indices().map(|(b, _)| b).collect();
            let face = &faces[f];
            let k = size / face.units_per_em() as f64;
            let mut buffer = rustybuzz::UnicodeBuffer::new();
            buffer.push_str(piece);
            let shaped = rustybuzz::shape(face, &[], buffer);
            for (info, pos) in shaped.glyph_infos().iter().zip(shaped.glyph_positions()) {
                let ch = piece[info.cluster as usize..].chars().next().unwrap_or(' ');
                let id = info.glyph_id as u16;
                let bbox = face.glyph_bounding_box(GlyphId(id)).map(|b| [b.x_min as f64, b.y_min as f64, b.x_max as f64, b.y_max as f64]);
                // A glyph the font places on top of the previous one (as symbol fonts do) gets no tracking.
                let track = if pos.x_advance != 0 { tracking * size } else { 0.0 };
                glyphs.push(Glyph {
                    face: f,
                    id,
                    k,
                    sx: scale_x,
                    advance: pos.x_advance as f64 * k * scale_x + track,
                    offset: (pos.x_offset as f64 * k * scale_x, pos.y_offset as f64 * k),
                    size,
                    color,
                    space: ch.is_whitespace(),
                    bbox,
                    at: base + offsets.partition_point(|&b| b < info.cluster as usize),
                });
            }
        }
    }
    paragraphs.push((start, glyphs.len()));
    paragraph_chars.push((char_start, chars));
    Shaped { glyphs, paragraphs, paragraph_chars, chars, missing }
}

/// Break paragraphs into lines. `limit` gives the width available to a line of
/// a paragraph (first line or not), in unfitted pixels; None means never wrap.
fn break_lines(shaped: &Shaped, limit: Option<&dyn Fn(usize, bool) -> f64>, default_size: f64) -> Vec<Line> {
    let g = &shaped.glyphs;
    let mut lines = Vec::new();
    for (p, &(start, end)) in shaped.paragraphs.iter().enumerate() {
        let mut line_start = start;
        let mut first = true;
        loop {
            // Take glyphs until the line is full, remembering the last place it could break.
            let (mut i, mut width, mut trimmed) = (line_start, 0.0, 0.0);
            let mut last_break: Option<(usize, f64)> = None;
            let room = limit.map(|f| f(p, first));
            while i < end {
                let glyph = &g[i];
                if !glyph.space && room.is_some_and(|l| width + glyph.advance > l + 1e-6) && i > line_start {
                    break;
                }
                width += glyph.advance;
                i += 1;
                if glyph.space {
                    last_break = Some((i, trimmed));
                } else {
                    trimmed = width;
                }
            }
            let (line_end, line_width) = if i >= end {
                (end, trimmed)
            } else {
                // Break after the last space; a word longer than the line is split where it overflows.
                last_break.unwrap_or((i, trimmed))
            };
            let size = g[line_start..line_end].iter().map(|x| x.size).fold(0.0, f64::max);
            lines.push(Line { start: line_start, end: line_end, width: line_width, size: if size > 0.0 { size } else { default_size }, new_paragraph: first && p > 0, paragraph: p, first });
            first = false;
            line_start = line_end;
            if line_start >= end {
                break;
            }
        }
    }
    lines
}

/// Where every line's baseline starts, at fit scale `s`, before vertical alignment.
struct Placed {
    lines: Vec<Line>,
    /// (x of the line's first glyph, baseline y) per line.
    origins: Vec<(f64, f64)>,
    ink: Option<[f64; 4]>,
    paragraph_ink: Vec<Option<[f64; 4]>>,
    line_ink: Vec<Option<[f64; 4]>>,
}

fn union(a: Option<[f64; 4]>, b: [f64; 4]) -> Option<[f64; 4]> {
    Some(match a {
        None => b,
        Some(a) => [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])],
    })
}

fn place(layer: &TextLayer, shaped: &Shaped, first_ascent: f64, s: f64) -> Placed {
    let style = &layer.style;
    let b: &Rect = &layer.bounds;
    let wraps = layer.origin.is_none();
    // Indents and paragraph spacing are fixed lengths: fitting shrinks the type, not them.
    let room = |p: usize, first: bool| (b.w - indent_of(layer, p, first)) / s;
    let lines = break_lines(shaped, if wraps { Some(&room) } else { None }, style.size);
    let leading = |line: &Line| line.size * style.leading.unwrap_or(1.2) * s;
    let gap = |line: &Line| layer.content.paragraphs.get(line.paragraph).and_then(|p| p.space_before).or(style.paragraph_spacing).unwrap_or(0.0);

    let mut origins = Vec::with_capacity(lines.len());
    let mut y = match layer.origin {
        Some(o) => o.y,
        // Photoshop puts the first baseline of box text one ascender below the top of the box.
        None => b.y + first_ascent * lines.first().map_or(style.size, |l| l.size) * s,
    };
    for (i, line) in lines.iter().enumerate() {
        if i > 0 {
            y += leading(line) + if line.new_paragraph { gap(line) } else { 0.0 };
        }
        let width = line.width * s;
        let indent = indent_of(layer, line.paragraph, line.first);
        let align = layer.content.paragraphs.get(line.paragraph).and_then(|p| p.align).unwrap_or(style.align);
        let x = match (layer.origin, align) {
            (Some(o), TextAlign::Left) => o.x + indent,
            (Some(o), TextAlign::Center) => o.x - width / 2.0,
            (Some(o), TextAlign::Right) => o.x - width,
            (None, TextAlign::Left) => b.x + indent,
            (None, TextAlign::Center) => b.x + indent + (b.w - indent - width) / 2.0,
            (None, TextAlign::Right) => b.x + b.w - width,
        };
        // Photoshop sets every baseline on a whole pixel.
        origins.push((x, y.round()));
    }

    let mut ink: Option<[f64; 4]> = None;
    let mut paragraph_ink = vec![None; shaped.paragraphs.len()];
    let mut line_ink = vec![None; lines.len()];
    for (n, (line, &(x0, y0))) in lines.iter().zip(&origins).enumerate() {
        let mut pen = x0;
        for glyph in &shaped.glyphs[line.start..line.end] {
            if let Some(bb) = glyph.bbox {
                let k = glyph.k * s;
                let gx = pen + glyph.offset.0 * s;
                let gy = y0 - glyph.offset.1 * s;
                let rect = [gx + bb[0] * k * glyph.sx, gy - bb[3] * k, gx + bb[2] * k * glyph.sx, gy - bb[1] * k];
                ink = union(ink, rect);
                paragraph_ink[line.paragraph] = union(paragraph_ink[line.paragraph], rect);
                line_ink[n] = union(line_ink[n], rect);
            }
            pen += glyph.advance * s;
        }
    }
    Placed { lines, origins, ink, paragraph_ink, line_ink }
}

/// Feeds a glyph outline into a path, scaled and moved into document pixels.
struct Outline<'a> {
    path: &'a mut tiny_skia::PathBuilder,
    kx: f32,
    ky: f32,
    x: f32,
    y: f32,
}

impl ttf_parser::OutlineBuilder for Outline<'_> {
    fn move_to(&mut self, x: f32, y: f32) {
        self.path.move_to(self.x + x * self.kx, self.y - y * self.ky);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.path.line_to(self.x + x * self.kx, self.y - y * self.ky);
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        self.path.quad_to(self.x + x1 * self.kx, self.y - y1 * self.ky, self.x + x * self.kx, self.y - y * self.ky);
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        self.path.cubic_to(self.x + x1 * self.kx, self.y - y1 * self.ky, self.x + x2 * self.kx, self.y - y2 * self.ky, self.x + x * self.kx, self.y - y * self.ky);
    }
    fn close(&mut self) {
        self.path.close();
    }
}

/// A text layer shaped, broken into lines, fitted and placed: everything but its outlines.
struct Arranged {
    shaped: Shaped,
    placed: Placed,
    scale: f64,
    /// Moved down by this much after placing (negative: up).
    shift: f64,
}

fn arrange(layer: &TextLayer, fonts: &Fonts, faces: &[rustybuzz::Face]) -> Arranged {
    let shaped = shape(layer, fonts, faces);
    let b = &layer.bounds;

    // Height of a lowercase "d" in the layer's font, as a share of the font size.
    let first_ascent = fonts
        .find(&layer.style.font)
        .or_else(|| shaped.glyphs.first().map(|g| g.face))
        .and_then(|f| {
            let face = &faces[f];
            let d = face.glyph_index('d')?;
            Some(face.glyph_bounding_box(d)?.y_max as f64 / face.units_per_em() as f64)
        })
        .unwrap_or(0.7);

    let at = |s: f64| place(layer, &shaped, first_ascent, s);

    // Does the text, at this scale, stick out of its box in the direction being fitted?
    let overflows = |p: &Placed| match (layer.fit, p.ink) {
        // Shrink to width: the ink must stay between the left and right edges of the box.
        (FitMode::ShrinkWidth, Some(i)) => b.w > 0.0 && (i[0] < b.x - 1e-6 || i[2] > b.x + b.w + 1e-6),
        (FitMode::ShrinkHeight, Some(i)) => b.h > 0.0 && i[3] - i[1] > b.h + 1e-6,
        _ => false,
    };
    let mut scale = 1.0;
    let mut placed = at(1.0);
    if overflows(&placed) {
        const SMALLEST: f64 = 0.02;
        match layer.fit_step.filter(|step| *step > 0.0 && layer.style.size > 0.0) {
            Some(step) => {
                // Down in whole steps until it fits, then half a step back up if that fits too.
                let step = step / layer.style.size;
                while scale - step > SMALLEST && overflows(&at(scale)) {
                    scale -= step;
                }
                if !overflows(&at(scale + step / 2.0)) {
                    scale += step / 2.0;
                }
            }
            None => {
                // The largest scale at which it fits.
                let (mut lo, mut hi) = (SMALLEST, 1.0);
                for _ in 0..24 {
                    let mid = (lo + hi) / 2.0;
                    if overflows(&at(mid)) {
                        hi = mid;
                    } else {
                        lo = mid;
                    }
                }
                scale = lo;
            }
        }
        placed = at(scale);
    }

    // Box text can be centered vertically in its box.
    let mut shift = 0.0;
    if layer.fit == FitMode::ShrinkWidth && layer.origin.is_some() {
        // A shrunken name or type line moves up a little so it stays centered in its bar (Proxyshop: 0.3 of the size lost).
        shift = -(0.3 * layer.style.size * (1.0 - scale)).round();
    }
    if layer.origin.is_none() && layer.vertical_align == Some(VerticalAlign::Center) {
        if let Some(ink) = placed.ink {
            // A whole number of pixels, so baselines stay on the pixel grid.
            shift = (b.y + (b.h - (ink[3] - ink[1])) / 2.0 - ink[1]).round();
        }
    }
    Arranged { shaped, placed, scale, shift }
}

fn faces_of(fonts: &Fonts) -> Option<Vec<rustybuzz::Face<'_>>> {
    let faces: Vec<rustybuzz::Face> = fonts.faces.iter().filter_map(|f| rustybuzz::Face::from_slice(&f.bytes, f.index)).collect();
    // Always all of them: every stored face parsed when it was added.
    (faces.len() == fonts.faces.len()).then_some(faces)
}

/// Lay out a text layer: shape it, break and place its lines, fit it to its
/// box if the layer asks for that, and build the glyph outlines.
pub fn layout_text(layer: &TextLayer, fonts: &Fonts) -> TextLayout {
    let Some(faces) = faces_of(fonts) else {
        return TextLayout { parts: Vec::new(), ink: None, missing: Vec::new(), scale: 1.0, lines: 0, paragraph_ink: Vec::new(), line_ink: Vec::new() };
    };
    let Arranged { shaped, placed, scale, shift } = arrange(layer, fonts, &faces);

    let mut builders: Vec<(Color, tiny_skia::PathBuilder)> = Vec::new();
    for (line, &(x0, y0)) in placed.lines.iter().zip(&placed.origins) {
        let mut pen = x0;
        for glyph in &shaped.glyphs[line.start..line.end] {
            if glyph.bbox.is_some() {
                // A new part whenever the color changes, so glyphs keep their paint
                // order: a symbol's glyph is drawn over its disc, whatever came before.
                if builders.last().is_none_or(|(c, _)| *c != glyph.color) {
                    builders.push((glyph.color, tiny_skia::PathBuilder::new()));
                }
                let slot = builders.len() - 1;
                let k = glyph.k * scale;
                let mut outline = Outline {
                    path: &mut builders[slot].1,
                    kx: (k * glyph.sx) as f32,
                    ky: k as f32,
                    x: (pen + glyph.offset.0 * scale) as f32,
                    y: (y0 + shift - glyph.offset.1 * scale) as f32,
                };
                faces[glyph.face].outline_glyph(GlyphId(glyph.id), &mut outline);
            }
            pen += glyph.advance * scale;
        }
    }
    let layout = TextLayout {
        parts: builders.into_iter().filter_map(|(color, path)| Some((color, path.finish()?))).collect(),
        ink: placed.ink.map(|i| [i[0], i[1] + shift, i[2], i[3] + shift]),
        missing: shaped.missing,
        scale,
        lines: placed.lines.len(),
        paragraph_ink: placed.paragraph_ink.iter().map(|ink| ink.map(|i| [i[0], i[1] + shift, i[2], i[3] + shift])).collect(),
        line_ink: placed.line_ink.iter().map(|ink| ink.map(|i| [i[0], i[1] + shift, i[2], i[3] + shift])).collect(),
    };
    match layer.turn.filter(|t| t.abs() > 1e-9) {
        Some(degrees) => {
            let anchor = layer.origin.map_or((layer.bounds.x, layer.bounds.y), |o| (o.x, o.y));
            turned(layout, degrees, anchor)
        }
        None => layout,
    }
}

/// One line of laid-out text, for drawing a caret or a selection on it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CaretLine {
    /// The top and bottom of the line's caret, and its baseline, in document pixels.
    pub top: f64,
    pub bottom: f64,
    pub baseline: f64,
}

/// Where a caret goes before each character of a text layer, and after the last: the text
/// typed on the canvas is edited by these. Characters are counted over all the layer's runs as
/// one text, paragraphs joined by "\n", in Unicode scalar values.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Carets {
    /// Across, in document pixels, before the text is turned; one more than there are characters.
    pub x: Vec<f64>,
    /// Which line each caret is on.
    pub line: Vec<usize>,
    pub lines: Vec<CaretLine>,
    /// The text is turned by this many degrees (clockwise) about this point, after placing.
    pub turn: Option<(f64, f64, f64)>,
}

/// The caret positions of a text layer as it is drawn (wrapped, aligned and fitted).
pub fn text_carets(layer: &TextLayer, fonts: &Fonts) -> Carets {
    let start = layer.origin.map_or((layer.bounds.x, layer.bounds.y + layer.style.size), |o| (o.x, o.y));
    let turn = layer.turn.filter(|t| t.abs() > 1e-9).map(|t| {
        let anchor = layer.origin.map_or((layer.bounds.x, layer.bounds.y), |o| (o.x, o.y));
        (t, anchor.0, anchor.1)
    });
    let line_of = |baseline: f64, size: f64| CaretLine { top: baseline - size * 0.8, bottom: baseline + size * 0.25, baseline };
    let Some(faces) = faces_of(fonts) else {
        return Carets { x: vec![start.0], line: vec![0], lines: vec![line_of(start.1, layer.style.size)], turn };
    };
    let Arranged { shaped, placed, scale, shift } = arrange(layer, fonts, &faces);
    let g = &shaped.glyphs;
    let n = shaped.chars;
    let mut x = vec![f64::NAN; n + 1];
    let mut line = vec![usize::MAX; n + 1];
    let mut lines = Vec::with_capacity(placed.lines.len());
    for (k, (l, &(x0, y0))) in placed.lines.iter().zip(&placed.origins).enumerate() {
        lines.push(line_of(y0 + shift, l.size * scale));
        let (para_start, para_end) = shaped.paragraph_chars[l.paragraph];
        let glyph_end = shaped.paragraphs[l.paragraph].1;
        // The characters this line holds: up to the next line's first, or the paragraph's end.
        let first = if l.start < l.end { g[l.start].at } else { para_start };
        let end = if l.end < glyph_end { g[l.end].at } else { para_end };
        let mut put = |c: usize, at: f64| {
            if c <= n {
                x[c] = at;
                line[c] = k;
            }
        };
        if first > para_start || l.start == l.end {
            // Characters with no glyphs (an empty paragraph, a font that is missing) sit at the line's start.
            let from = if l.start == l.end { para_start } else { first };
            for c in from..=first.min(end) {
                put(c, x0);
            }
        }
        let mut pen = x0;
        let mut j = l.start;
        while j < l.end {
            // A cluster: glyphs that start at the same character, drawn as one.
            let at = g[j].at;
            let from = pen;
            while j < l.end && g[j].at == at {
                pen += g[j].advance * scale;
                j += 1;
            }
            let next = if j < l.end { g[j].at } else { end };
            if next > at {
                // A ligature's characters share its width.
                for c in at..next {
                    put(c, from + (pen - from) * (c - at) as f64 / (next - at) as f64);
                }
            } else {
                put(at, from);
            }
        }
        // After the line's last glyph; the next line puts its own first caret here when it wraps.
        if l.start < l.end {
            put(end, pen);
        }
    }
    // Anything still without a place takes its neighbour's.
    let (mut last_x, mut last_line) = (start.0, 0);
    for c in 0..=n {
        if x[c].is_nan() {
            x[c] = last_x;
            line[c] = last_line;
        } else {
            (last_x, last_line) = (x[c], line[c]);
        }
    }
    if lines.is_empty() {
        lines.push(line_of(start.1, layer.style.size));
    }
    Carets { x, line, lines, turn }
}

/// A layout turned about a point: its outlines, and its ink boxes as the boxes around the turned ones.
fn turned(mut layout: TextLayout, degrees: f64, (ax, ay): (f64, f64)) -> TextLayout {
    let transform = tiny_skia::Transform::from_rotate_at(degrees as f32, ax as f32, ay as f32);
    layout.parts = layout.parts.into_iter().filter_map(|(color, path)| Some((color, path.transform(transform)?))).collect();
    let (sin, cos) = degrees.to_radians().sin_cos();
    let turn = |ink: [f64; 4]| {
        let corners = [(ink[0], ink[1]), (ink[2], ink[1]), (ink[0], ink[3]), (ink[2], ink[3])].map(|(x, y)| {
            let (dx, dy) = (x - ax, y - ay);
            (ax + dx * cos - dy * sin, ay + dx * sin + dy * cos)
        });
        let xs = corners.map(|c| c.0);
        let ys = corners.map(|c| c.1);
        [xs.iter().copied().fold(f64::MAX, f64::min), ys.iter().copied().fold(f64::MAX, f64::min), xs.iter().copied().fold(f64::MIN, f64::max), ys.iter().copied().fold(f64::MIN, f64::max)]
    };
    layout.ink = layout.ink.map(turn);
    layout.paragraph_ink = layout.paragraph_ink.into_iter().map(|i| i.map(turn)).collect();
    layout.line_ink = layout.line_ink.into_iter().map(|i| i.map(turn)).collect();
    layout
}
