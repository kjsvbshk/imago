use crate::font::{Glyph, MonoFont};
use imago_core::{CellGrid, Rgb, RgbImage};
use std::collections::HashMap;

/// Caracteres de la rejilla que la fuente no tiene (sin repetir, en orden de aparición).
pub fn missing_glyphs(grid: &CellGrid, font: &MonoFont) -> Vec<char> {
    let mut out = Vec::new();
    for c in &grid.cells {
        if !font.has_glyph(c.ch) && !out.contains(&c.ch) {
            out.push(c.ch);
        }
    }
    out
}

/// Dibuja la rejilla por software: `cols*cw × rows*ch`, glifos mezclados por cobertura sobre `bg`.
/// Un glifo que la fuente no tiene se dibuja como `?`.
pub fn render_png(grid: &CellGrid, font: &MonoFont, bg: Rgb) -> RgbImage {
    let (cw, ch) = font.cell_size();
    let (w, h) = (grid.cols * cw, grid.rows * ch);
    let mut img = RgbImage::new(w, h, bg);
    let mut cache: HashMap<char, Glyph> = HashMap::new();
    for r in 0..grid.rows {
        for c in 0..grid.cols {
            let cell = grid.get(c, r);
            if cell.ch == ' ' {
                continue;
            }
            let key = if font.has_glyph(cell.ch) { cell.ch } else { '?' };
            let g = cache.entry(key).or_insert_with(|| font.glyph(key));
            let (ox, oy) = ((c * cw) as i32, (r * ch) as i32);
            for gy in 0..g.height {
                for gx in 0..g.width {
                    let a = g.bitmap[gy * g.width + gx] as f32 / 255.0;
                    if a <= 0.0 {
                        continue;
                    }
                    let (x, y) = (ox + g.x + gx as i32, oy + g.y + gy as i32);
                    if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 {
                        continue;
                    }
                    let under = img.get(x as u32, y as u32);
                    let mix = |f: u8, b: u8| (f as f32 * a + b as f32 * (1.0 - a)).round() as u8;
                    img.set(x as u32, y as u32, Rgb::new(mix(cell.fg.r, under.r), mix(cell.fg.g, under.g), mix(cell.fg.b, under.b)));
                }
            }
        }
    }
    img
}
