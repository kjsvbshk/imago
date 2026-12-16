//! Cuantización de luminancia a niveles de rampa, con y sin dithering.

/// `round(l * (levels-1))`, saturado a `0..levels`.
pub fn quantize(lum: &[f32], levels: usize) -> Vec<usize> {
    let n = levels.max(1) - 1;
    lum.iter()
        .map(|&l| {
            let l = if l.is_nan() { 0.0 } else { l.clamp(0.0, 1.0) };
            ((l * n as f32).round() as usize).min(n)
        })
        .collect()
}

/// Floyd–Steinberg (7/16, 3/16, 5/16, 1/16) con recorrido serpentina.
pub fn dither_fs(lum: &[f32], cols: u32, rows: u32, levels: usize) -> Vec<usize> {
    let (w, h) = (cols as usize, rows as usize);
    let n = (levels.max(1) - 1) as f32;
    let mut buf: Vec<f32> = lum.iter().map(|&l| if l.is_nan() { 0.0 } else { l.clamp(0.0, 1.0) }).collect();
    let mut out = vec![0usize; w * h];
    if n == 0.0 {
        return out;
    }
    for y in 0..h {
        let ltr = y % 2 == 0;
        let dir: isize = if ltr { 1 } else { -1 };
        for k in 0..w {
            let x = if ltr { k } else { w - 1 - k };
            let i = y * w + x;
            let old = buf[i];
            let q = (old.clamp(0.0, 1.0) * n).round();
            out[i] = q as usize;
            let err = old - q / n;
            let mut push = |dx: isize, dy: usize, f: f32| {
                let nx = x as isize + dx;
                let ny = y + dy;
                if nx >= 0 && (nx as usize) < w && ny < h {
                    buf[ny * w + nx as usize] += err * f;
                }
            };
            push(dir, 0, 7.0 / 16.0);
            push(-dir, 1, 3.0 / 16.0);
            push(0, 1, 5.0 / 16.0);
            push(dir, 1, 1.0 / 16.0);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quantize_matches_rounding() {
        assert_eq!(quantize(&[0.0, 0.5, 1.0], 3), vec![0, 1, 2]);
        assert_eq!(quantize(&[-0.2, 1.7], 3), vec![0, 2]);
    }

    #[test]
    fn dither_preserves_mean() {
        let lum = vec![0.3f32; 64 * 64];
        let q = dither_fs(&lum, 64, 64, 2);
        let ones = q.iter().filter(|&&v| v == 1).count() as f32 / q.len() as f32;
        assert!((0.27..=0.33).contains(&ones), "{ones}");
    }

    #[test]
    fn dither_extremes_untouched() {
        assert!(dither_fs(&vec![0.0; 100], 10, 10, 5).iter().all(|&v| v == 0));
        assert!(dither_fs(&vec![1.0; 100], 10, 10, 5).iter().all(|&v| v == 4));
    }
}
