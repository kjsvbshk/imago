//! Exportación: PNG, TXT, ANSI, secuencia PNG y MP4 (ffmpeg); importación de imagen y video.
use anyhow::{bail, Context, Result};
use imago_core::{CellGrid, RgbImage};
use imago_doc::{composite, Document, RenderCache};
use imago_io::{save_png, save_sequence_frame, to_ansi, to_txt, MonoFont, VideoWriter};
use std::path::{Path, PathBuf};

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

/// Escribe todos los fotogramas como `frame_0000.png…` en `dir`. Devuelve cuántos escribió.
pub fn export_sequence(dir: &Path, doc: &Document, cell_aspect: f32, px: u32) -> Result<u32> {
    let font = export_font(px)?;
    let mut cache = RenderCache::default();
    std::fs::create_dir_all(dir)?;
    for f in 0..doc.timeline.frames {
        let img = render_frame(doc, f, cell_aspect, &mut cache, &font);
        save_sequence_frame(dir, f, &img)?;
    }
    Ok(doc.timeline.frames)
}

pub fn export_mp4(path: &Path, ffmpeg: Option<PathBuf>, doc: &Document, cell_aspect: f32, px: u32) -> Result<u32> {
    let Some(ff) = ffmpeg else {
        bail!("no se encontró ffmpeg — instálalo o indica su ruta en Ajustes › Exportación (la secuencia PNG funciona sin él)");
    };
    let font = export_font(px)?;
    let mut cache = RenderCache::default();
    let first = render_frame(doc, 0, cell_aspect, &mut cache, &font);
    let mut w = VideoWriter::start(&ff, path, first.width, first.height, doc.timeline.fps)?;
    w.push(&first)?;
    for f in 1..doc.timeline.frames {
        w.push(&render_frame(doc, f, cell_aspect, &mut cache, &font))?;
    }
    w.finish()?;
    Ok(doc.timeline.frames)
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
    fn mp4_without_ffmpeg_is_a_clear_error() {
        let d = tmp("mp4");
        let e = export_mp4(&d.join("a.mp4"), None, &small_doc(), 0.6, 12).unwrap_err();
        assert!(format!("{e:#}").contains("ffmpeg"));
        assert!(!d.join("a.mp4").exists());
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
