//! Making a picture four times larger with a neural network, for art too
//! small to print sharply.
//!
//! Real-ESRGAN ("Training Real-World Blind Super-Resolution with Pure
//! Synthetic Data", Wang et al., 2021; BSD-3-Clause), in the ONNX exports
//! Qualcomm publishes: "fast", the compact General x4v3 (5 MB), and "best",
//! the large x4plus (67 MB). Both run through ONNX Runtime on the CPU, so no
//! graphics card is needed. They take a 128 x 128 picture and give back one of
//! 512 x 512, so a picture is upscaled a tile at a time: each tile is given a
//! margin of the picture around it, and only its middle is kept, so the tiles
//! meet without seams.
//!
//! Neither model ships with the app: each is downloaded into the cache when
//! first wanted (`cardsmith models upscale`, or the app's Upscale button).
//! Without the `onnx` feature, upscaling is never available.

use std::path::{Path, PathBuf};

/// How much larger the picture becomes.
pub const SCALE: u32 = 4;
/// The side of the square tile the models take.
pub const TILE: usize = 128;
/// How much picture around each tile the model sees but whose result is not kept.
const MARGIN: usize = 12;

/// A published model: where it comes from and what is in the download.
#[derive(Clone, Copy, Debug)]
pub struct Model {
    /// "fast" or "best".
    pub id: &'static str,
    pub name: &'static str,
    pub url: &'static str,
    pub zip_bytes: u64,
    pub zip_sha256: &'static str,
    /// The model file and its weights, as named inside the download.
    pub onnx: &'static str,
    pub data: &'static str,
}

pub const MODELS: [Model; 2] = [
    Model {
        id: "fast",
        name: "Real-ESRGAN General x4v3",
        url: "https://qaihub-public-assets.s3.us-west-2.amazonaws.com/qai-hub-models/models/real_esrgan_general_x4v3/releases/v0.68.0/real_esrgan_general_x4v3-onnx-float.zip",
        zip_bytes: 4_541_756,
        zip_sha256: "b9201fd659b77335fcd746bde63d30a989c86a6f479744127a7678df806682c5",
        onnx: "real_esrgan_general_x4v3.onnx",
        data: "real_esrgan_general_x4v3.data",
    },
    Model {
        id: "best",
        name: "Real-ESRGAN x4plus",
        url: "https://qaihub-public-assets.s3.us-west-2.amazonaws.com/qai-hub-models/models/real_esrgan_x4plus/releases/v0.68.0/real_esrgan_x4plus-onnx-float.zip",
        zip_bytes: 62_176_233,
        zip_sha256: "c3fa2805b924272fc881de98cfbbeb343e9d1192fa93f2b1dfe8753b9ab65018",
        onnx: "real_esrgan_x4plus.onnx",
        data: "real_esrgan_x4plus.data",
    },
];

pub fn model(id: &str) -> Option<&'static Model> {
    MODELS.iter().find(|m| m.id == id)
}

/// The folder in the cache a model is unpacked into, under `models/`.
pub fn model_folder(model: &Model) -> String {
    format!("upscale-{}", model.id)
}

/// The upscaler for a model, from its files in the cache (there or not yet).
pub fn upscaler(cache: &Path, model: &Model) -> Upscaler {
    Upscaler::new(crate::runtime_path(cache), cache.join("models").join(model_folder(model)).join(model.onnx))
}

