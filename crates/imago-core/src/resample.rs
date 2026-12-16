//! Reescalado por área y recorte "cover".
use crate::{Rgb, RgbImage};

/// Para cada índice destino, los índices fuente que cubre y su peso (cobertura fraccional).
fn spans(src: u32, dst: u32) -> Vec<Vec<(u32, f32)>> {
    let scale = src as f64 / dst as f64;
    (0..dst)
        .map(|d| {
            let a = d as f64 * scale;
            let b = ((d + 1) as f64 * scale).min(src as f64);
            let mut out = Vec::new();
            let mut i = a.floor() as u32;
            while (i as f64) < b && i < src {
                let lo = a.max(i as f64);
                let hi = b.min((i + 1) as f64);
                let w = (hi - lo) as f32;
                if w > 1e-9 {
                    out.push((i, w));
                }
                i += 1;
            }
            out
        })
        .collect()
}

/// Reescala promediando el área fuente que cubre cada píxel destino (como `INTER_AREA`).
pub fn resize_area(img: &RgbImage, w: u32, h: u32) -> RgbImage {
    let xs = spans(img.width, w);
    let ys = spans(img.height, h);
    let mut out = RgbImage::new(w, h, Rgb::default());
    for (dy, yspan) in ys.iter().enumerate() {
        for (dx, xspan) in xs.iter().enumerate() {
            let (mut r, mut g, mut b, mut total) = (0f32, 0f32, 0f32, 0f32);
            for &(sy, wy) in yspan {
                for &(sx, wx) in xspan {
                    let c = img.get(sx, sy);
                    let wgt = wx * wy;
                    r += c.r as f32 * wgt;
                    g += c.g as f32 * wgt;
                    b += c.b as f32 * wgt;
                    total += wgt;
                }
            }
            let q = |v: f32| (v / total).round().clamp(0.0, 255.0) as u8;
            out.set(dx as u32, dy as u32, Rgb::new(q(r), q(g), q(b)));
        }
    }
    out
}

/// Recorta (sin escalar) al mayor rectángulo con proporción `aspect` (ancho/alto).
/// Centra en X; en Y usa `y_align` (0 = arriba, 1 = abajo).
pub fn cover_crop(img: &RgbImage, aspect: f32, y_align: f32) -> RgbImage {
    let (w, h) = (img.width, img.height);
    let src_aspect = w as f32 / h as f32;
    let (cw, ch, x0, y0) = if src_aspect > aspect {
        let cw = ((h as f32 * aspect).round() as u32).clamp(1, w);
        (cw, h, (w - cw) / 2, 0)
    } else {
        let ch = ((w as f32 / aspect).round() as u32).clamp(1, h);
        let y0 = ((h - ch) as f32 * y_align.clamp(0.0, 1.0)) as u32;
        (w, ch, 0, y0)
    };
    let mut out = RgbImage::new(cw, ch, Rgb::default());
    for y in 0..ch {
        for x in 0..cw {
            out.set(x, y, img.get(x0 + x, y0 + y));
        }
    }
    out
}

/// Filas que corresponden a `cols` columnas para un lienzo de proporción `aspect` (ancho/alto)
/// con celdas de `cell_w × cell_h`.
pub fn rows_for(cols: u32, aspect: f32, cell_w: f32, cell_h: f32) -> u32 {
    ((cols as f32 * cell_w / (aspect * cell_h)).round() as u32).max(1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rgb;

    fn g(v: u8) -> Rgb {
        Rgb::new(v, v, v)
    }

    #[test]
    fn area_downscale_averages_blocks() {
        let mut img = RgbImage::new(4, 4, g(0));
        let vals = [[0u8, 100], [200, 40]];
        for y in 0..4 {
            for x in 0..4 {
                img.set(x, y, g(vals[(y / 2) as usize][(x / 2) as usize]));
            }
        }
        let out = resize_area(&img, 2, 2);
        assert_eq!(out.get(0, 0), g(0));
        assert_eq!(out.get(1, 0), g(100));
        assert_eq!(out.get(0, 1), g(200));
        assert_eq!(out.get(1, 1), g(40));
    }

    #[test]
    fn area_uniform_stays_uniform() {
        let img = RgbImage::new(37, 23, Rgb::new(10, 20, 30));
        let out = resize_area(&img, 7, 5);
        assert!(out.data.iter().all(|&c| c == Rgb::new(10, 20, 30)));
    }

    #[test]
    fn area_upscale_small_image() {
        let img = RgbImage::new(20, 12, g(77));
        let out = resize_area(&img, 160, 80);
        assert_eq!(out.data.len(), 12800);
        assert!(out.data.iter().all(|&c| c == g(77)));
    }

    #[test]
    fn cover_crop_wide_to_portrait() {
        let mut img = RgbImage::new(400, 200, g(0));
        for y in 0..200 {
            img.set(120, y, g(255));
        }
        let out = cover_crop(&img, 0.8, 0.3);
        assert_eq!((out.width, out.height), (160, 200));
        assert_eq!(out.get(0, 0), g(255));
        assert_eq!(out.get(1, 0), g(0));
    }

    #[test]
    fn cover_crop_y_align() {
        let mut img = RgbImage::new(100, 300, g(0));
        for x in 0..100 {
            img.set(x, 60, g(255));
        }
        let out = cover_crop(&img, 1.0, 0.3);
        assert_eq!((out.width, out.height), (100, 100));
        assert_eq!(out.get(5, 0), g(255));
    }

    #[test]
    fn rows_for_default() {
        assert_eq!(rows_for(160, 1080.0 / 1350.0, 0.6, 1.0), 120);
    }
}
