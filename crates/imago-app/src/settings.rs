//! Preferencias persistidas en `%APPDATA%\imago\settings.json`.
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub theme: String,
    /// Escala de la interfaz (0.9, 1.0, 1.1, 1.25).
    pub ui_scale: f32,
    /// Ruta a ffmpeg; vacía = buscar en el PATH.
    pub ffmpeg_path: String,
    /// Tamaño de fuente de exportación en px.
    pub export_px: u32,
    pub last_dir: Option<String>,
    pub default_cols: u32,
    /// El tutorial ya se vio (no se abre solo al iniciar).
    pub tutorial_done: bool,
    /// Importación de video: cuadros por segundo como máximo (los videos más rápidos se aligeran).
    pub import_fps: u32,
    /// Importación de video: segundos como máximo que se leen del archivo.
    pub import_seconds: u32,
}

/// Límites de los ajustes de importación.
pub const IMPORT_FPS: (u32, u32) = (1, 60);
pub const IMPORT_SECONDS: (u32, u32) = (1, 60);

impl Default for Settings {
    fn default() -> Self {
        Settings { theme: "imago".into(), ui_scale: 1.0, ffmpeg_path: String::new(), export_px: 12, last_dir: None, default_cols: 120, tutorial_done: false, import_fps: 30, import_seconds: 30 }
    }
}

impl Settings {
    pub fn default_path() -> Option<PathBuf> {
        std::env::var_os("APPDATA").map(|d| PathBuf::from(d).join("imago").join("settings.json"))
    }

    /// Carga desde `path`; cualquier error devuelve los valores por defecto. Normaliza valores fuera de rango.
    pub fn load_from(path: &Path) -> Settings {
        let mut s: Settings = std::fs::read_to_string(path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        if !imago_ui::THEMES.iter().any(|t| t.id == s.theme) {
            s.theme = "imago".into();
        }
        if !(s.ui_scale.is_finite() && (0.75..=2.0).contains(&s.ui_scale)) {
            s.ui_scale = 1.0;
        }
        s.export_px = s.export_px.clamp(6, 64);
        s.default_cols = s.default_cols.clamp(20, 400);
        s.import_fps = s.import_fps.clamp(IMPORT_FPS.0, IMPORT_FPS.1);
        s.import_seconds = s.import_seconds.clamp(IMPORT_SECONDS.0, IMPORT_SECONDS.1);
        s
    }

    pub fn load() -> Settings {
        Self::default_path().map(|p| Self::load_from(&p)).unwrap_or_default()
    }

    pub fn save_to(&self, path: &Path) -> anyhow::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(path, serde_json::to_string_pretty(self)?)?;
        Ok(())
    }

    pub fn save(&self) {
        if let Some(p) = Self::default_path() {
            let _ = self.save_to(&p);
        }
    }

    pub fn ffmpeg(&self) -> Option<PathBuf> {
        let custom = (!self.ffmpeg_path.trim().is_empty()).then(|| PathBuf::from(self.ffmpeg_path.trim()));
        imago_io::find_ffmpeg(custom.as_deref())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("imago-settings-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        d.join("settings.json")
    }

    #[test]
    fn settings_roundtrip() {
        let p = tmp("roundtrip");
        let s = Settings { theme: "nord".into(), ui_scale: 1.25, ffmpeg_path: "C:/ff/ffmpeg.exe".into(), export_px: 16, last_dir: Some("C:/x".into()), default_cols: 140, tutorial_done: true, import_fps: 24, import_seconds: 45 };
        s.save_to(&p).unwrap();
        assert_eq!(Settings::load_from(&p), s);
    }

    #[test]
    fn unknown_or_broken_values_fall_back() {
        let p = tmp("fallback");
        std::fs::write(&p, r#"{"theme":"inexistente","ui_scale":99,"export_px":0}"#).unwrap();
        let s = Settings::load_from(&p);
        assert_eq!((s.theme.as_str(), s.ui_scale, s.export_px), ("imago", 1.0, 6));
        std::fs::write(&p, "no es json").unwrap();
        assert_eq!(Settings::load_from(&p), Settings::default());
    }

    #[test]
    fn settings_roundtrip_keeps_new_theme_ids() {
        for id in ["especimen", "grabado", "nord"] {
            let p = tmp(&format!("theme-{id}"));
            let s = Settings { theme: id.into(), ..Settings::default() };
            s.save_to(&p).unwrap();
            assert_eq!(Settings::load_from(&p).theme, id);
        }
    }
}
