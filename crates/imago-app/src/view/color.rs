//! Selector de color: 12 muestras y un campo hexadecimal.
use imago_render::{FontId, Rect};
use imago_ui::Ui;

pub const SWATCHES: [[u8; 3]; 12] = [
    [0xF5, 0xF4, 0xED],
    [0xFF, 0xFF, 0xFF],
    [0x8A, 0x8A, 0x84],
    [0x3A, 0x3A, 0x36],
    [0xFF, 0x5E, 0x3A],
    [0xFF, 0xB0, 0x00],
    [0xF7, 0xE2, 0x6B],
    [0xB7, 0xF7, 0x74],
    [0x3A, 0xD6, 0xC4],
    [0x4A, 0x9D, 0xFF],
    [0x7A, 0x5C, 0xFF],
    [0xFF, 0x5C, 0xC8],
];

pub fn to_hex(c: [u8; 3]) -> String {
    format!("{:02X}{:02X}{:02X}", c[0], c[1], c[2])
}

/// "#a1b2c3", "A1B2C3" → color.
pub fn parse_hex(s: &str) -> Option<[u8; 3]> {
    let s = s.trim().trim_start_matches('#');
    if s.len() != 6 || !s.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let v = u32::from_str_radix(s, 16).ok()?;
    Some([(v >> 16) as u8, (v >> 8) as u8, v as u8])
}

/// Dibuja el selector; devuelve (cambió, alto usado).
pub fn picker(ui: &mut Ui, id: &str, x: f32, y: f32, w: f32, c: &mut [u8; 3], buf: &mut String) -> (bool, f32) {
    let t = ui.t;
    let n = 6.0;
    let gap = 4.0;
    let s = ((w - gap * (n - 1.0)) / n).min(26.0);
    let mut changed = false;
    for (i, sw) in SWATCHES.iter().enumerate() {
        let r = Rect::new(x + (i % 6) as f32 * (s + gap), y + (i / 6) as f32 * (s + gap), s, s);
        let resp = ui.interact(&format!("{id}.sw.{i}"), r);
        ui.dl.round_rect(r, 6.0, [sw[0], sw[1], sw[2], 255]);
        let on = *sw == *c;
        if on || resp.hovered {
            ui.dl.round_rect_stroke(r.inset(-2.0), 8.0, 1.5, if on { t.accent } else { t.muted });
        }
        if resp.clicked {
            *c = *sw;
            changed = true;
        }
    }
    let fy = y + 2.0 * (s + gap) + 4.0;
    ui.dl.round_rect(Rect::new(x, fy, 26.0, 26.0), 6.0, [c[0], c[1], c[2], 255]);
    ui.dl.round_rect_stroke(Rect::new(x, fy, 26.0, 26.0), 6.0, 1.0, imago_render::with_alpha(t.text, 0.15));
    ui.text_v(FontId::Mono, 11.0, x + 34.0, fy + 13.0, t.muted, "#", 0.0);
    if !ui.state.typing() || changed {
        *buf = to_hex(*c);
    }
    let fr = Rect::new(x + 46.0, fy, (w - 46.0).min(110.0), 26.0);
    if ui.text_field(&format!("{id}.hex"), fr, buf) {
        if let Some(v) = parse_hex(buf) {
            if v != *c {
                *c = v;
                changed = true;
            }
        }
    }
    (changed, fy + 26.0 - y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_roundtrip() {
        assert_eq!(parse_hex("#FF5E3A"), Some([0xFF, 0x5E, 0x3A]));
        assert_eq!(parse_hex("ff5e3a"), Some([0xFF, 0x5E, 0x3A]));
        assert_eq!(parse_hex("ff5e3"), None);
        assert_eq!(parse_hex("zz5e3a"), None);
        assert_eq!(to_hex([1, 2, 255]), "0102FF");
    }
}
