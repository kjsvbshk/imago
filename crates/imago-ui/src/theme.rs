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
}

const fn t(id: &'static str, name: &'static str, desc: &'static str, c: [u32; 9]) -> Theme {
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
    }
}

/// Los 9 temas del mockup, en su orden.
pub const THEMES: [Theme; 9] = [
    t("imago", "Imago", "Por defecto · monocromo", [0x101110, 0x161716, 0x0B0C0B, 0x2A2B29, 0xF5F4ED, 0xA3A49B, 0xF5F4ED, 0x101110, 0x232422]),
    t("papel", "Papel", "Claro · lámina editorial", [0xF5F4ED, 0xECEBE3, 0xE2E1D8, 0xCFCEC4, 0x101110, 0x55554E, 0x101110, 0xF5F4ED, 0xDDDCD2]),
    t("grafito", "Grafito", "Gris neutro de estudio", [0x1E1E1E, 0x2A2A2A, 0x161616, 0x3A3A3A, 0xE8E8E8, 0xA6A6A6, 0x4DA3FF, 0x0B0B0B, 0x333A44]),
    t("fosforo", "Fósforo", "Terminal verde", [0x101110, 0x191C19, 0x0B0C0B, 0x262A26, 0xE8E8E2, 0x8E938B, 0xB7F774, 0x101110, 0x1F241D]),
    t("ambar", "Ámbar", "Monitor CRT", [0x120D06, 0x1A140B, 0x0C0904, 0x2E2414, 0xFFD9A0, 0xB39468, 0xFFB000, 0x120D06, 0x2A1F0E]),
    t("nord", "Nord", "Ártico · azul frío", [0x2E3440, 0x3B4252, 0x262B35, 0x4C566A, 0xECEFF4, 0xC0C7D3, 0x88C0D0, 0x2E3440, 0x434C5E]),
    t("dracula", "Dracula", "Oscuro · violeta", [0x282A36, 0x21222C, 0x1B1C24, 0x44475A, 0xF8F8F2, 0xB4B8D2, 0xBD93F9, 0x282A36, 0x383A4C]),
    t("solarized", "Solarized", "Oscuro · tonos cálidos", [0x002B36, 0x073642, 0x00212B, 0x0F4D5C, 0xEEE8D5, 0x93A1A1, 0xB58900, 0x002B36, 0x0B4150]),
    t("gruvbox", "Gruvbox", "Retro · contraste suave", [0x282828, 0x32302F, 0x1D2021, 0x504945, 0xEBDBB2, 0xBDAE93, 0xFABD2F, 0x282828, 0x3C3836]),
];

/// Tema por id; uno desconocido devuelve `imago`.
pub fn theme(id: &str) -> Theme {
    THEMES.iter().copied().find(|t| t.id == id).unwrap_or(THEMES[0])
}
