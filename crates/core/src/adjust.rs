//! Adjustment layers: a change of color applied to everything beneath them (or, clipped, to the
//! layer they are clipped to). Each works on one pixel at a time, so drawing a region gives the
//! same pixels as drawing the whole document.

use crate::doc::Adjustment;

/// A table from each 0..255 value to its adjusted value, for adjustments that treat the red,
/// green and blue channels alike and each on its own.
fn table(f: impl Fn(f32) -> f32) -> [u8; 256] {
    let mut t = [0u8; 256];
    for (i, v) in t.iter_mut().enumerate() {
        *v = (f(i as f32 / 255.0).clamp(0.0, 1.0) * 255.0).round() as u8;
    }
    t
}

/// How dark or light a color looks (Rec. 601 weights, as Photoshop's lightness uses), 0..1.
fn luma(r: f32, g: f32, b: f32) -> f32 {
    0.299 * r + 0.587 * g + 0.114 * b
}

fn hsl_to_rgb(h: f32, s: f32, l: f32) -> [f32; 3] {
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let h = h.rem_euclid(360.0) / 60.0;
    let x = c * (1.0 - (h % 2.0 - 1.0).abs());
    let (r, g, b) = match h as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = l - c / 2.0;
    [r + m, g + m, b + m]
}

/// The hue of a color in degrees, and whether it has one (grays do not).
fn hue_of(r: f32, g: f32, b: f32) -> Option<f32> {
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let d = max - min;
    if d <= 1e-6 {
        return None;
    }
    let h = if max == r {
        ((g - b) / d).rem_euclid(6.0)
    } else if max == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    Some(h * 60.0)
}

/// Turn a color about the hue circle by `degrees`, keeping how light it is and how far from gray.
fn rotate_hue(rgb: [f32; 3], degrees: f32) -> [f32; 3] {
    let [r, g, b] = rgb;
    let Some(h) = hue_of(r, g, b) else { return rgb };
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let l = (max + min) / 2.0;
    let s = if l <= 0.0 || l >= 1.0 { 0.0 } else { (max - min) / (1.0 - (2.0 * l - 1.0).abs()) };
    hsl_to_rgb(h + degrees, s.min(1.0), l)
}

