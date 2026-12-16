use anyhow::{anyhow, Result};

/// Glifo rasterizado: mapa de cobertura y su posición dentro de la celda.
pub struct Glyph {
    pub x: i32,
    pub y: i32,
    pub width: usize,
    pub height: usize,
    pub bitmap: Vec<u8>,
}

/// Fuente monoespaciada a un tamaño fijo, con celda de tamaño entero.
pub struct MonoFont {
    font: fontdue::Font,
    px: f32,
    cell: (u32, u32),
    ascent: f32,
    /// Medio interlineado (como CSS): desplaza el glifo para centrar la caja de línea en la celda.
    y_off: f32,
}

impl MonoFont {
    pub fn from_bytes(bytes: &[u8], px: f32) -> Result<MonoFont> {
        let font = fontdue::Font::from_bytes(bytes, fontdue::FontSettings::default())
            .map_err(|e| anyhow!("fuente no válida: {e}"))?;
        let lm = font.horizontal_line_metrics(px).ok_or_else(|| anyhow!("la fuente no tiene métricas horizontales"))?;
        let cw = font.metrics('M', px).advance_width.round().max(1.0) as u32;
        let ch = lm.new_line_size.round().max(1.0) as u32;
        Ok(MonoFont { font, px, cell: (cw, ch), ascent: lm.ascent, y_off: 0.0 })
    }

    /// Como `from_bytes`, pero con alto de celda `px × line_height` (1.0 = `line-height: 1` del mockup).
    pub fn with_line_height(bytes: &[u8], px: f32, line_height: f32) -> Result<MonoFont> {
        let mut f = MonoFont::from_bytes(bytes, px)?;
        let lm = f.font.horizontal_line_metrics(px).ok_or_else(|| anyhow!("la fuente no tiene métricas horizontales"))?;
        let ch = (px * line_height).round().max(1.0);
        f.cell.1 = ch as u32;
        f.y_off = (ch - (lm.ascent - lm.descent)) / 2.0;
        Ok(f)
    }

    /// Ancho y alto de una celda en píxeles.
    pub fn cell_size(&self) -> (u32, u32) {
        self.cell
    }

    pub fn has_glyph(&self, ch: char) -> bool {
        ch == ' ' || self.font.lookup_glyph_index(ch) != 0
    }

    /// Rasteriza `ch` posicionado dentro de su celda (origen arriba a la izquierda).
    pub fn glyph(&self, ch: char) -> Glyph {
        let (m, bitmap) = self.font.rasterize(ch, self.px);
        Glyph {
            x: m.xmin,
            y: (self.y_off + self.ascent - m.height as f32 - m.ymin as f32).round() as i32,
            width: m.width,
            height: m.height,
            bitmap,
        }
    }

    /// Fracción de la celda cubierta de tinta (0..1), recortando lo que sale de la celda.
    pub fn coverage(&self, ch: char) -> f32 {
        if ch == ' ' {
            return 0.0;
        }
        let g = self.glyph(ch);
        let (cw, chh) = (self.cell.0 as i32, self.cell.1 as i32);
        let mut sum = 0u64;
        for gy in 0..g.height {
            for gx in 0..g.width {
                let (x, y) = (g.x + gx as i32, g.y + gy as i32);
                if x >= 0 && x < cw && y >= 0 && y < chh {
                    sum += g.bitmap[gy * g.width + gx] as u64;
                }
            }
        }
        sum as f32 / 255.0 / (cw * chh) as f32
    }
}
