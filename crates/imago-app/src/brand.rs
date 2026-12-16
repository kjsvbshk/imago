//! Identidad: la cigarra original (sin recortar ni alterar), ícono de ventana y pantalla de carga.
use imago_render::{hex, with_alpha, DrawList, FontId, Fonts, ImageId, Rect};

pub const CICADA_WEBP: &[u8] = include_bytes!("../../../brand/assets/cicada-original.webp");
pub const CARBON: u32 = 0x101110;
pub const WARM_WHITE: u32 = 0xF5F4ED;

/// La cigarra decodificada en RGBA8.
pub fn cicada_rgba() -> (u32, u32, Vec<u8>) {
    match image::load_from_memory(CICADA_WEBP) {
        Ok(img) => {
            let rgba = img.to_rgba8();
            (rgba.width(), rgba.height(), rgba.into_raw())
        }
        Err(_) => (1, 1, vec![0x10, 0x11, 0x10, 255]),
    }
}

/// Ícono cuadrado: la cigarra completa, centrada y escalada sin recortar sobre Carbon.
pub fn icon_rgba(size: u32) -> Vec<u8> {
    let Ok(img) = image::load_from_memory(CICADA_WEBP) else { return vec![0x10; (size * size * 4) as usize] };
    let (w, h) = (img.width() as f32, img.height() as f32);
    let s = size as f32 / w.max(h);
    let (nw, nh) = ((w * s).round().max(1.0) as u32, (h * s).round().max(1.0) as u32);
    let small = img.resize_exact(nw, nh, image::imageops::FilterType::Lanczos3).to_rgba8();
    let mut out = image::RgbaImage::from_pixel(size, size, image::Rgba([0x10, 0x11, 0x10, 255]));
    image::imageops::overlay(&mut out, &small, ((size - nw) / 2) as i64, ((size - nh) / 2) as i64);
    out.into_raw()
}

/// Rectángulo donde cabe una imagen `iw × ih` dentro de `r` sin recortar (object-fit: contain).
pub fn contain(r: Rect, iw: f32, ih: f32) -> Rect {
    let s = (r.w / iw).min(r.h / ih);
    r.centered(iw * s, ih * s)
}

/// Pantalla de carga: composición vertical 04 de la guía de marca, escalada a la ventana.
pub fn splash(dl: &mut DrawList, fonts: &Fonts, size: (f32, f32), cicada: Option<(ImageId, f32, f32)>, alpha: f32) {
    let bg = with_alpha(hex(CARBON), alpha);
    dl.rect(Rect::new(0.0, 0.0, size.0, size.1), bg);
    // Lienzo de referencia de la composición: 800 × 1100.
    let s = (size.0 / 800.0).min(size.1 / 1100.0).min(1.0);
    let ox = (size.0 - 800.0 * s) / 2.0;
    let oy = (size.1 - 1100.0 * s) / 2.0;
    let white = with_alpha(hex(WARM_WHITE), alpha);
    let grey = with_alpha(hex(0x77786F), alpha);
    let center_text = |dl: &mut DrawList, font: FontId, px: f32, y_base: f32, tracking: f32, color, t: &str| {
        let px = px * s;
        let w = fonts.measure(font, px, t, tracking) - tracking * px;
        let top = oy + y_base * s - fonts.ascent(font, px);
        dl.text_spaced(fonts, font, px, ox + 400.0 * s - w / 2.0, top, color, t, tracking);
    };
    center_text(dl, FontId::Mono, 22.0, 105.0, 0.32, white, "IMAGO");
    if let Some((id, iw, ih)) = cicada {
        let r = contain(Rect::new(ox + 50.0 * s, oy + 290.0 * s, 700.0 * s, 350.0 * s), iw, ih);
        dl.image(id, r, [255, 255, 255, (alpha * 255.0) as u8]);
    }
    center_text(dl, FontId::Mono, 28.0, 810.0, 0.18, white, "THE ART OF");
    center_text(dl, FontId::Mono, 28.0, 855.0, 0.18, white, "TRANSFORMATION.");
    dl.rect(Rect::new(ox + 250.0 * s, oy + 930.0 * s, 300.0 * s, 1.0), grey);
    center_text(dl, FontId::Mono, 13.0, 980.0, 0.3, grey, "ASCII / TYPE / IMAGE");
}
