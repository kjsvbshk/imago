use crate::document::{DocKind, Document, MAX_SIDE};
use anyhow::{bail, Context, Result};
use std::path::Path;

/// Versión del formato `.imago` que esta versión escribe y entiende.
pub const FORMAT_VERSION: u32 = 2;

/// Guarda el documento como JSON (escritura atómica: archivo temporal + renombrar).
pub fn save(path: &Path, doc: &Document) -> Result<()> {
    let json = serde_json::to_vec(doc)?;
    let tmp = path.with_extension("imago.tmp");
    std::fs::write(&tmp, json).with_context(|| format!("no se pudo escribir {}", tmp.display()))?;
    std::fs::rename(&tmp, path).with_context(|| format!("no se pudo guardar {}", path.display()))?;
    Ok(())
}

/// Abre un `.imago` (versiones 1 y 2). Rechaza JSON inválido y versiones más nuevas que `FORMAT_VERSION`.
pub fn load(path: &Path) -> Result<Document> {
    let text = std::fs::read_to_string(path).with_context(|| format!("no se pudo abrir {}", path.display()))?;
    let value: serde_json::Value =
        serde_json::from_str(&text).with_context(|| format!("{} no es un proyecto IMAGO válido", path.display()))?;
    let v = value.get("version").and_then(|v| v.as_u64()).unwrap_or(0);
    if v == 0 || v > FORMAT_VERSION as u64 {
        bail!("{}: versión de proyecto {v} no soportada (esta app abre la versión {FORMAT_VERSION})", path.display());
    }
    let mut doc: Document =
        serde_json::from_value(value).with_context(|| format!("{} está dañado o incompleto", path.display()))?;
    if doc.cols > MAX_SIDE || doc.rows > MAX_SIDE {
        bail!("{}: lienzo de {}×{} celdas; el máximo es {MAX_SIDE}×{MAX_SIDE}", path.display(), doc.cols, doc.rows);
    }
    if v == 1 {
        // 0.1 no distinguía tipos y siempre tenía línea de tiempo.
        doc.kind = DocKind::Video;
    }
    doc.version = FORMAT_VERSION;
    normalize(&mut doc);
    Ok(doc)
}

/// Corrige valores que un archivo editado a mano o dañado podría traer.
fn normalize(doc: &mut Document) {
    let (cols, rows) = (doc.cols.max(1), doc.rows.max(1));
    doc.set_size(cols, rows); // normaliza capas de dibujo con tamaño inconsistente
    if !(doc.aspect.is_finite() && doc.aspect > 0.0) {
        doc.aspect = 1.2;
    }
    let tl = &mut doc.timeline;
    tl.frames = tl.frames.clamp(1, 100_000);
    tl.fps = tl.fps.clamp(1, 120);
    for t in &mut tl.tracks {
        t.keys.retain(|k| k.value.is_finite());
        t.keys.sort_by_key(|k| k.frame);
        t.keys.dedup_by_key(|k| k.frame);
    }
    tl.tracks.retain(|t| !t.keys.is_empty());
    let max_id = doc.layers.iter().map(|l| l.id).max().unwrap_or(0);
    doc.next_id = doc.next_id.max(max_id + 1);
    for l in &mut doc.layers {
        if !l.opacity.is_finite() {
            l.opacity = 1.0;
        }
        l.opacity = l.opacity.clamp(0.0, 1.0);
    }
}
