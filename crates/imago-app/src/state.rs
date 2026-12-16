//! Estado de la aplicación y sus acciones (independiente de la ventana).
use crate::export;
use crate::settings::Settings;
use anyhow::{anyhow, Context, Result};
use imago_core::{calibrate, preset, RgbImage};
use imago_doc::{
    composite, flood_fill, load, paint_cells, save, type_text, Command, Document, DrawCell, Ease, Frame, History, LayerKind, LayerTag,
    Media, Param, RenderCache,
};
use imago_io::{load_image, MonoFont};
use imago_render::{FontId, Fonts, ImageId, Renderer};
use imago_ui::UiState;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Select,
    Brush,
    Eraser,
    Fill,
    Text,
    Picker,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Image,
    Draw,
    Gen,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportFmt {
    Png,
    Txt,
    Ansi,
    Mp4,
}

/// Respuesta a «hay cambios sin guardar».
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unsaved {
    Save,
    Discard,
    Cancel,
}

/// Pregunta al usuario con un diálogo del sistema.
pub fn ask_discard_dialog() -> Unsaved {
    match rfd::MessageDialog::new()
        .set_title("IMAGO")
        .set_description("Hay cambios sin guardar. ¿Guardarlos antes de continuar?")
        .set_buttons(rfd::MessageButtons::YesNoCancel)
        .show()
    {
        rfd::MessageDialogResult::Yes => Unsaved::Save,
        rfd::MessageDialogResult::No => Unsaved::Discard,
        _ => Unsaved::Cancel,
    }
}

/// Pedidos a la ventana que la app no puede cumplir sola.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Request {
    DragWindow,
    Minimize,
    ToggleMaximize,
    Close,
}

/// Presets de rampa: (etiqueta, nombre de preset).
pub const PRESETS: [(&str, &str); 4] = [("clásico", "clasico"), ("bloques", "bloques"), ("binario", "binario"), ("denso", "denso")];

pub struct App {
    pub settings: Settings,
    pub doc: Document,
    pub history: History,
    pub cache: RenderCache,
    pub path: Option<PathBuf>,
    pub dirty: bool,
    pub ui: UiState,
    pub tool: Tool,
    pub mode: Mode,
    pub active: u64,
    pub frame: u32,
    pub playing: bool,
    play_clock: Option<Instant>,
    play_accum: f64,
    pub zoom: f32,
    pub pan: (f32, f32),
    pub brush: DrawCell,
    pub text_at: Option<(u32, u32)>,
    pub stroke: Option<Command>,
    pub last_cell: Option<(u32, u32)>,
    pub hover_cell: Option<(u32, u32)>,
    pub status: String,
    pub status_err: bool,
    /// Ayuda contextual (se muestra en la barra de estado mientras el ratón está encima).
    pub hint: Option<String>,
    /// Última posición del ratón (para desplazar el lienzo arrastrando).
    pub last_mouse: (f32, f32),
    pub panning: bool,
    pub render_ms: f32,
    pub settings_open: bool,
    pub settings_tab: usize,
    pub export_fmt: ExportFmt,
    pub requests: Vec<Request>,
    pub current: Option<Frame>,
    pub cicada: Option<(ImageId, f32, f32)>,
    pub source_img: Option<(ImageId, usize)>,
    /// Rampas de los presets calibradas por cobertura real de JetBrains Mono.
    pub ramps: Vec<String>,
    /// Ancho/alto de una celda del lienzo (avance de JetBrains Mono con interlineado 1).
    pub cell_aspect: f32,
    pub splash_until: Option<Instant>,
    pub started: Instant,
    pub adapter: String,
    /// Copia del documento al empezar un gesto (para deshacer cambios de parámetros).
    pub press_snapshot: Option<Document>,
    pub edited: bool,
    /// Pregunta antes de descartar cambios (reemplazable en pruebas).
    pub ask_discard: fn() -> Unsaved,
    pub custom_ramp: String,
}

