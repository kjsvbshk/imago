//! CLAHE (ecualización adaptativa de histograma con límite de contraste), equivalente a
//! `cv2.createCLAHE(clip_limit, (tiles_x, tiles_y)).apply(img)`.
use crate::GrayImage;

/// Índice con reflexión `BORDER_REFLECT_101` (…, 2, 1 | 0, 1, 2, …, n-1 | n-2, …).
fn reflect101(i: i64, n: i64) -> i64 {
    if n == 1 {
        return 0;
    }
    let period = 2 * (n - 1);
    let m = i.rem_euclid(period);
    if m < n { m } else { period - m }
}

pub fn clahe(img: &GrayImage, clip_limit: f32, tiles_x: u32, tiles_y: u32) -> GrayImage {
    let (w, h) = (img.width as i64, img.height as i64);
    let (tx, ty) = (tiles_x.max(1) as i64, tiles_y.max(1) as i64);
    // Igual que OpenCV: si alguna dimensión no es múltiplo, se rellenan AMBAS con
    // `tiles - (n % tiles)` (una dimensión ya múltiplo crece una tesela completa).
    let (pw, ph) = if w % tx != 0 || h % ty != 0 { (w + tx - w % tx, h + ty - h % ty) } else { (w, h) };
    let (tw, th) = (pw / tx, ph / ty);
    let area = (tw * th) as f32;
    let px = |x: i64, y: i64| img.data[(reflect101(y, h) * w + reflect101(x, w)) as usize];

    let clip = if clip_limit > 0.0 { ((clip_limit * area / 256.0) as i64).max(1) } else { i64::MAX };
    let scale = 255.0 / area;
    let mut luts = vec![[0u8; 256]; (tx * ty) as usize];
    for j in 0..ty {
        for i in 0..tx {
            let mut hist = [0i64; 256];
            for y in j * th..(j + 1) * th {
                for x in i * tw..(i + 1) * tw {
                    hist[px(x, y) as usize] += 1;
                }
            }
            if clip != i64::MAX {
                let mut clipped = 0;
                for b in hist.iter_mut() {
                    if *b > clip {
                        clipped += *b - clip;
                        *b = clip;
                    }
                }
                let batch = clipped / 256;
                let mut residual = clipped - batch * 256;
                for b in hist.iter_mut() {
                    *b += batch;
                }
                if residual > 0 {
                    let step = (256 / residual).max(1) as usize;
                    let mut k = 0;
                    while k < 256 && residual > 0 {
                        hist[k] += 1;
                        residual -= 1;
                        k += step;
                    }
                }
            }
            let lut = &mut luts[(j * tx + i) as usize];
            let mut sum = 0i64;
            for v in 0..256 {
                sum += hist[v];
                lut[v] = (sum as f32 * scale).round_ties_even().clamp(0.0, 255.0) as u8;
            }
        }
    }

    let mut out = GrayImage::new(img.width, img.height, 0);
    // Como OpenCV: multiplicar por el recíproco (no dividir) para coincidir bit a bit.
    let (inv_tw, inv_th) = (1.0f32 / tw as f32, 1.0f32 / th as f32);
    for y in 0..h {
        let tyf = y as f32 * inv_th - 0.5;
        let ty1 = tyf.floor() as i64;
        let ya = tyf - ty1 as f32;
        let (ty1c, ty2c) = (ty1.max(0), (ty1 + 1).min(ty - 1));
        for x in 0..w {
            let txf = x as f32 * inv_tw - 0.5;
            let tx1 = txf.floor() as i64;
            let xa = txf - tx1 as f32;
            let (tx1c, tx2c) = (tx1.max(0), (tx1 + 1).min(tx - 1));
            let v = img.data[(y * w + x) as usize] as usize;
            let l = |jj: i64, ii: i64| luts[(jj * tx + ii) as usize][v] as f32;
            let res = (l(ty1c, tx1c) * (1.0 - xa) + l(ty1c, tx2c) * xa) * (1.0 - ya)
                + (l(ty2c, tx1c) * (1.0 - xa) + l(ty2c, tx2c) * xa) * ya;
            out.data[(y * w + x) as usize] = res.round_ties_even().clamp(0.0, 255.0) as u8;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::GrayImage;

    #[test]
    fn clahe_constant_image_is_stable() {
        let img = GrayImage::new(64, 64, 100);
        let out = clahe(&img, 2.5, 8, 8);
        let first = out.data[0];
        assert!(out.data.iter().all(|&v| v == first));
    }

    #[test]
    fn clahe_increases_contrast() {
        let mut img = GrayImage::new(64, 64, 0);
        for y in 0..64 {
            for x in 0..64 {
                img.set(x, y, (100 + x * 40 / 63) as u8);
            }
        }
        let out = clahe(&img, 2.5, 8, 8);
        let (mn, mx) = (*out.data.iter().min().unwrap(), *out.data.iter().max().unwrap());
        // Valores de referencia de cv2.createCLAHE(2.5, (8, 8)) sobre la misma imagen.
        assert_eq!((mn, mx), (108, 167));
        assert!(mx - mn > 40, "debe superar el rango de entrada (40)");
    }

    #[test]
    fn clahe_matches_opencv_when_only_one_side_is_multiple() {
        // 160 es múltiplo de 8 pero 100 no: OpenCV rellena también el ancho una tesela completa.
        let mut img = GrayImage::new(160, 100, 0);
        for y in 0..100u32 {
            for x in 0..160u32 {
                img.set(x, y, ((x * 7 + y * 13 + (x * y) % 11) % 256) as u8);
            }
        }
        let out = clahe(&img, 2.5, 8, 8);
        let sum: u64 = out.data.iter().map(|&v| v as u64).sum();
        // Valores de cv2.createCLAHE(2.5, (8, 8)).apply(img).
        assert_eq!((out.get(0, 0), out.get(80, 50), out.get(159, 99), out.get(121, 37)), (3, 196, 133, 47));
        assert_eq!(sum, 2073550);
    }

    #[test]
    fn clahe_non_multiple_size() {
        let img = GrayImage::new(61, 37, 50);
        let out = clahe(&img, 2.0, 8, 8);
        assert_eq!((out.width, out.height), (61, 37));
    }

    #[test]
    fn clahe_is_monotonic_in_tile() {
        let mut img = GrayImage::new(32, 32, 0);
        for y in 0..32 {
            for x in 0..32 {
                img.set(x, y, ((x * 7 + y * 3) % 256) as u8);
            }
        }
        let out = clahe(&img, 2.0, 1, 1);
        let mut pairs: Vec<(u8, u8)> = img.data.iter().copied().zip(out.data.iter().copied()).collect();
        pairs.sort();
        for w in pairs.windows(2) {
            assert!(w[1].1 >= w[0].1, "{:?}", w);
        }
    }
}
