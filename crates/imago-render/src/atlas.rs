use crate::fonts::{FontId, Fonts};
use std::collections::HashMap;

/// Ubicación de un glifo rasterizado dentro del atlas.
#[derive(Clone, Copy, Debug)]
pub(crate) struct GlyphEntry {
    pub uv: [f32; 4],
    pub xmin: f32,
    /// Distancia de la línea base al borde superior del bitmap (positiva hacia arriba).
    pub top: f32,
    pub w: f32,
    pub h: f32,
}

pub(crate) struct Upload {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
    pub rgba: Vec<u8>,
}

/// Atlas de glifos con empaquetado por estantes. Las esquinas 0..4 son un bloque blanco para formas sólidas.
pub(crate) struct Atlas {
    pub size: u32,
    entries: HashMap<(FontId, char, u32), Option<GlyphEntry>>,
    x: u32,
    y: u32,
    row: u32,
    pub uploads: Vec<Upload>,
}

pub(crate) const WHITE: u32 = 4;

impl Atlas {
    pub fn new(size: u32) -> Atlas {
        let mut a = Atlas { size, entries: HashMap::new(), x: 0, y: 0, row: 0, uploads: Vec::new() };
        a.reset();
        a
    }

    pub fn white_uv(&self) -> [f32; 2] {
        let c = WHITE as f32 / 2.0 / self.size as f32;
        [c, c]
    }

    /// Vacía el atlas (se llama cuando se llena).
    pub fn reset(&mut self) {
        self.entries.clear();
        self.uploads.clear();
        self.uploads.push(Upload { x: 0, y: 0, w: WHITE, h: WHITE, rgba: vec![255; (WHITE * WHITE * 4) as usize] });
        self.x = WHITE + 1;
        self.y = 0;
        self.row = WHITE;
    }

    /// Busca o rasteriza un glifo. `Ok(None)` = glifo vacío; `Err(())` = el atlas está lleno.
    pub fn get(&mut self, fonts: &Fonts, font: FontId, ch: char, px: f32) -> Result<Option<GlyphEntry>, ()> {
        let q = (px * 4.0).round().max(1.0) as u32;
        if let Some(e) = self.entries.get(&(font, ch, q)) {
            return Ok(*e);
        }
        let (m, bitmap) = fonts.rasterize(font, ch, q as f32 / 4.0);
        let (w, h) = (m.width as u32, m.height as u32);
        if w == 0 || h == 0 {
            self.entries.insert((font, ch, q), None);
            return Ok(None);
        }
        if w + 2 > self.size || h + 2 > self.size {
            self.entries.insert((font, ch, q), None);
            return Ok(None);
        }
        if self.x + w + 1 > self.size {
            self.x = 0;
            self.y += self.row + 1;
            self.row = 0;
        }
        if self.y + h + 1 > self.size {
            return Err(());
        }
        let (gx, gy) = (self.x, self.y);
        self.x += w + 1;
        self.row = self.row.max(h);
        let mut rgba = Vec::with_capacity((w * h * 4) as usize);
        for a in bitmap {
            rgba.extend_from_slice(&[255, 255, 255, a]);
        }
        self.uploads.push(Upload { x: gx, y: gy, w, h, rgba });
        let s = self.size as f32;
        let e = GlyphEntry {
            uv: [gx as f32 / s, gy as f32 / s, (gx + w) as f32 / s, (gy + h) as f32 / s],
            xmin: m.xmin as f32,
            top: m.ymin as f32 + h as f32,
            w: w as f32,
            h: h as f32,
        };
        self.entries.insert((font, ch, q), Some(e));
        Ok(Some(e))
    }
}
