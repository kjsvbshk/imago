//! Conversor imagen → rejilla de celdas (paridad con `docs/reference/load_grid.py`).
use crate::clahe::clahe;
use crate::color::{hsv_to_rgb, rgb_to_hsv, to_gray};
use crate::dither::{dither_fs, quantize};
use crate::ramp::{preset, Ramp};
use crate::resample::{cover_crop, resize_area};
use crate::{Cell, CellGrid, GrayImage, RgbImage};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dither {
    None,
    FloydSteinberg,
}

/// Parámetros de conversión. `color_clahe` o `lum_clahe` ≤ 0 desactivan ese CLAHE.
#[derive(Clone, Debug, PartialEq)]
pub struct ConvertParams {
    pub cols: u32,
    pub rows: u32,
    pub y_align: f32,
    pub saturation: f32,
    pub color_clahe: f32,
    pub brightness_mul: f32,
    pub brightness_add: f32,
    pub lum_clahe: f32,
    pub clahe_tiles: u32,
    pub gamma: f32,
    pub ramp: Ramp,
    pub dither: Dither,
    pub invert: bool,
}

impl Default for ConvertParams {
    fn default() -> Self {
        ConvertParams {
            cols: 160,
            rows: 100,
            y_align: 0.3,
            saturation: 1.25,
            color_clahe: 2.0,
            brightness_mul: 1.3,
            brightness_add: 25.0,
            lum_clahe: 2.5,
            clahe_tiles: 8,
            gamma: 0.8,
            ramp: preset("clasico").expect("preset clasico"),
            dither: Dither::None,
            invert: false,
        }
    }
}

fn maybe_clahe(img: &GrayImage, clip: f32, tiles: u32) -> GrayImage {
    if clip > 0.0 { clahe(img, clip, tiles, tiles) } else { img.clone() }
}

/// Convierte `img` a una rejilla `cols × rows`; `aspect` = ancho/alto del lienzo de salida.
pub fn convert(img: &RgbImage, p: &ConvertParams, aspect: f32) -> CellGrid {
    let (cols, rows) = (p.cols.max(1), p.rows.max(1));
    let cropped = cover_crop(img, aspect, p.y_align);
    let small = resize_area(&cropped, cols, rows);

    // Color por celda: saturación, CLAHE sobre V, brillo.
    let hsv: Vec<(u8, u8, u8)> = small.data.iter().map(|&c| rgb_to_hsv(c)).collect();
    let v_img = GrayImage { width: cols, height: rows, data: hsv.iter().map(|h| h.2).collect() };
    let v_eq = maybe_clahe(&v_img, p.color_clahe, p.clahe_tiles);
    let colors: Vec<_> = hsv
        .iter()
        .zip(&v_eq.data)
        .map(|(&(h, s, _), &v)| {
            let s = (s as f32 * p.saturation).clamp(0.0, 255.0) as u8;
            let v = (v as f32 * p.brightness_mul + p.brightness_add).clamp(0.0, 255.0) as u8;
            hsv_to_rgb(h, s, v)
        })
        .collect();

    // Luminancia: gris → CLAHE → 0..1 → min-max → invertir → gamma.
    let gray = maybe_clahe(&to_gray(&small), p.lum_clahe, p.clahe_tiles);
    let mut lum: Vec<f32> = gray.data.iter().map(|&v| v as f32 / 255.0).collect();
    let (mn, mx) = lum.iter().fold((f32::MAX, f32::MIN), |(a, b), &l| (a.min(l), b.max(l)));
    let range = mx - mn;
    for l in lum.iter_mut() {
        let mut v = if range > 1e-6 { (*l - mn) / range } else { 0.0 };
        if p.invert {
            v = 1.0 - v;
        }
        *l = v.powf(p.gamma);
    }

    let levels = p.ramp.len();
    let idx = match p.dither {
        Dither::None => quantize(&lum, levels),
        Dither::FloydSteinberg => dither_fs(&lum, cols, rows, levels),
    };
    CellGrid {
        cols,
        rows,
        cells: idx.iter().zip(colors).map(|(&i, fg)| Cell { ch: p.ramp.get(i), fg }).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Rgb, RgbImage};

    fn gradient(w: u32, h: u32) -> RgbImage {
        let mut img = RgbImage::new(w, h, Rgb::default());
        for y in 0..h {
            for x in 0..w {
                let v = (x * 255 / (w - 1)) as u8;
                img.set(x, y, Rgb::new(v, v, v));
            }
        }
        img
    }

    fn params(cols: u32, rows: u32) -> ConvertParams {
        ConvertParams { cols, rows, ..Default::default() }
    }

    #[test]
    fn convert_dimensions() {
        let g = convert(&gradient(300, 200), &params(80, 40), 1.5);
        assert_eq!((g.cols, g.rows, g.cells.len()), (80, 40, 3200));
    }

    #[test]
    fn convert_flat_image_no_nan() {
        let img = RgbImage::new(50, 50, Rgb::new(90, 90, 90));
        let p = params(20, 10);
        let g = convert(&img, &p, 2.0);
        assert!(g.cells.iter().all(|c| c.ch == p.ramp.get(0)));
    }

    #[test]
    fn convert_gradient_monotonic() {
        let p = ConvertParams { lum_clahe: 0.0, ..params(40, 10) };
        let g = convert(&gradient(400, 100), &p, 4.0);
        let idx = |c: char| p.ramp.chars().iter().position(|&x| x == c).unwrap();
        for r in 0..g.rows {
            for c in 1..g.cols {
                assert!(idx(g.get(c, r).ch) >= idx(g.get(c - 1, r).ch), "fila {r} col {c}");
            }
        }
        assert_eq!(g.get(0, 0).ch, ' ');
        assert_eq!(g.get(39, 0).ch, '@');
    }

    #[test]
    fn convert_invert_flips() {
        let p = ConvertParams { invert: true, lum_clahe: 0.0, ..params(40, 10) };
        let g = convert(&gradient(400, 100), &p, 4.0);
        assert_eq!(g.get(39, 0).ch, ' ');
        assert_eq!(g.get(0, 0).ch, '@');
    }

    #[test]
    fn convert_with_dither_runs() {
        let p = ConvertParams { dither: Dither::FloydSteinberg, ..params(40, 10) };
        let g = convert(&gradient(400, 100), &p, 4.0);
        assert_eq!(g.cells.len(), 400);
    }
}
