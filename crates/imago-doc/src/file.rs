use crate::document::Document;
use anyhow::{bail, Context, Result};
use std::path::Path;

/// Versión del formato `.imago` que esta versión escribe y entiende.
pub const FORMAT_VERSION: u32 = 1;

/// Guarda el documento como JSON (escritura atómica: archivo temporal + renombrar).
pub fn save(path: &Path, doc: &Document) -> Result<()> {
    let json = serde_json::to_vec(doc)?;
    let tmp = path.with_extension("imago.tmp");
    std::fs::write(&tmp, json).with_context(|| format!("no se pudo escribir {}", tmp.display()))?;
    std::fs::rename(&tmp, path).with_context(|| format!("no se pudo guardar {}", path.display()))?;
    Ok(())
}

/// Abre un `.imago`. Rechaza JSON inválido y versiones más nuevas que `FORMAT_VERSION`.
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
    let (cols, rows) = (doc.cols.max(1), doc.rows.max(1));
    doc.set_size(cols, rows); // normaliza capas de dibujo con tamaño inconsistente
    Ok(doc)
}
