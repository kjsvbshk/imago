use imago_render::{hex, Color};

/// Tokens de color de la interfaz (el lienzo conserva sus propios colores).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    pub id: &'static str,
    pub name: &'static str,
    pub desc: &'static str,
    pub bg: Color,
    pub panel: Color,
    pub surf: Color,
    pub line: Color,
    pub text: Color,
    pub muted: Color,
    pub accent: Color,
    /// Texto sobre el acento.
    pub ink: Color,
    pub sel: Color,
    /// Acción primaria y énfasis (RENDERIZAR, Cerrar). En los temas de la 0.2 es igual al acento.
    pub special: Color,
    /// Texto sobre `special`.
    pub special_ink: Color,
}

const fn t(id: &'static str, name: &'static str, desc: &'static str, c: [u32; 11]) -> Theme {
    Theme {
        id,
        name,
        desc,
        bg: hex(c[0]),
        panel: hex(c[1]),
        surf: hex(c[2]),
        line: hex(c[3]),
        text: hex(c[4]),
        muted: hex(c[5]),
        accent: hex(c[6]),
        ink: hex(c[7]),
        sel: hex(c[8]),
        special: hex(c[9]),
        special_ink: hex(c[10]),
    }
}

/// Los 11 temas de la 0.3, en su orden (valores de `docs/mockups/imago-0.3/tokens.json`).
pub const THEMES: [Theme; 11] = [
    t("imago", "Imago", "Por defecto · monocromo", [0x101110, 0x161716, 0x0B0C0B, 0x2A2B29, 0xF5F4ED, 0xA3A49B, 0xF5F4ED, 0x101110, 0x232422, 0xF5F4ED, 0x101110]),
    t("especimen", "Espécimen", "Oscuro · lámina entomológica", [0x171813, 0x1C1D17, 0x121310, 0x292A23, 0xE9E2D2, 0xA69D83, 0xA4A66B, 0x171813, 0x2A2B22, 0xB5704A, 0x171813]),
    t("grabado", "Grabado", "Claro · papel de grabado", [0xEDE6D6, 0xE5DDCB, 0xF5F0E4, 0xCFC5AE, 0x1E1D18, 0x5F5947, 0x62652F, 0xF5F0E4, 0xDCD3BC, 0x9A5534, 0xF5F0E4]),
    t("papel", "Papel", "Claro · lámina editorial", [0xF5F4ED, 0xECEBE3, 0xE2E1D8, 0xCFCEC4, 0x101110, 0x55554E, 0x101110, 0xF5F4ED, 0xDDDCD2, 0x101110, 0xF5F4ED]),
    t("grafito", "Grafito", "Gris neutro de estudio", [0x1E1E1E, 0x2A2A2A, 0x161616, 0x3A3A3A, 0xE8E8E8, 0xA6A6A6, 0x4DA3FF, 0x0B0B0B, 0x333A44, 0x4DA3FF, 0x0B0B0B]),
    t("fosforo", "Fósforo", "Terminal verde", [0x101110, 0x191C19, 0x0B0C0B, 0x262A26, 0xE8E8E2, 0x8E938B, 0xB7F774, 0x101110, 0x1F241D, 0xB7F774, 0x101110]),
    t("ambar", "Ámbar", "Monitor CRT", [0x120D06, 0x1A140B, 0x0C0904, 0x2E2414, 0xFFD9A0, 0xB39468, 0xFFB000, 0x120D06, 0x2A1F0E, 0xFFB000, 0x120D06]),
    t("nord", "Nord", "Ártico · azul frío", [0x2E3440, 0x3B4252, 0x262B35, 0x4C566A, 0xECEFF4, 0xC0C7D3, 0x88C0D0, 0x2E3440, 0x434C5E, 0x88C0D0, 0x2E3440]),
    t("dracula", "Dracula", "Oscuro · violeta", [0x282A36, 0x21222C, 0x1B1C24, 0x44475A, 0xF8F8F2, 0xB4B8D2, 0xBD93F9, 0x282A36, 0x383A4C, 0xBD93F9, 0x282A36]),
    t("solarized", "Solarized", "Oscuro · tonos cálidos", [0x002B36, 0x073642, 0x00212B, 0x0F4D5C, 0xEEE8D5, 0x93A1A1, 0xB58900, 0x002B36, 0x0B4150, 0xB58900, 0x002B36]),
    t("gruvbox", "Gruvbox", "Retro · contraste suave", [0x282828, 0x32302F, 0x1D2021, 0x504945, 0xEBDBB2, 0xBDAE93, 0xFABD2F, 0x282828, 0x3C3836, 0xFABD2F, 0x282828]),
];

/// Tema por id; uno desconocido devuelve `imago`.
pub fn theme(id: &str) -> Theme {
    THEMES.iter().copied().find(|t| t.id == id).unwrap_or(THEMES[0])
}

fn luminance(c: Color) -> f32 {
    let ch = |v: u8| {
        let v = v as f32 / 255.0;
        if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * ch(c[0]) + 0.7152 * ch(c[1]) + 0.0722 * ch(c[2])
}

/// Contraste WCAG 2.x entre dos colores (1 a 21), sin importar el orden.
pub fn contrast(a: Color, b: Color) -> f32 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}
