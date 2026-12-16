//! Conversión a gris (Rec. 601) y HSV con la convención de 8 bits de OpenCV.
use crate::{GrayImage, Rgb, RgbImage};

/// Luminancia de un color: `0.299R + 0.587G + 0.114B`, redondeada.
pub fn luma(c: Rgb) -> u8 {
    (0.299 * c.r as f32 + 0.587 * c.g as f32 + 0.114 * c.b as f32).round().clamp(0.0, 255.0) as u8
}

pub fn to_gray(img: &RgbImage) -> GrayImage {
    GrayImage { width: img.width, height: img.height, data: img.data.iter().map(|&c| luma(c)).collect() }
}

/// RGB → HSV con H en 0..180 y S, V en 0..255 (como `cv2.COLOR_RGB2HSV`).
pub fn rgb_to_hsv(c: Rgb) -> (u8, u8, u8) {
    let (r, g, b) = (c.r as f32, c.g as f32, c.b as f32);
    let v = r.max(g).max(b);
    let mn = r.min(g).min(b);
    let diff = v - mn;
    let s = if v > 0.0 { 255.0 * diff / v } else { 0.0 };
    let mut h = if diff == 0.0 {
        0.0
    } else if v == r {
        60.0 * (g - b) / diff
    } else if v == g {
        120.0 + 60.0 * (b - r) / diff
    } else {
        240.0 + 60.0 * (r - g) / diff
    };
    if h < 0.0 {
        h += 360.0;
    }
    let h = ((h / 2.0).round() as u32 % 180) as u8;
    (h, s.round() as u8, v as u8)
}

/// HSV (H 0..180, S y V 0..255) → RGB.
pub fn hsv_to_rgb(h: u8, s: u8, v: u8) -> Rgb {
    let hd = (h as f32 * 2.0) % 360.0;
    let s = s as f32 / 255.0;
    let v = v as f32;
    let c = v * s;
    let x = c * (1.0 - ((hd / 60.0) % 2.0 - 1.0).abs());
    let m = v - c;
    let (r, g, b) = match (hd / 60.0) as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let q = |t: f32| (t + m).round().clamp(0.0, 255.0) as u8;
    Rgb::new(q(r), q(g), q(b))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Rgb, RgbImage};

    fn gray_of(c: Rgb) -> u8 {
        to_gray(&RgbImage::new(1, 1, c)).data[0]
    }

    #[test]
    fn gray_weights() {
        assert_eq!(gray_of(Rgb::new(255, 0, 0)), 76);
        assert_eq!(gray_of(Rgb::new(0, 255, 0)), 150);
        assert_eq!(gray_of(Rgb::new(0, 0, 255)), 29);
        assert_eq!(gray_of(Rgb::new(255, 255, 255)), 255);
    }

    #[test]
    fn hsv_primaries() {
        assert_eq!(rgb_to_hsv(Rgb::new(255, 0, 0)), (0, 255, 255));
        assert_eq!(rgb_to_hsv(Rgb::new(0, 255, 0)), (60, 255, 255));
        assert_eq!(rgb_to_hsv(Rgb::new(0, 0, 255)), (120, 255, 255));
        assert_eq!(rgb_to_hsv(Rgb::new(128, 128, 128)), (0, 0, 128));
    }

    #[test]
    fn hsv_roundtrip() {
        let mut s: u32 = 42;
        let mut next = || {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223);
            (s >> 24) as u8
        };
        for _ in 0..1000 {
            let c = Rgb::new(next(), next(), next());
            let (h, sat, v) = rgb_to_hsv(c);
            let back = hsv_to_rgb(h, sat, v);
            for (a, b) in [(c.r, back.r), (c.g, back.g), (c.b, back.b)] {
                assert!((a as i32 - b as i32).abs() <= 5, "{c:?} -> {back:?}");
            }
        }
    }
}