impl App {
    pub fn new(fonts: &Fonts, settings: Settings) -> App {
        let cell_aspect = {
            let px = 100.0;
            fonts.metrics(FontId::Mono, 'M', px).advance_width / px
        };
        let ramps: Vec<String> = match MonoFont::from_bytes(export::MONO_TTF, 48.0) {
            Ok(f) => PRESETS.iter().map(|(_, n)| calibrate(&preset(n).map(|r| r.as_string()).unwrap_or_default(), |c| f.coverage(c)).as_string()).collect(),
            Err(_) => PRESETS.iter().map(|(_, n)| preset(n).map(|r| r.as_string()).unwrap_or_default()).collect(),
        };
        let mut doc = Document::new_default(settings.default_cols, 60);
        doc.set_cols(settings.default_cols, cell_aspect);
        doc.ramp = ramps[0].clone();
        let active = doc.layer_id(LayerTag::Generative).unwrap_or(0);
        App {
            settings,
            doc,
            history: History::default(),
            cache: RenderCache::default(),
            path: None,
            dirty: false,
            ui: UiState::default(),
            tool: Tool::Select,
            mode: Mode::Gen,
            active,
            frame: 24,
            playing: true,
            play_clock: None,
            play_accum: 0.0,
            zoom: 1.0,
            pan: (0.0, 0.0),
            brush: DrawCell { ch: '@', fg: [0xF5, 0xF4, 0xED] },
            text_at: None,
            stroke: None,
            last_cell: None,
            hover_cell: None,
            status: "listo".into(),
            status_err: false,
            hint: None,
            last_mouse: (0.0, 0.0),
            panning: false,
            render_ms: 0.0,
            settings_open: false,
            settings_tab: 0,
            export_fmt: ExportFmt::Png,
            requests: Vec::new(),
            current: None,
            cicada: None,
            source_img: None,
            ramps,
            cell_aspect,
            splash_until: None,
            started: Instant::now(),
            adapter: String::new(),
            press_snapshot: None,
            edited: false,
            ask_discard: ask_discard_dialog,
            custom_ramp: String::new(),
        }
    }

    /// Sube las imágenes de marca al renderer.
    pub fn attach(&mut self, r: &mut Renderer) {
        let (w, h, rgba) = crate::brand::cicada_rgba();
        self.cicada = Some((r.create_image(w, h, &rgba), w as f32, h as f32));
        self.adapter = r.adapter_name().to_string();
    }

    pub fn ok(&mut self, msg: impl Into<String>) {
        self.status = msg.into();
        self.status_err = false;
    }
    pub fn err(&mut self, e: impl std::fmt::Display) {
        self.status = e.to_string();
        self.status_err = true;
    }

