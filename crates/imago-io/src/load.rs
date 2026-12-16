use anyhow::{Context, Result};
use imago_core::{Rgb, RgbImage};
use std::path::Path;

/// Fondo sobre el que se compone la transparencia (carbón de la marca).
pub const CARBON: Rgb = Rgb::new(0x10, 0x11, 0x10);

/// Carga PNG/JPEG/WebP como RGB8; el alfa se compone sobre `#101110`.
pub fn load_image(path: &Path) -> Result<RgbImage> {
    let dynimg = image::open(path).with_context(|| format!("no se pudo abrir la imagen {}", path.display()))?;
    let rgba = dynimg.to_rgba8();
    let (w, h) = rgba.dimensions();
    let mut out = RgbImage::new(w, h, CARBON);
    for (x, y, px) in rgba.enumerate_pixels() {
        let [r, g, b, a] = px.0;
        let a = a as f32 / 255.0;
        let mix = |c: u8, bg: u8| (c as f32 * a + bg as f32 * (1.0 - a)).round() as u8;
        out.set(x, y, Rgb::new(mix(r, CARBON.r), mix(g, CARBON.g), mix(b, CARBON.b)));
    }
    Ok(out)
}
