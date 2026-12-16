//! Identidad: la cigarra original (sin recortar ni alterar), ícono de ventana y pantalla de carga.
use imago_render::{hex, with_alpha, DrawList, FontId, Fonts, ImageId, Rect};
use std::time::Instant;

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

/// Momento (s) en que empieza a desvanecerse la pantalla de carga si nadie la salta.
pub const INTRO_EXIT: f32 = 5.0;
/// Duración del fundido de salida.
pub const INTRO_FADE: f32 = 0.7;
/// Antes de esto se ignoran clics y teclas (evita saltarla sin querer al abrir).
pub const INTRO_SKIP_AFTER: f32 = 0.3;
const TITLE: &str = "IMAGO";
const TAG: &str = "ASCII / TYPE / IMAGE";

/// Reloj de la pantalla de carga: arranca con el primer cuadro dibujado, no al crear la app.
#[derive(Clone, Debug)]
pub struct Intro {
    pub start: Option<Instant>,
    /// Cuándo empieza el fundido de salida.
    pub exit: f32,
    /// Tiempo fijo (capturas).
    pub frozen: Option<f32>,
}

impl Default for Intro {
    fn default() -> Self {
        Intro { start: None, exit: INTRO_EXIT, frozen: None }
    }
}

impl Intro {
    pub fn elapsed(&mut self, now: Instant) -> f32 {
        if let Some(t) = self.frozen {
            return t;
        }
        let start = *self.start.get_or_insert(now);
        now.saturating_duration_since(start).as_secs_f32()
    }

    /// Clic o tecla: pasa al fundido de salida (nunca lo retrasa).
    pub fn skip(&mut self, t: f32) {
        if t >= INTRO_SKIP_AFTER && self.frozen.is_none() {
            self.exit = self.exit.min(t);
        }
    }
}

/// Estado de cada elemento en un instante (0 = oculto, 1 = completo).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IntroFrame {
    pub title_chars: usize,
    pub cicada: f32,
    pub line1: f32,
    pub line2: f32,
    pub rule: f32,
    pub tag_chars: usize,
    /// Opacidad general (fundido de salida).
    pub fade: f32,
}

fn ease_out(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    1.0 - (1.0 - x).powi(3)
}

fn span(t: f32, a: f32, b: f32) -> f32 {
    ((t - a) / (b - a)).clamp(0.0, 1.0)
}

fn typed(t: f32, a: f32, b: f32, text: &str) -> usize {
    let n = text.chars().count();
    ((span(t, a, b) * n as f32).ceil() as usize).min(n)
}

/// Coreografía: el nombre se escribe, la cigarra emerge despacio, el lema sube, la línea se abre
/// desde el centro, la etiqueta se escribe y todo se sostiene hasta `exit`. `None` = terminó.
pub fn intro_frame(t: f32, exit: f32) -> Option<IntroFrame> {
    if t >= exit + INTRO_FADE {
        return None;
    }
    let fade = 1.0 - ease_out(span(t, exit, exit + INTRO_FADE));
    Some(IntroFrame {
        title_chars: typed(t, 0.25, 0.95, TITLE),
        cicada: ease_out(span(t, 0.7, 2.3)),
        line1: ease_out(span(t, 2.0, 2.7)),
        line2: ease_out(span(t, 2.25, 2.95)),
        rule: ease_out(span(t, 2.85, 3.35)),
        tag_chars: typed(t, 3.05, 3.45, TAG),
        fade,
    })
}