/// Apply an adjustment to straight-alpha RGBA pixels, where `amount` (0..255 per pixel, or all
/// of it when None) says how much of it shows. Alpha is left as it is.
pub fn apply(adjustment: &Adjustment, data: &mut [u8], amount: Option<&[u8]>, opacity: f32) {
    let weight = |p: usize| amount.map_or(opacity, |a| opacity * a[p] as f32 / 255.0);
    let mix = |was: u8, now: f32, w: f32| ((was as f32 / 255.0 * (1.0 - w) + now.clamp(0.0, 1.0) * w) * 255.0).round() as u8;
    match adjustment {
        Adjustment::Levels { .. } | Adjustment::BrightnessContrast { .. } => {
            let t = match adjustment {
                Adjustment::Levels { in_black, in_white, gamma, out_black, out_white } => {
                    let (ib, iw, g, ob, ow) = (*in_black as f32, *in_white as f32, (*gamma as f32).max(0.01), *out_black as f32, *out_white as f32);
                    table(|x| {
                        let x = ((x - ib) / (iw - ib).max(1e-3)).clamp(0.0, 1.0);
                        ob + x.powf(1.0 / g) * (ow - ob)
                    })
                }
                Adjustment::BrightnessContrast { brightness, contrast } => {
                    // Brightness bends the middle up or down and leaves black and white; contrast
                    // steepens (or flattens) the line through middle gray.
                    let power = 2f32.powf(-(*brightness as f32).clamp(-1.0, 1.0));
                    let steep = (((*contrast as f32).clamp(-1.0, 0.98) + 1.0) * std::f32::consts::FRAC_PI_4).tan();
                    table(|x| 0.5 + (x.powf(power) - 0.5) * steep)
                }
                Adjustment::HueSaturation { .. } => unreachable!(),
            };
            for (p, px) in data.chunks_exact_mut(4).enumerate() {
                let w = weight(p);
                if w <= 0.0 || px[3] == 0 {
                    continue;
                }
                for c in &mut px[..3] {
                    *c = if w >= 1.0 { t[*c as usize] } else { mix(*c, t[*c as usize] as f32 / 255.0, w) };
                }
            }
        }
        Adjustment::HueSaturation { hue, saturation, lightness, colorize } => {
            let (hue, sat, light) = (*hue as f32, (*saturation as f32).clamp(-1.0, 1.0), (*lightness as f32).clamp(-1.0, 1.0));
            let colorize = *colorize == Some(true);
            for (p, px) in data.chunks_exact_mut(4).enumerate() {
                let w = weight(p);
                if w <= 0.0 || px[3] == 0 {
                    continue;
                }
                let rgb = [px[0] as f32 / 255.0, px[1] as f32 / 255.0, px[2] as f32 / 255.0];
                let mut out = if colorize {
                    // One hue for everything, as light or dark as each pixel was.
                    hsl_to_rgb(hue, sat.max(0.0), luma(rgb[0], rgb[1], rgb[2]))
                } else {
                    let turned = if hue.abs() > 1e-3 { rotate_hue(rgb, hue) } else { rgb };
                    // Farther from (or nearer to) the gray of the same lightness; grays stay gray.
                    let y = luma(turned[0], turned[1], turned[2]);
                    let k = 1.0 + sat;
                    turned.map(|c| y + (c - y) * k)
                };
                if light > 0.0 {
                    out = out.map(|c| c + (1.0 - c) * light);
                } else if light < 0.0 {
                    out = out.map(|c| c * (1.0 + light));
                }
                for c in 0..3 {
                    px[c] = mix(px[c], out[c], w);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(adjustment: Adjustment, rgb: [u8; 3]) -> [u8; 3] {
        let mut px = [rgb[0], rgb[1], rgb[2], 255];
        apply(&adjustment, &mut px, None, 1.0);
        [px[0], px[1], px[2]]
    }
    const fn hs(hue: f64, saturation: f64, lightness: f64) -> Adjustment {
        Adjustment::HueSaturation { hue, saturation, lightness, colorize: None }
    }

    #[test]
    fn hue_turns_colors_round_the_circle_and_leaves_grays() {
        assert_eq!(one(hs(120.0, 0.0, 0.0), [255, 0, 0]), [0, 255, 0]);
        assert_eq!(one(hs(-120.0, 0.0, 0.0), [255, 0, 0]), [0, 0, 255]);
        assert_eq!(one(hs(90.0, 0.0, 0.0), [128, 128, 128]), [128, 128, 128]);
    }

    #[test]
    fn saturation_moves_colors_toward_or_away_from_gray() {
        let gray = one(hs(0.0, -1.0, 0.0), [200, 50, 50]);
        assert!(gray[0] == gray[1] && gray[1] == gray[2], "{gray:?}");
        let more = one(hs(0.0, 0.5, 0.0), [150, 100, 100]);
        assert!(more[0] > 150 && more[1] < 100, "{more:?}");
        assert_eq!(one(hs(0.0, 1.0, 0.0), [90, 90, 90]), [90, 90, 90]);
    }

    #[test]
    fn lightness_goes_toward_white_or_black() {
        assert_eq!(one(hs(0.0, 0.0, 1.0), [10, 100, 200]), [255, 255, 255]);
        assert_eq!(one(hs(0.0, 0.0, -1.0), [10, 100, 200]), [0, 0, 0]);
        assert_eq!(one(hs(0.0, 0.0, 0.5), [0, 0, 0]), [128, 128, 128]);
    }

    #[test]
    fn colorize_gives_everything_one_hue_at_its_own_lightness() {
        let c = Adjustment::HueSaturation { hue: 240.0, saturation: 1.0, lightness: 0.0, colorize: Some(true) };
        let dark = one(c.clone(), [60, 60, 60]);
        let light = one(c, [200, 200, 200]);
        assert!(dark[2] > dark[0] && light[2] > light[0], "blue: {dark:?} {light:?}");
        assert!(light[0] > dark[0]);
    }

    #[test]
    fn levels_stretch_and_bend_the_range() {
        let stretch = Adjustment::Levels { in_black: 0.2, in_white: 0.8, gamma: 1.0, out_black: 0.0, out_white: 1.0 };
        assert_eq!(one(stretch.clone(), [51, 128, 204]), [0, 128, 255]);
        let bend = Adjustment::Levels { in_black: 0.0, in_white: 1.0, gamma: 2.0, out_black: 0.0, out_white: 1.0 };
        assert!(one(bend, [64, 64, 64])[0] > 100);
        let out = Adjustment::Levels { in_black: 0.0, in_white: 1.0, gamma: 1.0, out_black: 0.2, out_white: 0.6 };
        assert_eq!(one(out, [0, 255, 0]), [51, 153, 51]);
    }

    #[test]
    fn brightness_lifts_the_middle_and_contrast_steepens_it() {
        let lift = Adjustment::BrightnessContrast { brightness: 0.5, contrast: 0.0 };
        let mid = one(lift.clone(), [128, 0, 255]);
        assert!(mid[0] > 150 && mid[1] == 0 && mid[2] == 255, "{mid:?}");
        let steep = Adjustment::BrightnessContrast { brightness: 0.0, contrast: 0.5 };
        let s = one(steep, [100, 128, 160]);
        assert!(s[0] < 100 && (s[1] as i32 - 128).abs() <= 1 && s[2] > 160, "{s:?}");
        let flat = Adjustment::BrightnessContrast { brightness: 0.0, contrast: -1.0 };
        assert_eq!(one(flat, [0, 50, 255]), [128, 128, 128]);
    }

    #[test]
    fn amount_and_opacity_blend_the_change_in_and_alpha_is_kept() {
        let mut px = [255, 0, 0, 100, 255, 0, 0, 100];
        apply(&hs(120.0, 0.0, 0.0), &mut px, Some(&[255, 0]), 0.5);
        assert_eq!(px, [128, 128, 0, 100, 255, 0, 0, 100]);
    }
}
