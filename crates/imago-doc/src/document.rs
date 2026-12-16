use crate::timeline::{Ease, Param, Timeline};
use imago_core::{preset, Ramp, Rgb, RgbImage};
use imago_gen::PlanetParams;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Lado máximo del lienzo en celdas.
pub const MAX_SIDE: u32 = 400;

fn default_aspect() -> f32 {
    1.2
}

/// Fondo del lienzo por defecto: Carbon `#101110`.
pub const CARBON: [u8; 3] = [0x10, 0x11, 0x10];

/// Celda pintada a mano: carácter y color propio (la tinta del documento no la cambia).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DrawCell {
    pub ch: char,
    pub fg: [u8; 3],
}

/// Parámetros de conversión de una capa ASCII.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AsciiSettings {
    pub y_align: f32,
    pub saturation: f32,
    pub color_clahe: f32,
    pub brightness_mul: f32,
    pub brightness_add: f32,
    /// Contraste local (CLAHE de luminancia); 0 lo desactiva.
    pub contrast: f32,
    pub gamma: f32,
    pub dither: bool,
    pub invert: bool,
}

impl Default for AsciiSettings {
    fn default() -> Self {
        AsciiSettings {
            y_align: 0.3,
            saturation: 1.25,
            color_clahe: 2.0,
            brightness_mul: 1.3,
            brightness_add: 25.0,
            contrast: 2.5,
            gamma: 0.8,
            dither: false,
            invert: false,
        }
    }
}

