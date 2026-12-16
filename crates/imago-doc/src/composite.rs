use crate::document::{AsciiSettings, Document, LayerKind};
use imago_core::{apply_ink, convert, Cell, CellGrid, ConvertParams, Dither, Ink, Rgb, RgbImage};
use imago_gen::planet;
use std::collections::HashMap;
use std::sync::Arc;

/// Resultado de componer un fotograma.
#[derive(Clone, Debug)]
pub struct Frame {
    pub grid: CellGrid,
    pub background: Rgb,
    /// Imagen fuente, si su capa está visible (el renderer la dibuja bajo las celdas).
    pub source: Option<(Arc<RgbImage>, f32)>,
}

/// Memoriza conversiones y generaciones costosas entre fotogramas.
#[derive(Default)]
pub struct RenderCache {
    grids: HashMap<String, CellGrid>,
    cells: usize,
}

impl RenderCache {
    /// Tope de celdas memorizadas (≈ 8 M celdas ≈ 64 MB).
    pub const MAX_CELLS: usize = 8_000_000;

    /// Celdas memorizadas en total.
    pub fn cells(&self) -> usize {
        self.cells
    }

    fn get_or(&mut self, key: String, make: impl FnOnce() -> CellGrid) -> CellGrid {
        if let Some(g) = self.grids.get(&key) {
            return g.clone();
        }
        let g = make();
        let n = g.cells.len();
        if self.cells + n > Self::MAX_CELLS {
            self.grids.clear();
            self.cells = 0;
        }
        if n <= Self::MAX_CELLS {
            self.cells += n;
            self.grids.insert(key, g.clone());
        }
        g
    }
}

fn convert_params(doc: &Document, s: &AsciiSettings) -> ConvertParams {
    ConvertParams {
        cols: doc.cols,
        rows: doc.rows,
        y_align: s.y_align,
        saturation: s.saturation,
        color_clahe: s.color_clahe,
        brightness_mul: s.brightness_mul,
        brightness_add: s.brightness_add,
        lum_clahe: s.contrast,
        gamma: s.gamma,
        ramp: doc.ramp(),
        dither: if s.dither { Dither::FloydSteinberg } else { Dither::None },
        invert: s.invert,
        ..ConvertParams::default()
    }
}

/// Compone el fotograma `frame`: capas visibles de abajo hacia arriba; `' '` es transparente.
/// `cell_aspect` = ancho/alto de una celda de la fuente de arte.
pub fn composite(doc: &Document, frame: u32, cell_aspect: f32, cache: &mut RenderCache) -> Frame {
    let bg = doc.background();
    let mut out = CellGrid::new(doc.cols, doc.rows, Cell { ch: ' ', fg: bg });
    let ink = Ink::parse(&doc.ink).unwrap_or(Ink::Fuente);
    let mut source = None;
    let canvas_aspect = doc.cols as f32 * cell_aspect / doc.rows as f32;
    for layer in &doc.layers {
        if !layer.visible || layer.opacity <= 0.0 {
            continue;
        }
        let grid = match &layer.kind {
            LayerKind::Background { .. } => continue,
            LayerKind::Source { .. } => {
                if let Some(img) = media_frame(doc, frame) {
                    source = Some((img, layer.opacity.min(1.0)));
                }
                continue;
            }
            LayerKind::Ascii { settings } => {
                let Some(img) = media_frame(doc, frame) else { continue };
                let s = doc.ascii_at(settings, frame);
                let key = format!("a{:p}|{}x{}|{}|{}|{:?}|{}", Arc::as_ptr(&img), doc.cols, doc.rows, doc.ramp, doc.ink, s, cell_aspect);
                cache.get_or(key, || {
                    let mut g = convert(&img, &convert_params(doc, &s), canvas_aspect);
                    apply_ink(&mut g, ink);
                    g
                })
            }
            LayerKind::Generative { planet: p } => {
                let p = doc.planet_at(p, frame);
                let key = format!("g{}x{}|{}|{}|{:?}|{}", doc.cols, doc.rows, doc.ramp, doc.ink, p, cell_aspect);
                cache.get_or(key, || {
                    let mut g = planet(doc.cols, doc.rows, &p, &doc.ramp(), cell_aspect);
                    if ink != Ink::Fuente {
                        apply_ink(&mut g, ink);
                    }
                    g
                })
            }
            LayerKind::Paint { cols, rows, cells } => {
                let a = layer.opacity.min(1.0);
                for y in 0..doc.rows.min(*rows) {
                    for x in 0..doc.cols.min(*cols) {
                        if let Some(Some(c)) = cells.get((y * cols + x) as usize) {
                            let i = (y * doc.cols + x) as usize;
                            let o = &mut out.cells[i];
                            if o.ch != ' ' {
                                o.fg = mix(o.fg, Rgb::new(c[0], c[1], c[2]), a);
                            }
                        }
                    }
                }
                continue;
            }
            LayerKind::Drawing { cols, rows, cells } => {
                let mut g = CellGrid::new(doc.cols, doc.rows, Cell { ch: ' ', fg: bg });
                for y in 0..doc.rows.min(*rows) {
                    for x in 0..doc.cols.min(*cols) {
                        if let Some(Some(c)) = cells.get((y * cols + x) as usize).copied() {
                            g.set(x, y, Cell { ch: c.ch, fg: Rgb::new(c.fg[0], c.fg[1], c.fg[2]) });
                        }
                    }
                }
                g
            }
        };
        let a = layer.opacity.min(1.0);
        for (o, c) in out.cells.iter_mut().zip(grid.cells.iter()) {
            if c.ch != ' ' {
                *o = Cell { ch: c.ch, fg: mix(bg, c.fg, a) };
            }
        }
    }
    Frame { grid: out, background: bg, source }
}

fn media_frame(doc: &Document, frame: u32) -> Option<Arc<RgbImage>> {
    let n = doc.media.frames.len();
    if n == 0 {
        return None;
    }
    let i = if n == 1 {
        0
    } else {
        let fps = if doc.media.fps > 0.0 { doc.media.fps } else { doc.timeline.fps as f32 };
        ((frame as f32 / doc.timeline.fps as f32 * fps) as usize) % n
    };
    Some(doc.media.frames[i].clone())
}

fn mix(bg: Rgb, fg: Rgb, a: f32) -> Rgb {
    if a >= 1.0 {
        return fg;
    }
    let m = |b: u8, f: u8| (b as f32 + (f as f32 - b as f32) * a).round().clamp(0.0, 255.0) as u8;
    Rgb::new(m(bg.r, fg.r), m(bg.g, fg.g), m(bg.b, fg.b))
}