    pub fn title(&self) -> String {
        self.path
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "sin_titulo.imago".into())
    }

    // ---------- reproducción ----------

    /// Avanza el cabezal según el tiempo real si está reproduciendo.
    pub fn tick(&mut self) {
        let now = Instant::now();
        if !self.playing {
            self.play_clock = None;
            return;
        }
        let last = self.play_clock.replace(now).unwrap_or(now);
        self.play_accum += now.duration_since(last).as_secs_f64() * self.doc.timeline.fps as f64;
        let steps = self.play_accum.floor();
        if steps >= 1.0 {
            self.play_accum -= steps;
            let n = self.doc.timeline.frames.max(1);
            self.frame = ((self.frame as u64 + steps as u64) % n as u64) as u32;
        }
    }

    pub fn set_frame(&mut self, f: i64) {
        let n = self.doc.timeline.frames.max(1) as i64;
        self.frame = f.rem_euclid(n) as u32;
    }

    pub fn animating(&self) -> bool {
        self.playing || self.splash_until.is_some_and(|t| Instant::now() < t)
    }

    /// Compone el fotograma actual (las partes costosas quedan en caché).
    pub fn compose(&mut self) -> &Frame {
        let t = Instant::now();
        let f = composite(&self.doc, self.frame, self.cell_aspect, &mut self.cache);
        let ms = t.elapsed().as_secs_f32() * 1000.0;
        self.render_ms = if self.render_ms == 0.0 { ms } else { self.render_ms * 0.9 + ms * 0.1 };
        self.current = Some(f);
        self.current.as_ref().unwrap()
    }

    // ---------- deshacer ----------

    /// Llamar al presionar: guarda una copia para deshacer el gesto entero.
    pub fn begin_gesture(&mut self) {
        self.press_snapshot = Some(self.doc.clone());
        self.edited = false;
    }

    /// Inicio de cuadro: un clic o un giro de rueda (sin botón pulsado) abre un gesto de deshacer.
    pub fn input_begin(&mut self, pressed: bool, wheel: f32, down: bool) {
        if pressed || (wheel != 0.0 && !down && self.press_snapshot.is_none()) {
            self.begin_gesture();
        }
    }

    /// Fin de cuadro: cierra el gesto al soltar o cuando ya no hay botón pulsado.
    pub fn input_end(&mut self, released: bool, down: bool) {
        if released || (!down && self.press_snapshot.is_some()) {
            self.end_gesture();
        }
    }

    /// Llamar al soltar: registra el cambio de parámetros si lo hubo.
    pub fn end_gesture(&mut self) {
        if let Some(before) = self.press_snapshot.take() {
            if self.edited {
                self.history.push(Command::Replace { before: Box::new(before), after: Box::new(self.doc.clone()) });
                self.dirty = true;
            }
        }
        self.edited = false;
        if let Some(cmd) = self.stroke.take() {
            if !cmd.is_empty() {
                self.history.push(cmd);
                self.dirty = true;
            }
        }
        self.last_cell = None;
    }

    /// Aplica un cambio inmediato (menú, teclado, rueda) como un paso de deshacer.
    pub fn change(&mut self, f: impl FnOnce(&mut App)) {
        let before = self.doc.clone();
        f(self);
        self.history.push(Command::Replace { before: Box::new(before), after: Box::new(self.doc.clone()) });
        self.dirty = true;
    }

    pub fn undo(&mut self) {
        if self.history.undo(&mut self.doc) {
            self.dirty = true;
            self.fix_active();
            self.ok("deshacer");
        }
    }
    pub fn redo(&mut self) {
        if self.history.redo(&mut self.doc) {
            self.dirty = true;
            self.fix_active();
            self.ok("rehacer");
        }
    }

    fn fix_active(&mut self) {
        if self.doc.layer(self.active).is_none() {
            self.active = self.doc.layers.last().map(|l| l.id).unwrap_or(0);
        }
    }

    // ---------- capas y modos ----------

    pub fn select_layer(&mut self, id: u64) {
        self.active = id;
        self.mode = match self.doc.layer(id).map(|l| l.kind.tag()) {
            Some(LayerTag::Drawing) => Mode::Draw,
            Some(LayerTag::Generative) => Mode::Gen,
            _ => Mode::Image,
        };
    }

    pub fn set_mode(&mut self, m: Mode) {
        self.mode = m;
        let tag = match m {
            Mode::Image => LayerTag::Ascii,
            Mode::Draw => LayerTag::Drawing,
            Mode::Gen => LayerTag::Generative,
        };
        if let Some(id) = self.doc.layer_id(tag) {
            self.active = id;
        }
        if m == Mode::Draw && matches!(self.tool, Tool::Select) {
            self.tool = Tool::Brush;
        }
    }

    /// Capa de dibujo donde pintar: la activa si es de dibujo, si no la primera.
    /// Si está oculta o con opacidad 0 no se pinta (se avisa en la barra de estado).
    pub fn drawing_layer(&mut self) -> Option<u64> {
        let id = if matches!(self.doc.layer(self.active).map(|l| l.kind.tag()), Some(LayerTag::Drawing)) {
            self.active
        } else {
            let id = self.doc.layer_id(LayerTag::Drawing)?;
            self.active = id;
            id
        };
        let l = self.doc.layer(id)?;
        if !l.visible || l.opacity <= 0.0 {
            let name = l.name.clone();
            self.err(format!("«{name}» está oculta — muéstrala con ◉ para dibujar"));
            return None;
        }
        Some(id)
    }

    pub fn add_drawing_layer(&mut self) {
        self.change(|a| {
            let (c, r) = (a.doc.cols, a.doc.rows);
            let n = a.doc.layers.iter().filter(|l| l.kind.tag() == LayerTag::Drawing).count() + 1;
            let id = a.doc.add_layer(&format!("Dibujo {n}"), LayerKind::Drawing { cols: c, rows: r, cells: vec![None; (c * r) as usize] });
            a.active = id;
        });
        self.mode = Mode::Draw;
    }

    pub fn delete_active_layer(&mut self) {
        let Some(i) = self.doc.index_of(self.active) else { return };
        let is_drawing = self.doc.layers[i].kind.tag() == LayerTag::Drawing;
        let drawings = self.doc.layers.iter().filter(|l| l.kind.tag() == LayerTag::Drawing).count();
        if !is_drawing || drawings < 2 {
            self.err("solo se pueden eliminar capas de dibujo adicionales");
            return;
        }
        self.change(|a| {
            a.doc.layers.remove(i);
        });
        self.fix_active();
    }

    pub fn move_active_layer(&mut self, up: bool) {
        let Some(i) = self.doc.index_of(self.active) else { return };
        let j = if up { i + 1 } else { i.wrapping_sub(1) };
        if j >= self.doc.layers.len() || i == 0 || j == 0 {
            return;
        }
        self.change(|a| a.doc.layers.swap(i, j));
    }

    pub fn toggle_visible(&mut self, id: u64) {
        self.change(|a| {
            if let Some(l) = a.doc.layer_mut(id) {
                l.visible = !l.visible;
            }
        });
    }

    pub fn clear_drawing(&mut self) {
        let Some(id) = self.drawing_layer() else { return };
        let all: Vec<(u32, u32)> = (0..self.doc.rows).flat_map(|y| (0..self.doc.cols).map(move |x| (x, y))).collect();
        let cmd = paint_cells(&mut self.doc, id, &all, None);
        self.history.push(cmd);
        self.dirty = true;
    }

    pub fn pick_preset(&mut self, i: usize) {
        if let Some(r) = self.ramps.get(i).cloned() {
            self.doc.ramp = r;
            self.edited = true;
        }
    }

    pub fn preset_index(&self) -> Option<usize> {
        self.ramps.iter().position(|r| *r == self.doc.ramp).or_else(|| PRESETS.iter().position(|(_, n)| *n == self.doc.ramp))
    }

    pub fn set_cols(&mut self, cols: u32) {
        self.doc.set_cols(cols, self.cell_aspect);
        self.edited = true;
    }

    // ---------- herramientas sobre el lienzo ----------

    /// Aplica la herramienta activa en la celda `(x, y)`; `first` = inicio del gesto.
    pub fn apply_tool(&mut self, x: u32, y: u32, first: bool) {
        match self.tool {
            Tool::Select => {}
            Tool::Brush | Tool::Eraser => {
                let Some(id) = self.drawing_layer() else { return };
                let value = if self.tool == Tool::Brush { Some(self.brush) } else { None };
                let cells = match self.last_cell.filter(|_| !first) {
                    Some(p) => line_cells(p, (x, y)),
                    None => vec![(x, y)],
                };
                let cmd = paint_cells(&mut self.doc, id, &cells, value);
                match &mut self.stroke {
                    Some(s) => {
                        let _ = s.merge(cmd);
                    }
                    None => self.stroke = Some(cmd),
                }
                self.last_cell = Some((x, y));
            }
            Tool::Fill if first => {
                let Some(id) = self.drawing_layer() else { return };
                let grid = composite(&self.doc, self.frame, self.cell_aspect, &mut self.cache).grid;
                let cmd = flood_fill(&mut self.doc, &grid, id, x, y, self.brush);
                self.history.push(cmd);
                self.dirty = true;
            }
            Tool::Text if first => {
                self.text_at = Some((x, y));
                self.drawing_layer();
            }
            Tool::Picker if first => {
                if let Some(f) = &self.current {
                    if x < f.grid.cols && y < f.grid.rows {
                        let c = f.grid.get(x, y);
                        if c.ch != ' ' {
                            self.brush = DrawCell { ch: c.ch, fg: [c.fg.r, c.fg.g, c.fg.b] };
                            self.ok(format!("pincel: «{}» #{:02X}{:02X}{:02X}", c.ch, c.fg.r, c.fg.g, c.fg.b));
                            self.tool = Tool::Brush;
                        }
                    }
                }
            }
            _ => {}
        }
    }

    /// Texto escrito con la herramienta Texto.
    pub fn type_chars(&mut self, s: &str, backspace: bool, enter: bool) {
        let Some((x, y)) = self.text_at else { return };
        let Some(id) = self.drawing_layer() else { return };
        if backspace && x > 0 {
            let cmd = paint_cells(&mut self.doc, id, &[(x - 1, y)], None);
            self.history.push(cmd);
            self.text_at = Some((x - 1, y));
        }
        if enter {
            self.text_at = Some((x, (y + 1).min(self.doc.rows.saturating_sub(1))));
        }
        if !s.is_empty() {
            let (x, y) = self.text_at.unwrap_or((x, y));
            let cmd = type_text(&mut self.doc, id, x, y, s, self.brush.fg);
            self.history.push(cmd);
            let n = s.chars().count() as u32;
            self.text_at = Some(((x + n).min(self.doc.cols.saturating_sub(1)), y));
        }
        self.dirty = true;
    }

    // ---------- línea de tiempo ----------

    pub fn param_value(&self, p: Param) -> f32 {
        if let Some(v) = self.doc.timeline.value(p, self.frame) {
            return v;
        }
        let planet = self.doc.layers.iter().find_map(|l| match &l.kind {
            LayerKind::Generative { planet } => Some(planet.clone()),
            _ => None,
        });
        let ascii = self.doc.layers.iter().find_map(|l| match &l.kind {
            LayerKind::Ascii { settings } => Some(settings.clone()),
            _ => None,
        });
        match p {
            Param::LightAngle => planet.map(|p| p.light_angle).unwrap_or(0.0),
            Param::Gamma => ascii.map(|a| a.gamma).unwrap_or(0.8),
            Param::Seed => planet.map(|p| p.seed as f32).unwrap_or(0.0),
            Param::Grain => planet.map(|p| p.grain).unwrap_or(0.015),
            Param::Saturation => ascii.as_ref().map(|a| a.saturation).unwrap_or(1.25),
            Param::Contrast => ascii.map(|a| a.contrast).unwrap_or(2.5),
        }
    }

    pub fn add_key(&mut self, p: Param, frame: u32) {
        let v = self.param_value_at(p, frame);
        let ease = match p {
            Param::Seed => Ease::Step,
            Param::LightAngle => Ease::Linear,
            _ => Ease::Smooth,
        };
        self.change(|a| a.doc.timeline.set_key(p, frame, v, ease));
    }

    fn param_value_at(&self, p: Param, frame: u32) -> f32 {
        self.doc.timeline.value(p, frame).unwrap_or_else(|| self.param_value(p))
    }

    pub fn remove_key(&mut self, p: Param, frame: u32) {
        self.change(|a| a.doc.timeline.remove_key(p, frame));
    }

    // ---------- archivos ----------

    fn dialog_dir(&self) -> Option<PathBuf> {
        self.settings.last_dir.as_ref().map(PathBuf::from).filter(|p| p.is_dir())
    }

    fn remember_dir(&mut self, p: &Path) {
        if let Some(d) = p.parent() {
            self.settings.last_dir = Some(d.to_string_lossy().into_owned());
            self.settings.save();
        }
    }

    /// `true` si se puede reemplazar el documento: no hay cambios, se guardaron o el usuario los descarta.
    pub fn may_discard(&mut self) -> bool {
        if !self.dirty {
            return true;
        }
        match (self.ask_discard)() {
            Unsaved::Discard => true,
            Unsaved::Cancel => false,
            Unsaved::Save => {
                self.dlg_save(false);
                !self.dirty
            }
        }
    }

    pub fn new_document(&mut self) {
        if !self.may_discard() {
            return;
        }
        let mut doc = Document::new_default(self.settings.default_cols, 60);
        doc.set_cols(self.settings.default_cols, self.cell_aspect);
        doc.ramp = self.ramps[0].clone();
        self.doc = doc;
        self.history.clear();
        self.path = None;
        self.dirty = false;
        self.frame = 0;
        self.active = self.doc.layer_id(LayerTag::Generative).unwrap_or(0);
        self.mode = Mode::Gen;
        self.ok("documento nuevo");
    }

    /// Abre un proyecto, una imagen o un video según la extensión.
    pub fn open_path(&mut self, p: &Path) {
        let ext = p.extension().and_then(|e| e.to_str()).map(|e| e.to_ascii_lowercase()).unwrap_or_default();
        let r = if ext == "imago" {
            if !self.may_discard() {
                return;
            }
            self.open_project(p)
        } else if export::is_video(p) {
            self.import_video(p)
        } else {
            self.import_image(p)
        };
        match r {
            Ok(()) => self.remember_dir(p),
            Err(e) => self.err(format!("{e:#}")),
        }
    }

    fn open_project(&mut self, p: &Path) -> Result<()> {
        let mut doc = load(p)?;
        let src = doc.layers.iter().find_map(|l| match &l.kind {
            LayerKind::Source { path: Some(s) } => Some(PathBuf::from(s)),
            _ => None,
        });
        let mut note = String::new();
        if let Some(s) = src {
            match self.read_media(&s) {
                Ok(m) => doc.media = m,
                Err(_) => note = format!(" · no se encontró la fuente {}", s.display()),
            }
        }
        self.doc = doc;
        self.history.clear();
        self.path = Some(p.to_path_buf());
        self.dirty = false;
        self.frame = 0;
        self.fix_active();
        self.select_layer(self.doc.layer_id(LayerTag::Ascii).unwrap_or(self.active));
        self.ok(format!("abierto {}{note}", p.display()));
        Ok(())
    }

    fn read_media(&self, p: &Path) -> Result<Media> {
        if export::is_video(p) {
            let ff = self.settings.ffmpeg().ok_or_else(|| anyhow!("importar video necesita ffmpeg — indica su ruta en Ajustes › Exportación"))?;
            let frames = imago_io::import_video(&ff, p, self.doc.timeline.fps, 640, 360)?;
            Ok(Media { frames: frames.into_iter().map(Arc::new).collect(), fps: self.doc.timeline.fps as f32 })
        } else {
            let img = load_image(p)?;
            Ok(Media { frames: vec![Arc::new(img)], fps: 0.0 })
        }
    }

    fn set_media(&mut self, p: &Path, media: Media) {
        let (w, h) = media.frames.first().map(|i| (i.width, i.height)).unwrap_or((1, 1));
        let n = media.frames.len() as u32;
        let path = p.to_string_lossy().into_owned();
        self.change(|a| {
            a.doc.media = media;
            a.doc.aspect = w as f32 / h.max(1) as f32;
            let cols = a.doc.cols;
            a.doc.set_cols(cols, a.cell_aspect);
            for l in &mut a.doc.layers {
                match &mut l.kind {
                    LayerKind::Source { path: sp } => *sp = Some(path.clone()),
                    LayerKind::Ascii { .. } => l.visible = true,
                    LayerKind::Generative { .. } => l.visible = false,
                    _ => {}
                }
            }
            if n > 1 {
                a.doc.timeline.frames = n;
            }
        });
        self.set_mode(Mode::Image);
    }

    pub fn import_image(&mut self, p: &Path) -> Result<()> {
        let img = load_image(p)?;
        let (w, h) = (img.width, img.height);
        self.set_media(p, Media { frames: vec![Arc::new(img)], fps: 0.0 });
        self.ok(format!("imagen {}×{} → {}×{} celdas", w, h, self.doc.cols, self.doc.rows));
        Ok(())
    }

    pub fn import_video(&mut self, p: &Path) -> Result<()> {
        let media = self.read_media(p)?;
        let n = media.frames.len();
        self.set_media(p, media);
        self.frame = 0;
        self.ok(format!("video importado: {n} cuadros a {} fps", self.doc.timeline.fps));
        Ok(())
    }

    pub fn save_to(&mut self, p: &Path) -> Result<()> {
        save(p, &self.doc)?;
        self.path = Some(p.to_path_buf());
        self.dirty = false;
        self.remember_dir(p);
        self.ok(format!("guardado {}", p.display()));
        Ok(())
    }

    // ---------- diálogos del sistema ----------

    pub fn dlg_open(&mut self) {
        let mut d = rfd::FileDialog::new()
            .set_title("Abrir")
            .add_filter("Todo lo compatible", &["imago", "png", "jpg", "jpeg", "webp", "mp4", "mov", "webm", "mkv", "gif"])
            .add_filter("Proyecto IMAGO", &["imago"]);
        if let Some(dir) = self.dialog_dir() {
            d = d.set_directory(dir);
        }
        if let Some(p) = d.pick_file() {
            self.open_path(&p);
        }
    }

    pub fn dlg_import(&mut self, video: bool) {
        let mut d = rfd::FileDialog::new().set_title(if video { "Importar video" } else { "Importar imagen" });
        d = if video { d.add_filter("Video", &["mp4", "mov", "webm", "mkv", "avi", "gif"]) } else { d.add_filter("Imagen", &["png", "jpg", "jpeg", "webp"]) };
        if let Some(dir) = self.dialog_dir() {
            d = d.set_directory(dir);
        }
        if let Some(p) = d.pick_file() {
            self.open_path(&p);
        }
    }

    pub fn dlg_save(&mut self, as_new: bool) {
        let target = match (&self.path, as_new) {
            (Some(p), false) => Some(p.clone()),
            _ => {
                let mut d = rfd::FileDialog::new().set_title("Guardar proyecto").add_filter("Proyecto IMAGO", &["imago"]).set_file_name(self.title());
                if let Some(dir) = self.dialog_dir() {
                    d = d.set_directory(dir);
                }
                d.save_file()
            }
        };
        if let Some(mut p) = target {
            if p.extension().is_none() {
                p.set_extension("imago");
            }
            if let Err(e) = self.save_to(&p) {
                self.err(format!("{e:#}"));
            }
        }
    }

    pub fn export(&mut self, fmt: ExportFmt) {
        let (name, ext, label) = match fmt {
            ExportFmt::Png => ("PNG", "png", "Imagen PNG"),
            ExportFmt::Txt => ("TXT", "txt", "Texto"),
            ExportFmt::Ansi => ("ANSI", "ans", "Texto ANSI"),
            ExportFmt::Mp4 => ("MP4", "mp4", "Video MP4"),
        };
        if fmt == ExportFmt::Mp4 && self.settings.ffmpeg().is_none() {
            self.err("no se encontró ffmpeg — instálalo o indica su ruta en Ajustes › Exportación (Exportar › Secuencia PNG funciona sin él)");
            return;
        }
        let stem = self.title().trim_end_matches(".imago").to_string();
        let mut d = rfd::FileDialog::new().set_title(format!("Exportar {name}")).add_filter(label, &[ext]).set_file_name(format!("{stem}.{ext}"));
        if let Some(dir) = self.dialog_dir() {
            d = d.set_directory(dir);
        }
        let Some(p) = d.save_file() else { return };
        let px = self.settings.export_px;
        let r = match fmt {
            ExportFmt::Png => export::export_png(&p, &self.doc, self.frame, self.cell_aspect, px).map(|_| "fotograma exportado".to_string()),
            ExportFmt::Txt => export::export_text(&p, &self.doc, self.frame, self.cell_aspect, false).map(|_| "texto exportado".into()),
            ExportFmt::Ansi => export::export_text(&p, &self.doc, self.frame, self.cell_aspect, true).map(|_| "ANSI exportado".into()),
            ExportFmt::Mp4 => export::export_mp4(&p, self.settings.ffmpeg(), &self.doc, self.cell_aspect, px).map(|n| format!("video exportado: {n} cuadros")),
        };
        self.remember_dir(&p);
        match r {
            Ok(m) => self.ok(format!("{m} → {}", p.display())),
            Err(e) => self.err(format!("{e:#}")),
        }
    }

    pub fn export_sequence_dialog(&mut self) {
        let mut d = rfd::FileDialog::new().set_title("Carpeta para la secuencia PNG");
        if let Some(dir) = self.dialog_dir() {
            d = d.set_directory(dir);
        }
        let Some(dir) = d.pick_folder() else { return };
        match export::export_sequence(&dir, &self.doc, self.cell_aspect, self.settings.export_px) {
            Ok(n) => self.ok(format!("{n} fotogramas → {}", dir.display())),
            Err(e) => self.err(format!("{e:#}")),
        }
    }

    /// Imagen fuente del fotograma actual subida a la GPU (se resube solo si cambia).
    pub fn source_image(&mut self, r: &mut Renderer, img: &Arc<RgbImage>) -> ImageId {
        let key = Arc::as_ptr(img) as usize;
        if let Some((id, k)) = self.source_img {
            if k == key {
                return id;
            }
            r.update_image(id, img.width, img.height, &to_rgba(img));
            self.source_img = Some((id, key));
            return id;
        }
        let id = r.create_image(img.width, img.height, &to_rgba(img));
        self.source_img = Some((id, key));
        id
    }

    pub fn apply_custom_ramp(&mut self) -> Result<()> {
        let s: String = self.custom_ramp.chars().filter(|c| !c.is_control()).collect();
        if s.chars().count() < 2 {
            return Err(anyhow!("la rampa necesita al menos 2 caracteres"));
        }
        let f = MonoFont::from_bytes(export::MONO_TTF, 48.0).context("fuente")?;
        let r = calibrate(&s, |c| f.coverage(c)).as_string();
        self.change(|a| a.doc.ramp = r);
        Ok(())
    }
}