/// Tipo de documento: se fija al crearlo y decide el editor (herramientas, línea de tiempo, exportación).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DocKind {
    #[default]
    Image,
    Video,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum LayerKind {
    Background { color: [u8; 3] },
    /// Imagen o video de origen; los píxeles viven en `Document::media` (no se guardan).
    Source { path: Option<String> },
    Ascii { settings: AsciiSettings },
    Drawing { cols: u32, rows: u32, cells: Vec<Option<DrawCell>> },
    Generative { planet: PlanetParams },
    /// Máscara de color: recolorea las celdas con carácter de las capas de abajo.
    Paint { cols: u32, rows: u32, cells: Vec<Option<[u8; 3]>> },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayerTag {
    Background,
    Source,
    Ascii,
    Drawing,
    Generative,
    Paint,
}

impl LayerKind {
    pub fn tag(&self) -> LayerTag {
        match self {
            LayerKind::Background { .. } => LayerTag::Background,
            LayerKind::Source { .. } => LayerTag::Source,
            LayerKind::Ascii { .. } => LayerTag::Ascii,
            LayerKind::Drawing { .. } => LayerTag::Drawing,
            LayerKind::Generative { .. } => LayerTag::Generative,
            LayerKind::Paint { .. } => LayerTag::Paint,
        }
    }

    pub fn new_drawing(cols: u32, rows: u32) -> LayerKind {
        LayerKind::Drawing { cols, rows, cells: vec![None; cols as usize * rows as usize] }
    }

    pub fn new_paint(cols: u32, rows: u32) -> LayerKind {
        LayerKind::Paint { cols, rows, cells: vec![None; cols as usize * rows as usize] }
    }

    /// Qué hace esta capa, en una línea para la interfaz.
    pub fn describe(&self) -> &'static str {
        match self {
            LayerKind::Background { .. } => "Color de fondo del lienzo",
            LayerKind::Source { .. } => "La imagen o el video original (guía)",
            LayerKind::Ascii { .. } => "Convierte la fuente en caracteres",
            LayerKind::Drawing { .. } => "Tu dibujo a mano con caracteres",
            LayerKind::Generative { .. } => "Arte procedural: planeta con luz",
            LayerKind::Paint { .. } => "Color pintado sobre el resultado",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Layer {
    pub id: u64,
    pub name: String,
    pub visible: bool,
    pub opacity: f32,
    pub kind: LayerKind,
}

/// Cuadros de la fuente (uno para imagen, varios para video). No se serializa.
#[derive(Clone, Default)]
pub struct Media {
    pub frames: Vec<Arc<RgbImage>>,
    pub fps: f32,
}

impl std::fmt::Debug for Media {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Media({} cuadros)", self.frames.len())
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Document {
    pub version: u32,
    /// Imagen o video (los archivos 0.1 se abren como video).
    #[serde(default)]
    pub kind: DocKind,
    pub cols: u32,
    pub rows: u32,
    /// Proporción ancho/alto del lienzo; las filas se derivan de ella al cambiar las columnas.
    #[serde(default = "default_aspect")]
    pub aspect: f32,
    /// Rampa: nombre de preset (clasico, bloques, binario, denso) o caracteres propios.
    pub ramp: String,
    /// Tinta del lienzo: fuente, espectro, fosforo, ambar, papel.
    pub ink: String,
    /// Capas de abajo (índice 0) hacia arriba.
    pub layers: Vec<Layer>,
    pub timeline: Timeline,
    pub next_id: u64,
    #[serde(skip)]
    pub media: Media,
}

impl Document {
    /// Documento inicial del mockup: Fondo, Imagen fuente (oculta), ASCII, Dibujo a mano, Generativo · planeta.
    pub fn new_default(cols: u32, rows: u32) -> Document {
        let (cols, rows) = (cols.max(1), rows.max(1));
        let mut d = Document {
            version: crate::file::FORMAT_VERSION,
            kind: DocKind::Video,
            cols,
            rows,
            aspect: default_aspect(),
            ramp: "clasico".into(),
            ink: "espectro".into(),
            layers: Vec::new(),
            timeline: Timeline::new(120, 24),
            next_id: 1,
            media: Media::default(),
        };
        d.add_layer("Fondo", LayerKind::Background { color: CARBON });
        let src = d.add_layer("Imagen fuente", LayerKind::Source { path: None });
        d.layer_mut(src).unwrap().visible = false;
        d.add_layer("ASCII", LayerKind::Ascii { settings: AsciiSettings::default() });
        d.add_layer("Dibujo a mano", LayerKind::new_drawing(cols, rows));
        d.add_layer("Generativo · planeta", LayerKind::Generative { planet: PlanetParams::default() });
        d.timeline.set_key(Param::LightAngle, 0, 0.0, Ease::Linear);
        d.timeline.set_key(Param::LightAngle, 120, 360.0, Ease::Linear);
        d
    }

    /// Documento en blanco: Fondo + Dibujo a mano. Con `template` añade el planeta (y en video, su luz animada).
    pub fn new_blank(kind: DocKind, cols: u32, aspect: f32, cell_aspect: f32, template: bool) -> Document {
        let mut d = Document {
            version: crate::file::FORMAT_VERSION,
            kind,
            cols: 1,
            rows: 1,
            aspect: if aspect.is_finite() && aspect > 0.0 { aspect } else { default_aspect() },
            ramp: "clasico".into(),
            ink: "fuente".into(),
            layers: Vec::new(),
            timeline: Timeline::new(120, 24),
            next_id: 1,
            media: Media::default(),
        };
        d.add_layer("Fondo", LayerKind::Background { color: CARBON });
        d.add_layer("Dibujo a mano", LayerKind::new_drawing(1, 1));
        if template {
            d.ink = "espectro".into();
            d.add_layer("Generativo · planeta", LayerKind::Generative { planet: PlanetParams::default() });
            if kind == DocKind::Video {
                d.timeline.set_key(Param::LightAngle, 0, 0.0, Ease::Linear);
                d.timeline.set_key(Param::LightAngle, 120, 360.0, Ease::Linear);
            }
        }
        d.set_cols(cols, cell_aspect);
        d
    }

    /// Asegura las capas Fuente (oculta) y ASCII justo encima del fondo; devuelve sus ids.
    pub fn ensure_source_layers(&mut self) -> (u64, u64) {
        let at = self.layers.iter().position(|l| l.kind.tag() != LayerTag::Background).unwrap_or(self.layers.len());
        let src = match self.layer_id(LayerTag::Source) {
            Some(id) => id,
            None => {
                let id = self.add_layer("Imagen fuente", LayerKind::Source { path: None });
                let mut l = self.layers.pop().expect("recién añadida");
                l.visible = false;
                self.layers.insert(at, l);
                id
            }
        };
        let ascii = match self.layer_id(LayerTag::Ascii) {
            Some(id) => id,
            None => {
                let id = self.add_layer("ASCII", LayerKind::Ascii { settings: AsciiSettings::default() });
                let l = self.layers.pop().expect("recién añadida");
                let after_src = self.index_of(src).map(|i| i + 1).unwrap_or(at);
                self.layers.insert(after_src, l);
                id
            }
        };
        (src, ascii)
    }

    /// Añade una capa arriba de todas y devuelve su id.
    pub fn add_layer(&mut self, name: &str, kind: LayerKind) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.layers.push(Layer { id, name: name.into(), visible: true, opacity: 1.0, kind });
        id
    }

    pub fn layer_index(&self, tag: LayerTag) -> Option<usize> {
        self.layers.iter().position(|l| l.kind.tag() == tag)
    }
    pub fn layer_id(&self, tag: LayerTag) -> Option<u64> {
        self.layer_index(tag).map(|i| self.layers[i].id)
    }
    pub fn index_of(&self, id: u64) -> Option<usize> {
        self.layers.iter().position(|l| l.id == id)
    }
    pub fn layer(&self, id: u64) -> Option<&Layer> {
        self.layers.iter().find(|l| l.id == id)
    }
    pub fn layer_mut(&mut self, id: u64) -> Option<&mut Layer> {
        self.layers.iter_mut().find(|l| l.id == id)
    }

    /// Celda pintada de una capa de dibujo, o `None` si está vacía o fuera de rango.
    pub fn drawing_cell(&self, id: u64, x: u32, y: u32) -> Option<DrawCell> {
        match &self.layer(id)?.kind {
            LayerKind::Drawing { cols, rows, cells } if x < *cols && y < *rows => cells.get((y * cols + x) as usize).copied().flatten(),
            _ => None,
        }
    }

    /// Cambia el tamaño del lienzo; el dibujo a mano conserva su esquina superior izquierda.
    pub fn set_size(&mut self, cols: u32, rows: u32) {
        let (cols, rows) = (cols.max(1), rows.max(1));
        fn remap<T: Copy>(cells: &mut Vec<Option<T>>, c: &mut u32, r: &mut u32, cols: u32, rows: u32) {
            let mut out = vec![None; cols as usize * rows as usize];
            for y in 0..rows.min(*r) {
                for x in 0..cols.min(*c) {
                    out[(y * cols + x) as usize] = cells.get((y * *c + x) as usize).copied().flatten();
                }
            }
            *cells = out;
            *c = cols;
            *r = rows;
        }
        for l in &mut self.layers {
            match &mut l.kind {
                LayerKind::Drawing { cols: c, rows: r, cells } => remap(cells, c, r, cols, rows),
                LayerKind::Paint { cols: c, rows: r, cells } => remap(cells, c, r, cols, rows),
                _ => {}
            }
        }
        self.cols = cols;
        self.rows = rows;
    }

    /// Cambia las columnas (4..=400) y deriva las filas de `aspect`; `cell_aspect` = ancho/alto de celda.
    pub fn set_cols(&mut self, cols: u32, cell_aspect: f32) {
        let cols = cols.clamp(4, MAX_SIDE);
        let a = if self.aspect.is_finite() && self.aspect > 0.0 { self.aspect } else { default_aspect() };
        let rows = ((cols as f32 * cell_aspect / a).round() as u32).clamp(2, MAX_SIDE);
        self.set_size(cols, rows);
    }

    pub fn ramp(&self) -> Ramp {
        preset(&self.ramp).unwrap_or_else(|| Ramp::new(&self.ramp))
    }

    pub fn background(&self) -> Rgb {
        let c = self
            .layers
            .iter()
            .find_map(|l| match l.kind {
                LayerKind::Background { color } if l.visible => Some(color),
                _ => None,
            })
            .unwrap_or(CARBON);
        Rgb::new(c[0], c[1], c[2])
    }

    /// Parámetros ASCII efectivos en un fotograma (aplica las pistas animadas).
    pub fn ascii_at(&self, base: &AsciiSettings, frame: u32) -> AsciiSettings {
        let t = &self.timeline;
        let mut s = base.clone();
        if let Some(v) = t.value(Param::Gamma, frame) {
            s.gamma = v;
        }
        if let Some(v) = t.value(Param::Saturation, frame) {
            s.saturation = v;
        }
        if let Some(v) = t.value(Param::Contrast, frame) {
            s.contrast = v;
        }
        s
    }

    /// Parámetros del planeta efectivos en un fotograma.
    pub fn planet_at(&self, base: &PlanetParams, frame: u32) -> PlanetParams {
        let t = &self.timeline;
        let mut p = base.clone();
        if let Some(v) = t.value(Param::LightAngle, frame) {
            p.light_angle = v;
        }
        if let Some(v) = t.value(Param::Gamma, frame) {
            p.gamma = v;
        }
        if let Some(v) = t.value(Param::Seed, frame) {
            p.seed = v.max(0.0).round() as u32;
        }
        if let Some(v) = t.value(Param::Grain, frame) {
            p.grain = v;
        }
        p
    }
}