/// Upscale a picture (straight RGBA) four times, a tile at a time. `run` is the model: it takes
/// a 128 x 128 tile (RGB, 0..1, one plane per channel) and gives back the 512 x 512 one. Alpha is
/// scaled smoothly, without the model. `progress` hears (tiles done, tiles in all), and stops the
/// work by answering false.
pub fn upscale_tiled(width: u32, height: u32, rgba: &[u8], run: &mut dyn FnMut(&[f32]) -> Result<Vec<f32>, String>, progress: &mut dyn FnMut(u32, u32) -> bool) -> Result<(u32, u32, Vec<u8>), String> {
    let (w, h) = (width as usize, height as usize);
    if w == 0 || h == 0 || rgba.len() < w * h * 4 {
        return Err("There is no picture to upscale.".into());
    }
    let s = SCALE as usize;
    let (ow, oh) = (w * s, h * s);
    let mut out = vec![0u8; ow * oh * 4];
    // Each tile keeps the middle `step` pixels of its 128, the margins giving it what is around.
    let step = TILE - 2 * MARGIN;
    let (across, down) = (w.div_ceil(step), h.div_ceil(step));
    let mut input = vec![0f32; 3 * TILE * TILE];
    for ty in 0..down {
        for tx in 0..across {
            let (x0, y0) = (tx * step, ty * step);
            // The tile, starting a margin before what it keeps; the picture's edge is repeated outward.
            for y in 0..TILE {
                let sy = (y0 + y).saturating_sub(MARGIN).min(h - 1);
                for x in 0..TILE {
                    let sx = (x0 + x).saturating_sub(MARGIN).min(w - 1);
                    let p = &rgba[(sy * w + sx) * 4..][..3];
                    for c in 0..3 {
                        input[c * TILE * TILE + y * TILE + x] = p[c] as f32 / 255.0;
                    }
                }
            }
            let answer = run(&input)?;
            let side = TILE * s;
            if answer.len() != 3 * side * side {
                return Err(format!("the model answered with {} numbers where {} were expected", answer.len(), 3 * side * side));
            }
            // Keep the middle: the picture's pixels x0..x0+step, which sit a margin into the tile.
            let (keep_w, keep_h) = (step.min(w - x0) * s, step.min(h - y0) * s);
            for y in 0..keep_h {
                for x in 0..keep_w {
                    let (ax, ay) = (MARGIN * s + x, MARGIN * s + y);
                    let o = ((y0 * s + y) * ow + x0 * s + x) * 4;
                    for c in 0..3 {
                        out[o + c] = (answer[c * side * side + ay * side + ax].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                    }
                }
            }
            if !progress((ty * across + tx + 1) as u32, (across * down) as u32) {
                return Err("Stopped.".into());
            }
        }
    }
    // Alpha: scaled smoothly (most art is opaque, and the model knows nothing of it).
    for y in 0..oh {
        let fy = ((y as f32 + 0.5) / s as f32 - 0.5).clamp(0.0, (h - 1) as f32);
        let (y1, ty) = (fy.floor() as usize, fy.fract());
        let y2 = (y1 + 1).min(h - 1);
        for x in 0..ow {
            let fx = ((x as f32 + 0.5) / s as f32 - 0.5).clamp(0.0, (w - 1) as f32);
            let (x1, tx) = (fx.floor() as usize, fx.fract());
            let x2 = (x1 + 1).min(w - 1);
            let a = |x: usize, y: usize| rgba[(y * w + x) * 4 + 3] as f32;
            let top = a(x1, y1) + (a(x2, y1) - a(x1, y1)) * tx;
            let bottom = a(x1, y2) + (a(x2, y2) - a(x1, y2)) * tx;
            out[(y * ow + x) * 4 + 3] = (top + (bottom - top) * ty + 0.5) as u8;
        }
    }
    Ok((ow as u32, oh as u32, out))
}

/// One of the models, ready to upscale with once its files are in place.
pub struct Upscaler {
    /// The ONNX Runtime library file.
    pub runtime: PathBuf,
    /// The model file (its weights file lies beside it).
    pub model: PathBuf,
    #[cfg(feature = "onnx")]
    loaded: Option<(ort::environment::Environment, ort::session::Session)>,
}

impl Upscaler {
    pub fn new(runtime: impl Into<PathBuf>, model: impl Into<PathBuf>) -> Upscaler {
        Upscaler {
            runtime: runtime.into(),
            model: model.into(),
            #[cfg(feature = "onnx")]
            loaded: None,
        }
    }

    /// Why it cannot run here, if it cannot.
    pub fn unavailable(&self) -> Option<String> {
        if !cfg!(feature = "onnx") {
            return Some("this build was made without ONNX Runtime support".into());
        }
        if !self.runtime.is_file() {
            return Some(format!("ONNX Runtime has not been downloaded ({} is missing)", self.runtime.display()));
        }
        if !self.model.is_file() {
            return Some(format!("the model has not been downloaded ({} is missing)", self.model.display()));
        }
        None
    }

    #[cfg(not(feature = "onnx"))]
    pub fn upscale(&mut self, _: u32, _: u32, _: &[u8], _: &mut dyn FnMut(u32, u32) -> bool) -> Result<(u32, u32, Vec<u8>), String> {
        Err("this build was made without ONNX Runtime support".into())
    }

    /// Upscale a picture (straight RGBA) four times. `progress` hears (tiles done, tiles in all), and stops it by answering false.
    #[cfg(feature = "onnx")]
    pub fn upscale(&mut self, width: u32, height: u32, rgba: &[u8], progress: &mut dyn FnMut(u32, u32) -> bool) -> Result<(u32, u32, Vec<u8>), String> {
        use ort::value::Tensor;
        if let Some(why) = self.unavailable() {
            return Err(why);
        }
        if self.loaded.is_none() {
            let environment = ort::init_from(&self.runtime).map_err(|e| format!("ONNX Runtime could not be loaded: {e}"))?.build().map_err(|e| format!("ONNX Runtime could not be started: {e}"))?;
            let session = ort::session::Session::builder(&environment).and_then(|mut b| b.commit_from_file(&self.model)).map_err(|e| format!("the upscaling model could not be loaded: {e}"))?;
            self.loaded = Some((environment, session));
        }
        let (_, session) = self.loaded.as_mut().expect("just loaded");
        let mut run = |tile: &[f32]| -> Result<Vec<f32>, String> {
            let input = Tensor::from_array((vec![1i64, 3, TILE as i64, TILE as i64], tile.to_vec())).map_err(|e| e.to_string())?;
            let outputs = session.run(ort::inputs!["image" => input]).map_err(|e| format!("upscaling failed: {e}"))?;
            let (_, values) = outputs[0].try_extract_tensor::<f32>().map_err(|e| format!("the model's answer could not be read: {e}"))?;
            Ok(values.to_vec())
        };
        upscale_tiled(width, height, rgba, &mut run, progress)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A stand-in for the model: each pixel of the tile becomes a 4 x 4 block.
    fn blocks(tile: &[f32]) -> Result<Vec<f32>, String> {
        let side = TILE * 4;
        let mut out = vec![0f32; 3 * side * side];
        for c in 0..3 {
            for y in 0..side {
                for x in 0..side {
                    out[c * side * side + y * side + x] = tile[c * TILE * TILE + (y / 4) * TILE + x / 4];
                }
            }
        }
        Ok(out)
    }

    #[test]
    fn tiles_meet_without_seams_and_every_pixel_lands_where_it_belongs() {
        // A picture that is not a whole number of tiles either way, every pixel different.
        let (w, h) = (250u32, 133u32);
        let rgba: Vec<u8> = (0..w * h).flat_map(|i| [(i % 251) as u8, (i / 7 % 253) as u8, (i * 13 % 255) as u8, 255]).collect();
        let mut seen = (0, 0);
        let (ow, oh, out) = upscale_tiled(w, h, &rgba, &mut blocks, &mut |done, all| {
            seen = (done, all);
            true
        })
        .unwrap();
        assert_eq!((ow, oh), (1000, 532));
        // With the stand-in, the result is exactly each pixel made four times larger.
        for y in 0..oh {
            for x in 0..ow {
                let (o, i) = (((y * ow + x) * 4) as usize, (((y / 4) * w + x / 4) * 4) as usize);
                assert_eq!(&out[o..o + 4], &rgba[i..i + 4], "at ({x}, {y})");
            }
        }
        // 104 kept pixels a tile: 3 across and 2 down.
        assert_eq!(seen, (6, 6));
    }

    #[test]
    fn a_tiny_picture_is_one_tile_and_its_alpha_is_scaled_smoothly() {
        let rgba = [10, 20, 30, 0, 10, 20, 30, 255];
        let (ow, oh, out) = upscale_tiled(2, 1, &rgba, &mut blocks, &mut |_, _| true).unwrap();
        assert_eq!((ow, oh), (8, 4));
        let alpha: Vec<u8> = (0..8).map(|x| out[x * 4 + 3]).collect();
        assert_eq!((alpha[0], alpha[7]), (0, 255));
        assert!(alpha.windows(2).all(|p| p[0] <= p[1]) && alpha[3] > 0 && alpha[4] < 255, "{alpha:?}");
        // A model that answers wrongly is caught.
        assert!(upscale_tiled(2, 1, &rgba, &mut |_| Ok(vec![0.0; 10]), &mut |_, _| true).is_err());
        // Stopped after the first tile.
        let big = vec![255u8; 300 * 300 * 4];
        assert_eq!(upscale_tiled(300, 300, &big, &mut blocks, &mut |done, _| done < 1).unwrap_err(), "Stopped.");
    }
}
