use fontdue::{Font, FontSettings, Metrics};

/// Fuentes incluidas: Inter (interfaz), JetBrains Mono (datos y arte) y Source Serif 4 (títulos), todas OFL.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FontId {
    Ui,
    UiMedium,
    UiSemi,
    Mono,
    MonoBold,
    /// Source Serif 4: solo títulos de sección y de diálogo.
    Serif,
}

const FILES: [&[u8]; 6] = [
    include_bytes!("../../../assets/fonts/Inter-Regular.ttf"),
    include_bytes!("../../../assets/fonts/Inter-Medium.ttf"),
    include_bytes!("../../../assets/fonts/Inter-SemiBold.ttf"),
    include_bytes!("../../../assets/fonts/JetBrainsMono-Regular.ttf"),
    include_bytes!("../../../assets/fonts/JetBrainsMono-Bold.ttf"),
    include_bytes!("../../../assets/fonts/SourceSerif4-Regular.ttf"),
];

pub struct Fonts {
    fonts: Vec<Font>,
}

impl Default for Fonts {
    fn default() -> Self {
        Fonts::load()
    }
}

impl Fonts {
    pub fn load() -> Fonts {
        let fonts = FILES
            .iter()
            .map(|b| Font::from_bytes(*b, FontSettings { scale: 64.0, ..FontSettings::default() }).expect("fuente incluida válida"))
            .collect();
        Fonts { fonts }
    }

    fn idx(id: FontId) -> usize {
        id as usize
    }

    pub fn font(&self, id: FontId) -> &Font {
        &self.fonts[Self::idx(id)]
    }

    /// Fuente que realmente tiene el glifo (prueba la otra familia si falta).
    pub fn resolve(&self, id: FontId, ch: char) -> FontId {
        if ch == ' ' || self.font(id).lookup_glyph_index(ch) != 0 {
            return id;
        }
        let alt = match id {
            FontId::Mono | FontId::MonoBold | FontId::Serif => FontId::Ui,
            _ => FontId::Mono,
        };
        if self.font(alt).lookup_glyph_index(ch) != 0 {
            alt
        } else {
            id
        }
    }

    pub fn metrics(&self, id: FontId, ch: char, px: f32) -> Metrics {
        let id = self.resolve(id, ch);
        self.font(id).metrics(ch, px)
    }

    /// Ancho del texto; `tracking` es espaciado extra por carácter en em (como `letter-spacing`).
    pub fn measure(&self, id: FontId, px: f32, text: &str, tracking: f32) -> f32 {
        text.chars().map(|c| self.metrics(id, c, px).advance_width + tracking * px).sum()
    }

    pub fn ascent(&self, id: FontId, px: f32) -> f32 {
        self.font(id).horizontal_line_metrics(px).map(|m| m.ascent).unwrap_or(px * 0.8)
    }

    /// Alto de línea natural (ascendente − descendente).
    pub fn line_height(&self, id: FontId, px: f32) -> f32 {
        self.font(id).horizontal_line_metrics(px).map(|m| m.ascent - m.descent).unwrap_or(px * 1.2)
    }

    /// Alto de las mayúsculas, para centrar texto verticalmente como en CSS.
    pub fn cap_height(&self, id: FontId, px: f32) -> f32 {
        let m = self.font(id).metrics('H', px);
        m.height as f32
    }

    pub fn rasterize(&self, id: FontId, ch: char, px: f32) -> (Metrics, Vec<u8>) {
        let id = self.resolve(id, ch);
        self.font(id).rasterize(ch, px)
    }
}