/// Celdas de una línea entre dos puntos (Bresenham), para trazos continuos.
pub fn line_cells(a: (u32, u32), b: (u32, u32)) -> Vec<(u32, u32)> {
    let (mut x0, mut y0) = (a.0 as i64, a.1 as i64);
    let (x1, y1) = (b.0 as i64, b.1 as i64);
    let dx = (x1 - x0).abs();
    let dy = -(y1 - y0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;
    let mut out = Vec::new();
    loop {
        out.push((x0 as u32, y0 as u32));
        if x0 == x1 && y0 == y1 {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x0 += sx;
        }
        if e2 <= dx {
            err += dx;
            y0 += sy;
        }
    }
    out
}

pub fn to_rgba(img: &RgbImage) -> Vec<u8> {
    let mut v = Vec::with_capacity(img.data.len() * 4);
    for p in &img.data {
        v.extend_from_slice(&[p.r, p.g, p.b, 255]);
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> App {
        App::new(&Fonts::load(), Settings::default())
    }

    #[test]
    fn line_cells_are_continuous() {
        let l = line_cells((0, 0), (5, 2));
        assert_eq!(l.first(), Some(&(0, 0)));
        assert_eq!(l.last(), Some(&(5, 2)));
        assert!(l.windows(2).all(|w| (w[0].0 as i64 - w[1].0 as i64).abs() <= 1 && (w[0].1 as i64 - w[1].1 as i64).abs() <= 1));
    }

    #[test]
    fn brush_stroke_is_one_undo_step() {
        let mut a = app();
        a.tool = Tool::Brush;
        a.begin_gesture();
        a.apply_tool(1, 1, true);
        a.apply_tool(6, 1, false);
        a.end_gesture();
        let id = a.doc.layer_id(LayerTag::Drawing).unwrap();
        assert_eq!(a.doc.drawing_cell(id, 4, 1).map(|c| c.ch), Some('@'));
        a.undo();
        assert_eq!(a.doc.drawing_cell(id, 4, 1), None);
        assert_eq!(a.doc.drawing_cell(id, 1, 1), None);
    }

    #[test]
    fn param_gesture_undoes_as_one_step() {
        let mut a = app();
        let cols = a.doc.cols;
        a.begin_gesture();
        a.set_cols(80);
        a.set_cols(90);
        a.end_gesture();
        assert_eq!(a.doc.cols, 90);
        a.undo();
        assert_eq!(a.doc.cols, cols);
    }

    #[test]
    fn wheel_edit_is_undoable_and_marks_dirty() {
        let mut a = app();
        let cols = a.doc.cols;
        // Un cuadro con rueda y sin botón pulsado.
        a.input_begin(false, 1.0, false);
        a.set_cols(cols + 2);
        a.input_end(false, false);
        assert!(a.dirty);
        a.undo();
        assert_eq!(a.doc.cols, cols);
    }

    #[test]
    fn painting_on_hidden_layer_is_refused() {
        let mut a = app();
        let id = a.doc.layer_id(LayerTag::Drawing).unwrap();
        a.doc.layer_mut(id).unwrap().visible = false;
        a.tool = Tool::Brush;
        a.begin_gesture();
        a.apply_tool(1, 1, true);
        a.end_gesture();
        assert_eq!(a.doc.drawing_cell(id, 1, 1), None);
        assert!(a.status_err);
    }

    #[test]
    fn new_document_asks_before_discarding_changes() {
        let mut a = app();
        a.set_cols(80);
        a.dirty = true;
        a.ask_discard = || Unsaved::Cancel;
        a.new_document();
        assert_eq!(a.doc.cols, 80, "cancelar conserva el documento");
        a.ask_discard = || Unsaved::Discard;
        a.new_document();
        assert_ne!(a.doc.cols, 80);
        assert!(!a.dirty);
    }

    #[test]
    fn presets_are_calibrated_and_detected() {
        let mut a = app();
        assert_eq!(a.preset_index(), Some(0));
        a.pick_preset(3);
        assert_eq!(a.preset_index(), Some(3));
        assert!(a.ramps.iter().all(|r| r.starts_with(' ')));
    }

    #[test]
    fn open_corrupt_project_keeps_current_document() {
        let mut a = app();
        let dir = std::env::temp_dir().join(format!("imago-app-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("roto.imago");
        std::fs::write(&p, "{ roto").unwrap();
        let cols = a.doc.cols;
        a.open_path(&p);
        assert!(a.status_err);
        assert_eq!(a.doc.cols, cols);
    }

    #[test]
    fn import_image_sets_aspect_and_hides_generator() {
        let mut a = app();
        let dir = std::env::temp_dir().join(format!("imago-app-img-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("a.png");
        image::RgbImage::from_pixel(200, 100, image::Rgb([200, 100, 50])).save(&p).unwrap();
        a.open_path(&p);
        assert!(!a.status_err, "{}", a.status);
        assert!((a.doc.aspect - 2.0).abs() < 1e-6);
        let g = a.doc.layer_index(LayerTag::Generative).unwrap();
        assert!(!a.doc.layers[g].visible);
        a.undo();
        assert!(a.doc.media.frames.is_empty());
    }

    #[test]
    fn playback_wraps_frames() {
        let mut a = app();
        a.set_frame(-1);
        assert_eq!(a.frame, a.doc.timeline.frames - 1);
        a.set_frame(a.doc.timeline.frames as i64);
        assert_eq!(a.frame, 0);
    }
}
