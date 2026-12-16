//! Exportación: PNG, TXT, ANSI, secuencia PNG y MP4 (codificador propio, sin ffmpeg).
use anyhow::{Context, Result};
use imago_core::{CellGrid, RgbImage};
use imago_doc::{composite, Document, RenderCache};
use imago_io::{save_png, save_sequence_frame, to_ansi, to_txt, MonoFont, Mp4Encoder};
use std::path::Path;

pub const MONO_TTF: &[u8] = include_bytes!("../../../assets/fonts/JetBrainsMono-Regular.ttf");

/// Fuente de exportación: JetBrains Mono con interlineado 1 (igual que el lienzo).
pub fn export_font(px: u32) -> Result<MonoFont> {
    MonoFont::with_line_height(MONO_TTF, px as f32, 1.0)
}

/// Tamaño en píxeles del lienzo exportado.
pub fn export_size(doc: &Document, px: u32) -> (u32, u32) {
    match export_font(px) {
        Ok(f) => {
            let (cw, ch) = f.cell_size();
            (doc.cols * cw, doc.rows * ch)
        }
        Err(_) => (0, 0),
    }
}

pub fn frame_grid(doc: &Document, frame: u32, cell_aspect: f32, cache: &mut RenderCache) -> CellGrid {
    composite(doc, frame, cell_aspect, cache).grid
}

pub fn render_frame(doc: &Document, frame: u32, cell_aspect: f32, cache: &mut RenderCache, font: &MonoFont) -> RgbImage {
    let f = composite(doc, frame, cell_aspect, cache);
    imago_io::render_png(&f.grid, font, f.background)
}

pub fn export_png(path: &Path, doc: &Document, frame: u32, cell_aspect: f32, px: u32) -> Result<()> {
    let font = export_font(px)?;
    let img = render_frame(doc, frame, cell_aspect, &mut RenderCache::default(), &font);
    save_png(path, &img)
}

pub fn export_text(path: &Path, doc: &Document, frame: u32, cell_aspect: f32, ansi: bool) -> Result<()> {
    let g = frame_grid(doc, frame, cell_aspect, &mut RenderCache::default());
    let s = if ansi { to_ansi(&g) } else { to_txt(&g) };
    std::fs::write(path, s).with_context(|| format!("no se pudo escribir {}", path.display()))
}

/// Escribe los fotogramas del recorte como `frame_0000.png…` en `dir`. Devuelve cuántos escribió.
pub fn export_sequence(dir: &Path, doc: &Document, cell_aspect: f32, px: u32) -> Result<u32> {
    let font = export_font(px)?;
    let mut cache = RenderCache::default();
    std::fs::create_dir_all(dir)?;
    let (s, e) = doc.timeline.range();
    for (i, f) in (s..e).enumerate() {
        let img = render_frame(doc, f, cell_aspect, &mut cache, &font);
        save_sequence_frame(dir, i as u32, &img)?;
    }
    Ok(e - s)
}

/// MP4 H.264 del recorte, con el codificador propio (no necesita ffmpeg).
pub fn export_mp4(path: &Path, doc: &Document, cell_aspect: f32, px: u32) -> Result<u32> {
    let font = export_font(px)?;
    let mut cache = RenderCache::default();
    let (s, e) = doc.timeline.range();
    let first = render_frame(doc, s, cell_aspect, &mut cache, &font);
    let mut w = Mp4Encoder::new(path, first.width, first.height, doc.timeline.fps)?;
    w.push(&first)?;
    for f in s + 1..e {
        w.push(&render_frame(doc, f, cell_aspect, &mut cache, &font))?;
    }
    w.finish()?;
    Ok(e - s)
}

pub fn is_video(path: &Path) -> bool {
    matches!(
        path.extension().and_then(|e| e.to_str()).map(|e| e.to_ascii_lowercase()).as_deref(),
        Some("mp4" | "mov" | "webm" | "mkv" | "avi" | "gif" | "m4v")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::path::PathBuf;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("imago-export-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn small_doc() -> Document {
        let mut d = Document::new_default(24, 12);
        d.timeline.frames = 3;
        d
    }

    #[test]
    fn png_has_cell_grid_size() {
        let d = tmp("png");
        let doc = small_doc();
        export_png(&d.join("a.png"), &doc, 0, 0.6, 12).unwrap();
        let img = imago_io::load_image(&d.join("a.png")).unwrap();
        assert_eq!((img.width, img.height), export_size(&doc, 12));
        assert_eq!((img.width, img.height), (24 * 7, 12 * 12));
    }

    #[test]
    fn sequence_writes_every_frame() {
        let d = tmp("seq");
        assert_eq!(export_sequence(&d, &small_doc(), 0.6, 10).unwrap(), 3);
        assert!(d.join("frame_0002.png").exists() && !d.join("frame_0003.png").exists());
    }

    #[test]
    fn sequence_respects_trim_range() {
        let d = tmp("trim");
        let mut doc = small_doc();
        doc.timeline.frames = 10;
        doc.timeline.start = 4;
        doc.timeline.end = 6;
        assert_eq!(export_sequence(&d, &doc, 0.6, 8).unwrap(), 2);
        assert!(d.join("frame_0001.png").exists() && !d.join("frame_0002.png").exists());
    }

    #[test]
    fn text_exports_have_grid_rows() {
        let d = tmp("txt");
        export_text(&d.join("a.txt"), &small_doc(), 0, 0.6, false).unwrap();
        assert_eq!(std::fs::read_to_string(d.join("a.txt")).unwrap().lines().count(), 12);
        export_text(&d.join("a.ans"), &small_doc(), 0, 0.6, true).unwrap();
        assert!(std::fs::read_to_string(d.join("a.ans")).unwrap().contains("\x1b[38;2;"));
    }

    #[test]
    fn video_extensions() {
        assert!(is_video(Path::new("a.MP4")) && is_video(Path::new("b.webm")) && !is_video(Path::new("c.png")));
    }
}