/// Pantalla de carga: composición vertical 04 de la guía de marca, escalada a la ventana,
/// en el estado `f` de su animación. La cigarra solo se funde y se acerca: nunca se recorta ni se tiñe.
pub fn splash(dl: &mut DrawList, fonts: &Fonts, size: (f32, f32), cicada: Option<(ImageId, f32, f32)>, f: &IntroFrame) {
    let alpha = f.fade;
    dl.rect(Rect::new(0.0, 0.0, size.0, size.1), with_alpha(hex(CARBON), alpha));
    // Lienzo de referencia de la composición: 800 × 1100.
    let s = (size.0 / 800.0).min(size.1 / 1100.0).min(1.0);
    let ox = (size.0 - 800.0 * s) / 2.0;
    let oy = (size.1 - 1100.0 * s) / 2.0;
    let white = |a: f32| with_alpha(hex(WARM_WHITE), alpha * a);
    let grey = |a: f32| with_alpha(hex(0x77786F), alpha * a);
    // Texto centrado según el texto completo, para que al escribirse no se desplace.
    let text = |dl: &mut DrawList, font: FontId, px: f32, y_base: f32, tracking: f32, color, full: &str, shown: usize| {
        let px = px * s;
        let w = fonts.measure(font, px, full, tracking) - tracking * px;
        let top = oy + y_base * s - fonts.ascent(font, px);
        let part: String = full.chars().take(shown).collect();
        dl.text_spaced(fonts, font, px, ox + 400.0 * s - w / 2.0, top, color, &part, tracking);
    };
    text(dl, FontId::Mono, 22.0, 105.0, 0.32, white(1.0), TITLE, f.title_chars);
    if let (Some((id, iw, ih)), true) = (cicada, f.cicada > 0.0) {
        let r = contain(Rect::new(ox + 50.0 * s, oy + 290.0 * s, 700.0 * s, 350.0 * s), iw, ih);
        let k = 0.94 + 0.06 * f.cicada;
        let r = Rect::new(r.x + r.w * (1.0 - k) / 2.0, r.y + r.h * (1.0 - k) / 2.0 + (1.0 - f.cicada) * 14.0 * s, r.w * k, r.h * k);
        dl.image(id, r, [255, 255, 255, (alpha * f.cicada * 255.0) as u8]);
    }
    let rise = |p: f32| (1.0 - p) * 12.0;
    text(dl, FontId::Mono, 28.0, 810.0 + rise(f.line1), 0.18, white(f.line1), "THE ART OF", usize::MAX);
    text(dl, FontId::Mono, 28.0, 855.0 + rise(f.line2), 0.18, white(f.line2), "TRANSFORMATION.", usize::MAX);
    if f.rule > 0.0 {
        let w = 300.0 * s * f.rule;
        dl.rect(Rect::new(ox + 400.0 * s - w / 2.0, oy + 930.0 * s, w, 1.0), grey(1.0));
    }
    text(dl, FontId::Mono, 13.0, 980.0, 0.3, grey(1.0), TAG, f.tag_chars);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intro_starts_empty_and_builds_in_order() {
        let f = intro_frame(0.0, INTRO_EXIT).unwrap();
        assert_eq!((f.title_chars, f.tag_chars), (0, 0));
        assert_eq!(f.cicada, 0.0);
        assert_eq!(f.fade, 1.0);
        // Primero el nombre, luego la cigarra, luego el lema, la línea y la etiqueta.
        let first = |pick: &dyn Fn(&IntroFrame) -> bool| (0..600).map(|i| i as f32 / 100.0).find(|t| pick(&intro_frame(*t, INTRO_EXIT).unwrap())).unwrap();
        let title = first(&|f| f.title_chars > 0);
        let cicada = first(&|f| f.cicada > 0.0);
        let line1 = first(&|f| f.line1 > 0.0);
        let line2 = first(&|f| f.line2 > 0.0);
        let rule = first(&|f| f.rule > 0.0);
        let tag = first(&|f| f.tag_chars > 0);
        assert!(title < cicada && cicada < line1 && line1 < line2 && line2 < rule && rule < tag, "{title} {cicada} {line1} {line2} {rule} {tag}");
    }

    #[test]
    fn intro_holds_full_composition_before_exit() {
        let f = intro_frame(INTRO_EXIT - 0.01, INTRO_EXIT).unwrap();
        assert_eq!(f.title_chars, 5);
        assert_eq!(f.tag_chars, "ASCII / TYPE / IMAGE".chars().count());
        assert!(f.cicada == 1.0 && f.line1 == 1.0 && f.line2 == 1.0 && f.rule == 1.0 && f.fade == 1.0);
        // Al menos un segundo y medio con todo a la vista.
        let full = (0..600).map(|i| i as f32 / 100.0).find(|t| intro_frame(*t, INTRO_EXIT).unwrap().tag_chars == 20).unwrap();
        assert!(INTRO_EXIT - full >= 1.5, "{full}");
    }

    #[test]
    fn intro_fades_out_and_ends() {
        let mid = intro_frame(INTRO_EXIT + INTRO_FADE / 2.0, INTRO_EXIT).unwrap();
        assert!(mid.fade > 0.0 && mid.fade < 1.0);
        assert!(intro_frame(INTRO_EXIT + INTRO_FADE + 0.01, INTRO_EXIT).is_none());
    }

    #[test]
    fn skip_shortens_but_not_instantly() {
        let mut i = Intro::default();
        i.skip(0.1);
        assert_eq!(i.exit, INTRO_EXIT, "ignora clics del arranque");
        i.skip(1.0);
        assert_eq!(i.exit, 1.0);
        i.skip(3.0);
        assert_eq!(i.exit, 1.0, "un segundo clic no lo alarga");
        assert!(intro_frame(1.0 + INTRO_FADE + 0.01, i.exit).is_none());
    }

    #[test]
    fn intro_clock_starts_on_first_frame() {
        let mut i = Intro::default();
        let t0 = Instant::now() + std::time::Duration::from_secs(5);
        assert_eq!(i.elapsed(t0), 0.0);
        assert!((i.elapsed(t0 + std::time::Duration::from_millis(500)) - 0.5).abs() < 1e-3);
        let mut still = Intro { frozen: Some(2.0), ..Intro::default() };
        assert_eq!(still.elapsed(t0), 2.0);
    }
}
