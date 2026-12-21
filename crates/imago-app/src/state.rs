//! Estado de la aplicación y sus acciones (independiente de la ventana).
use crate::export;
use crate::settings::Settings;
use anyhow::{anyhow, Context, Result};
use imago_core::{calibrate, preset, RgbImage};
use imago_doc::{
    clear_region, composite, copy_region, fill_color, flood_fill, load, paint_cells, paint_color, paste_region, save, type_text, Command,
    DocKind, Document, DrawCell, Ease, Frame, History, LayerKind, LayerTag, Media, Param, Region, RenderCache, SelRect,
};
use imago_io::{load_clip, MonoFont};
use imago_render::{FontId, Fonts, ImageId, Renderer};
use imago_ui::UiState;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    /// Mover el lienzo.
    Select,
    Brush,
    Eraser,
    Fill,
    Text,
    Picker,
    /// Pintar color sobre el resultado.
    Paint,
    /// Selección rectangular.
    Marquee,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportFmt {
    Png,
    Txt,
    Ansi,
    Mp4,
    /// Secuencia PNG.
    Seq,
}

impl ExportFmt {
    /// Formatos que ofrece cada editor.
    pub fn for_kind(kind: DocKind) -> &'static [(ExportFmt, &'static str)] {
        match kind {
            DocKind::Image => &[(ExportFmt::Png, "PNG"), (ExportFmt::Txt, "TXT"), (ExportFmt::Ansi, "ANSI")],
            DocKind::Video => &[(ExportFmt::Mp4, "MP4"), (ExportFmt::Seq, "PNG ×N"), (ExportFmt::Png, "PNG")],
        }
    }
}

/// Opciones del diálogo «Nuevo».
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NewDoc {
    pub kind: DocKind,
    /// Proporción ancho/alto del lienzo.
    pub aspect: f32,
    pub cols: u32,
    /// Empezar con la plantilla generativa (planeta).
    pub template: bool,
}

/// Lado máximo y cuadros máximos de los medios importados.
/// Lado mayor de una imagen importada.
pub const MEDIA_SIDE: u32 = 640;
/// Lado mayor de cada cuadro de video importado: sobra para 240 columnas de ASCII y deja
/// caber 30 s a 30 fps en unos 200 MB.
pub const VIDEO_SIDE: u32 = 360;
/// Cuadros como máximo en la línea de tiempo.
pub const MAX_TIMELINE_FRAMES: u32 = 3600;

/// Cuadros como máximo que se importan de un video según los ajustes.
pub fn media_frames(s: &Settings) -> usize {
    (s.import_fps.max(1) * s.import_seconds.max(1)).clamp(1, MAX_TIMELINE_FRAMES) as usize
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
    pub active: u64,
    pub frame: u32,
    pub playing: bool,
    play_clock: Option<Instant>,
    play_accum: f64,
    pub zoom: f32,
    pub pan: (f32, f32),
    pub brush: DrawCell,
    /// Lado del pincel en celdas (1–9).
    pub brush_size: u32,
    /// Color de la herramienta Pintar color.
    pub paint_color: [u8; 3],
    pub selection: Option<SelRect>,
    /// Esquina donde empezó el arrastre de selección.
    pub sel_anchor: Option<(u32, u32)>,
    pub clipboard: Option<Region>,
    /// Diálogo «Nuevo» abierto, con sus opciones.
    pub new_dialog: Option<NewDoc>,
    pub shortcuts_open: bool,
    pub shortcuts_scroll: f32,
    /// Desplazamiento de la lista de temas en Ajustes.
    pub theme_scroll: f32,
    /// Desplazamiento de los parámetros del inspector cuando no caben.
    pub params_scroll: f32,
    /// Centro del menú radial de caracteres mientras se mantiene C.
    pub radial: Option<(f32, f32)>,
    /// Paso del tutorial (None = cerrado).
    pub tutorial: Option<usize>,
    /// Zonas de la interfaz del último cuadro (para el tutorial).
    pub zones: Vec<(&'static str, imago_render::Rect)>,
    /// Texto del campo hexadecimal del selector de color.
    pub hex_buf: String,
    /// Atlas de miniaturas de la línea de tiempo: (imagen, ancho, alto, cuántas).
    pub thumbs: Option<(ImageId, u32, u32, usize)>,
    pub thumb_at: Option<Instant>,
    pub thumb_cache: RenderCache,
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
    /// Pantalla de carga animada (None = ya terminó).
    pub intro: Option<crate::brand::Intro>,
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
        let mut doc = Document::new_blank(DocKind::Image, settings.default_cols, 4.0 / 3.0, cell_aspect, false);
        doc.ramp = ramps[0].clone();
        let active = doc.layer_id(LayerTag::Drawing).unwrap_or(0);
        let tutorial = (!settings.tutorial_done).then_some(0);
        App {
            settings,
            doc,
            history: History::default(),
            cache: RenderCache::default(),
            path: None,
            dirty: false,
            ui: UiState::default(),
            tool: Tool::Brush,
            active,
            frame: 0,
            playing: false,
            play_clock: None,
            play_accum: 0.0,
            zoom: 1.0,
            pan: (0.0, 0.0),
            brush: DrawCell { ch: '@', fg: [0xF5, 0xF4, 0xED] },
            brush_size: 1,
            paint_color: [0xFF, 0x5E, 0x3A],
            selection: None,
            sel_anchor: None,
            clipboard: None,
            new_dialog: None,
            shortcuts_open: false,
            shortcuts_scroll: 0.0,
            theme_scroll: 0.0,
            params_scroll: 0.0,
            radial: None,
            tutorial,
            zones: Vec::new(),
            hex_buf: String::new(),
            thumbs: None,
            thumb_at: None,
            thumb_cache: RenderCache::default(),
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
            intro: None,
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
            self.advance(steps as u32);
        }
    }

    /// Olvida lo renderizado (al cambiar de documento o de fuente), también las miniaturas.
    pub fn reset_caches(&mut self) {
        self.cache = RenderCache::default();
        self.thumb_cache = RenderCache::default();
        self.thumb_at = None;
    }

    /// Un cuadro adelante o atrás, en bucle dentro del recorte.
    pub fn step_frame(&mut self, d: i64) {
        let (s, e) = self.doc.timeline.range();
        let len = (e - s) as i64;
        let f = self.frame.clamp(s, e - 1) as i64 - s as i64;
        self.frame = s + (f + d).rem_euclid(len) as u32;
    }

    /// Avanza `n` fotogramas en bucle dentro del recorte.
    pub fn advance(&mut self, n: u32) {
        let (s, e) = self.doc.timeline.range();
        let len = (e - s) as u64;
        let f = self.frame.clamp(s, e - 1) - s;
        self.frame = s + ((f as u64 + n as u64) % len) as u32;
    }

    pub fn set_frame(&mut self, f: i64) {
        let n = self.doc.timeline.frames.max(1) as i64;
        self.frame = f.rem_euclid(n) as u32;
    }

    /// Duración del video en segundos.
    pub fn seconds(&self) -> f32 {
        self.doc.timeline.frames.max(1) as f32 / self.doc.timeline.fps.max(1) as f32
    }

    /// Cambia los cuadros por segundo conservando la duración: recorte, claves y cabezal se reescalan
    /// (un paso de deshacer). La fuente sigue sonando a su ritmo real.
    pub fn set_fps(&mut self, fps: u32) {
        let fps = fps.clamp(1, 60);
        let old = self.doc.timeline.fps.max(1);
        if fps == old {
            return;
        }
        let k = fps as f64 / old as f64;
        let scale = move |f: u32| (f as f64 * k).round() as u32;
        let frames = scale(self.doc.timeline.frames.max(1)).clamp(1, MAX_TIMELINE_FRAMES);
        let at = scale(self.frame);
        self.change(|a| {
            let t = &mut a.doc.timeline;
            t.fps = fps;
            t.frames = frames;
            t.start = scale(t.start).min(frames - 1);
            t.end = if t.end == 0 { 0 } else { scale(t.end).min(frames) };
            if t.end != 0 && t.end <= t.start {
                t.end = (t.start + 1).min(frames);
            }
            for tr in &mut t.tracks {
                for key in &mut tr.keys {
                    key.frame = scale(key.frame).min(frames - 1);
                }
                tr.keys.dedup_by_key(|key| key.frame);
            }
        });
        self.set_frame(at as i64);
        self.reset_caches();
        self.ok(format!("{fps} fps · {:.1} s", self.seconds()));
    }

    /// Cambia la duración en segundos (un paso de deshacer); el recorte se ajusta si queda fuera.
    pub fn set_seconds(&mut self, secs: f32) {
        let fps = self.doc.timeline.fps.max(1);
        let secs = if secs.is_finite() { secs.max(0.0) } else { 0.0 };
        let frames = ((secs * fps as f32).round() as u32).clamp(1, MAX_TIMELINE_FRAMES);
        if frames == self.doc.timeline.frames {
            return;
        }
        self.change(|a| {
            let t = &mut a.doc.timeline;
            t.frames = frames;
            t.start = t.start.min(frames - 1);
            if t.end > frames || (t.end != 0 && t.end <= t.start) {
                t.end = if t.start == 0 { 0 } else { frames };
            }
            if t.end == frames && t.start == 0 {
                t.end = 0;
            }
        });
        let f = self.frame.min(frames - 1);
        self.set_frame(f as i64);
        self.reset_caches();
        self.ok(format!("duración {:.1} s · {frames} cuadros", self.seconds()));
    }

    /// Cambia el recorte [entrada, salida) del video (un paso de deshacer). `Some(0), Some(0)` lo quita.
    pub fn set_trim(&mut self, start: Option<u32>, end: Option<u32>) {
        let n = self.doc.timeline.frames.max(1);
        let (s0, e0) = self.doc.timeline.range();
        let (mut s, mut e) = (start.unwrap_or(s0).min(n - 1), end.unwrap_or(e0).min(n));
        if start == Some(0) && end == Some(0) {
            s = 0;
            e = 0;
        } else if e <= s {
            // Entrada después de la salida (o al revés): la otra punta se mueve.
            if start.is_some() {
                e = n;
            } else {
                s = 0;
            }
        }
        let e = if e >= n && s == 0 { 0 } else { e };
        self.change(|a| {
            a.doc.timeline.start = s;
            a.doc.timeline.end = e;
        });
        let (rs, re) = self.doc.timeline.range();
        self.frame = self.frame.clamp(rs, re - 1);
        self.ok(format!("recorte: cuadros {rs}–{}", re - 1));
    }

    pub fn animating(&self) -> bool {
        (self.playing && self.doc.kind == DocKind::Video) || self.intro.is_some()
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
                // La instantánea ya incluye el trazo del gesto: un solo paso de deshacer.
                self.history.push(Command::Replace { before: Box::new(before), after: Box::new(self.doc.clone()) });
                self.dirty = true;
                self.stroke = None;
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

    // ---------- capas ----------

    pub fn select_layer(&mut self, id: u64) {
        self.active = id;
        let tag = self.doc.layer(id).map(|l| l.kind.tag());
        // Elegir una capa propone la herramienta que la edita.
        match tag {
            Some(LayerTag::Drawing) if matches!(self.tool, Tool::Select | Tool::Paint) => self.tool = Tool::Brush,
            Some(LayerTag::Paint) if !matches!(self.tool, Tool::Paint | Tool::Fill | Tool::Picker) => self.tool = Tool::Paint,
            _ => {}
        }
    }

    pub fn active_tag(&self) -> Option<LayerTag> {
        self.doc.layer(self.active).map(|l| l.kind.tag())
    }

    /// Capa del tipo `tag` donde actuar: la activa si es de ese tipo, si no la de más arriba.
    /// Si está oculta o con opacidad 0 no se edita (se avisa en la barra de estado).
    fn editable_layer(&mut self, tag: LayerTag) -> Option<u64> {
        let id = if self.active_tag() == Some(tag) {
            self.active
        } else {
            let id = self.doc.layers.iter().rev().find(|l| l.kind.tag() == tag)?.id;
            self.active = id;
            id
        };
        let l = self.doc.layer(id)?;
        if !l.visible || l.opacity <= 0.0 {
            let name = l.name.clone();
            self.err(format!("«{name}» está oculta — muéstrala con ◉ para editarla"));
            return None;
        }
        Some(id)
    }

    /// Capa de dibujo donde pintar caracteres.
    pub fn drawing_layer(&mut self) -> Option<u64> {
        if self.doc.layer_id(LayerTag::Drawing).is_none() {
            self.err("no hay capa de dibujo — añádela con + en Capas");
            return None;
        }
        self.editable_layer(LayerTag::Drawing)
    }

    /// Capa de pintura de color; se crea si no existe (dentro de un gesto, el mismo deshacer la quita).
    pub fn paint_layer(&mut self) -> Option<u64> {
        if self.doc.layer_id(LayerTag::Paint).is_none() {
            let (c, r) = (self.doc.cols, self.doc.rows);
            if self.press_snapshot.is_none() {
                self.begin_gesture();
            }
            let id = self.doc.add_layer("Pintura de color", LayerKind::new_paint(c, r));
            self.active = id;
            self.edited = true;
            return Some(id);
        }
        self.editable_layer(LayerTag::Paint)
    }

    /// Añade una capa del tipo indicado (Dibujo, Pintura de color o Generativo) arriba de todo.
    pub fn add_layer(&mut self, tag: LayerTag) {
        let (c, r) = (self.doc.cols, self.doc.rows);
        let count = self.doc.layers.iter().filter(|l| l.kind.tag() == tag).count();
        let (name, kind) = match tag {
            LayerTag::Drawing => (if count == 0 { "Dibujo a mano".to_string() } else { format!("Dibujo {}", count + 1) }, LayerKind::new_drawing(c, r)),
            LayerTag::Paint => (if count == 0 { "Pintura de color".to_string() } else { format!("Pintura {}", count + 1) }, LayerKind::new_paint(c, r)),
            LayerTag::Generative => ("Generativo · planeta".to_string(), LayerKind::Generative { planet: imago_gen::PlanetParams::default() }),
            _ => return,
        };
        self.change(|a| {
            let id = a.doc.add_layer(&name, kind);
            a.active = id;
        });
        let id = self.active;
        self.select_layer(id);
        self.ok(format!("capa añadida: {name}"));
    }

    /// Se pueden borrar las capas de dibujo (si queda otra), de pintura y generativas.
    pub fn can_delete(&self, id: u64) -> bool {
        match self.doc.layer(id).map(|l| l.kind.tag()) {
            Some(LayerTag::Paint | LayerTag::Generative) => true,
            Some(LayerTag::Drawing) => self.doc.layers.iter().filter(|l| l.kind.tag() == LayerTag::Drawing).count() > 1,
            _ => false,
        }
    }

    pub fn delete_layer(&mut self, id: u64) {
        let Some(i) = self.doc.index_of(id) else { return };
        if !self.can_delete(id) {
            self.err("esta capa no se puede eliminar (el fondo, la fuente, la conversión y el último dibujo son fijos)");
            return;
        }
        let name = self.doc.layers[i].name.clone();
        self.change(|a| {
            a.doc.layers.remove(i);
        });
        self.fix_active();
        self.ok(format!("capa eliminada: {name} (Ctrl+Z la recupera)"));
    }

    pub fn delete_active_layer(&mut self) {
        self.delete_layer(self.active);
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

    // ---------- selección y portapapeles ----------

    fn push_cmd(&mut self, cmd: Command) {
        if !cmd.is_empty() {
            self.history.push(cmd);
            self.dirty = true;
        }
    }

    pub fn select_all(&mut self) {
        self.selection = Some(SelRect { x: 0, y: 0, w: self.doc.cols, h: self.doc.rows });
        self.tool = Tool::Marquee;
    }

    pub fn deselect(&mut self) {
        self.selection = None;
        self.sel_anchor = None;
    }

    pub fn copy(&mut self) -> bool {
        let Some(sel) = self.selection else {
            self.err("no hay selección — usa la herramienta Selección (M)");
            return false;
        };
        let Some(id) = self.drawing_layer() else { return false };
        self.clipboard = Some(copy_region(&self.doc, id, sel));
        self.ok(format!("copiado {}×{}", sel.w, sel.h));
        true
    }

    pub fn cut(&mut self) {
        if !self.copy() {
            return;
        }
        let (Some(sel), Some(id)) = (self.selection, self.drawing_layer()) else { return };
        let cmd = clear_region(&mut self.doc, id, sel);
        self.push_cmd(cmd);
        self.ok("cortado");
    }

    /// Pega en la celda bajo el cursor (o en la esquina de la selección) y selecciona lo pegado.
    pub fn paste(&mut self) {
        let Some(r) = self.clipboard.clone() else {
            self.err("el portapapeles está vacío");
            return;
        };
        let Some(id) = self.drawing_layer() else { return };
        let (x, y) = self.hover_cell.or(self.selection.map(|s| (s.x, s.y))).unwrap_or((0, 0));
        let cmd = paste_region(&mut self.doc, id, &r, x, y);
        self.push_cmd(cmd);
        self.selection = Some(SelRect { x, y, w: r.w, h: r.h });
        self.tool = Tool::Marquee;
        self.ok("pegado");
    }

    pub fn delete_selection(&mut self) {
        let Some(sel) = self.selection else { return };
        let Some(id) = self.drawing_layer() else { return };
        let cmd = clear_region(&mut self.doc, id, sel);
        self.push_cmd(cmd);
    }

    /// Mueve el contenido seleccionado `(dx, dy)` celdas (un paso de deshacer).
    pub fn nudge_selection(&mut self, dx: i32, dy: i32) {
        let Some(sel) = self.selection else { return };
        let Some(id) = self.drawing_layer() else { return };
        // La selección entera se queda dentro del lienzo: moverla nunca borra contenido.
        let nx = (sel.x as i64 + dx as i64).clamp(0, self.doc.cols.saturating_sub(sel.w) as i64) as u32;
        let ny = (sel.y as i64 + dy as i64).clamp(0, self.doc.rows.saturating_sub(sel.h) as i64) as u32;
        if (nx, ny) == (sel.x, sel.y) {
            return;
        }
        let r = copy_region(&self.doc, id, sel);
        let mut cmd = clear_region(&mut self.doc, id, sel);
        let _ = cmd.merge(paste_region(&mut self.doc, id, &r, nx, ny));
        self.push_cmd(cmd);
        self.selection = Some(SelRect { x: nx, y: ny, ..sel });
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
                let cells = self.stroke_cells(x, y, first);
                let cmd = paint_cells(&mut self.doc, id, &cells, value);
                match &mut self.stroke {
                    Some(s) => {
                        let _ = s.merge(cmd);
                    }
                    None => self.stroke = Some(cmd),
                }
                self.last_cell = Some((x, y));
            }
            Tool::Paint => {
                let Some(id) = self.paint_layer() else { return };
                let cells = self.stroke_cells(x, y, first);
                let cmd = paint_color(&mut self.doc, id, &cells, Some(self.paint_color));
                match &mut self.stroke {
                    Some(s) => {
                        let _ = s.merge(cmd);
                    }
                    None => self.stroke = Some(cmd),
                }
                self.last_cell = Some((x, y));
            }
            Tool::Fill if first => {
                let grid = composite(&self.doc, self.frame, self.cell_aspect, &mut self.cache).grid;
                if self.active_tag() == Some(LayerTag::Paint) {
                    let Some(id) = self.paint_layer() else { return };
                    let cmd = fill_color(&mut self.doc, &grid, id, x, y, self.paint_color, 28);
                    self.push_cmd(cmd);
                } else {
                    let Some(id) = self.drawing_layer() else { return };
                    let cmd = flood_fill(&mut self.doc, &grid, id, x, y, self.brush);
                    self.push_cmd(cmd);
                }
            }
            Tool::Marquee => {
                if first {
                    self.sel_anchor = Some((x, y));
                }
                if let Some(a) = self.sel_anchor {
                    self.selection = Some(SelRect::from_corners(a, (x, y)));
                }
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
                            self.paint_color = [c.fg.r, c.fg.g, c.fg.b];
                            self.ok(format!("pincel: «{}» #{:02X}{:02X}{:02X}", c.ch, c.fg.r, c.fg.g, c.fg.b));
                            self.tool = if self.active_tag() == Some(LayerTag::Paint) { Tool::Paint } else { Tool::Brush };
                        }
                    }
                }
            }
            _ => {}
        }
    }

    /// Celdas de un trazo: la línea desde la celda anterior, engrosada al tamaño del pincel.
    fn stroke_cells(&self, x: u32, y: u32, first: bool) -> Vec<(u32, u32)> {
        let line = match self.last_cell.filter(|_| !first) {
            Some(p) => line_cells(p, (x, y)),
            None => vec![(x, y)],
        };
        let n = self.brush_size.clamp(1, 9) as i64;
        if n == 1 {
            return line;
        }
        let lo = -(n - 1) / 2;
        let mut out = Vec::new();
        for (cx, cy) in line {
            for dy in lo..lo + n {
                for dx in lo..lo + n {
                    let (px, py) = (cx as i64 + dx, cy as i64 + dy);
                    if px >= 0 && py >= 0 {
                        out.push((px as u32, py as u32));
                    }
                }
            }
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    pub fn set_brush_size(&mut self, n: i32) {
        self.brush_size = (self.brush_size as i32 + n).clamp(1, 9) as u32;
        self.ok(format!("pincel {0}×{0}", self.brush_size));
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

    /// Abre el diálogo «Nuevo».
    pub fn new_document(&mut self) {
        let kind = self.doc.kind;
        self.new_dialog = Some(NewDoc { kind, aspect: 4.0 / 3.0, cols: self.settings.default_cols, template: false });
    }

    /// Crea el documento descrito por `spec` (pregunta antes si hay cambios sin guardar).
    pub fn new_from(&mut self, spec: NewDoc) {
        if !self.may_discard() {
            return;
        }
        let mut doc = Document::new_blank(spec.kind, spec.cols, spec.aspect, self.cell_aspect, spec.template);
        doc.ramp = self.ramps[0].clone();
        self.doc = doc;
        self.history.clear();
        self.reset_caches();
        self.path = None;
        self.dirty = false;
        self.frame = 0;
        self.playing = false;
        self.zoom = 1.0;
        self.pan = (0.0, 0.0);
        self.deselect();
        self.new_dialog = None;
        let top = if spec.template { LayerTag::Generative } else { LayerTag::Drawing };
        self.active = self.doc.layer_id(top).unwrap_or(0);
        self.export_fmt = ExportFmt::for_kind(spec.kind)[0].0;
        self.tool = Tool::Brush;
        self.ok(match spec.kind {
            DocKind::Image => "imagen nueva — importa una foto (Ctrl+I) o dibuja",
            DocKind::Video => "video nuevo — importa un clip o GIF (Ctrl+I) o usa la plantilla",
        });
    }

    /// Abre un proyecto, una imagen o un video según la extensión.
    pub fn open_path(&mut self, p: &Path) {
        let ext = p.extension().and_then(|e| e.to_str()).map(|e| e.to_ascii_lowercase()).unwrap_or_default();
        let r = if ext == "imago" {
            if !self.may_discard() {
                return;
            }
            self.open_project(p)
        } else {
            self.import_media(p)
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
            if !s.exists() {
                note = format!(" · no se encontró la fuente {}", s.display());
            } else {
                match self.read_media(&s, doc.kind) {
                    Ok((m, _)) => doc.media = m,
                    Err(e) => note = format!(" · no se pudo leer la fuente: {e:#}"),
                }
            }
        }
        self.doc = doc;
        self.history.clear();
        self.path = Some(p.to_path_buf());
        self.dirty = false;
        self.frame = 0;
        self.fix_active();
        self.reset_caches();
        self.playing = false;
        self.deselect();
        self.export_fmt = ExportFmt::for_kind(self.doc.kind)[0].0;
        self.select_layer(self.doc.layer_id(LayerTag::Ascii).unwrap_or(self.active));
        self.ok(format!("abierto {}{note}", p.display()));
        Ok(())
    }

    /// Lee una imagen, un GIF o un video. En un documento de imagen solo se usa el primer cuadro.
    /// Devuelve también si el video se cortó por el límite de importación.
    fn read_media(&self, p: &Path, kind: DocKind) -> Result<(Media, bool)> {
        let ff = self.settings.ffmpeg();
        let (frames, side) = if kind == DocKind::Image { (1, MEDIA_SIDE) } else { (media_frames(&self.settings), VIDEO_SIDE) };
        let clip = load_clip(p, ff.as_deref(), self.doc.timeline.fps, side, frames, self.settings.import_fps as f32)?;
        let fps = if clip.frames.len() > 1 { clip.fps } else { 0.0 };
        let cut = clip.truncated && kind == DocKind::Video;
        Ok((Media { frames: clip.frames.into_iter().map(Arc::new).collect(), fps }, cut))
    }

    /// Importa una imagen, GIF o video como fuente del documento actual (un paso de deshacer).
    pub fn import_media(&mut self, p: &Path) -> Result<()> {
        let kind = self.doc.kind;
        let (media, cut) = self.read_media(p, kind)?;
        let (w, h) = media.frames.first().map(|i| (i.width, i.height)).unwrap_or((1, 1));
        let n = media.frames.len() as u32;
        let fps = media.fps;
        let path = p.to_string_lossy().into_owned();
        self.change(|a| {
            a.doc.media = media;
            a.doc.aspect = w as f32 / h.max(1) as f32;
            let cols = a.doc.cols;
            a.doc.set_cols(cols, a.cell_aspect);
            let (src, ascii) = a.doc.ensure_source_layers();
            if let Some(l) = a.doc.layer_mut(src) {
                l.kind = LayerKind::Source { path: Some(path.clone()) };
            }
            if let Some(l) = a.doc.layer_mut(ascii) {
                l.visible = true;
            }
            for l in &mut a.doc.layers {
                if matches!(l.kind, LayerKind::Generative { .. }) {
                    l.visible = false;
                }
            }
            if n > 1 {
                // La línea de tiempo usa el ritmo de la fuente: cada cuadro importado ocupa uno.
                a.doc.timeline.fps = (fps.round() as u32).clamp(1, 60);
                a.doc.timeline.frames = n.min(MAX_TIMELINE_FRAMES);
                a.doc.timeline.start = 0;
                a.doc.timeline.end = 0;
            }
            a.active = ascii;
        });
        self.frame = 0;
        self.reset_caches();
        let what = if n > 1 { format!("{n} cuadros a {} fps ({:.1} s)", self.doc.timeline.fps, self.seconds()) } else { format!("{w}×{h}") };
        let note = if kind == DocKind::Image && export::is_video(p) {
            " · primer cuadro (crea un video para usar todos)".to_string()
        } else if cut {
            format!(" · el video es más largo: se usaron los primeros {} s (súbelo en Ajustes › Video)", self.settings.import_seconds)
        } else {
            String::new()
        };
        self.ok(format!("importado {what} → {}×{} celdas{note}", self.doc.cols, self.doc.rows));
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
            .add_filter("Todo lo compatible", &["imago", "png", "jpg", "jpeg", "webp", "gif", "mp4", "mov", "m4v", "webm", "mkv"])
            .add_filter("Proyecto IMAGO", &["imago"]);
        if let Some(dir) = self.dialog_dir() {
            d = d.set_directory(dir);
        }
        if let Some(p) = d.pick_file() {
            self.open_path(&p);
        }
    }

    /// Importar según el editor: imágenes (y el primer cuadro de un GIF/video) o clips.
    pub fn dlg_import(&mut self) {
        let video = self.doc.kind == DocKind::Video;
        let mut d = rfd::FileDialog::new().set_title(if video { "Importar video o GIF" } else { "Importar imagen" });
        d = if video {
            d.add_filter("Video y GIF", &["mp4", "mov", "m4v", "gif", "webm", "mkv", "avi", "png", "jpg", "jpeg", "webp"])
        } else {
            d.add_filter("Imagen", &["png", "jpg", "jpeg", "webp", "gif"])
        };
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
        if fmt == ExportFmt::Seq {
            self.export_sequence_dialog();
            return;
        }
        let (name, ext, label) = match fmt {
            ExportFmt::Png => ("PNG", "png", "Imagen PNG"),
            ExportFmt::Txt => ("TXT", "txt", "Texto"),
            ExportFmt::Ansi => ("ANSI", "ans", "Texto ANSI"),
            _ => ("MP4", "mp4", "Video MP4"),
        };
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
            _ => export::export_mp4(&p, &self.doc, self.cell_aspect, px).map(|n| format!("video exportado: {n} cuadros")),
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
pub mod tests_support {
    use super::*;

    /// App de prueba: nunca abre el diálogo del sistema «¿Descartar cambios?» (bloquearía la prueba).
    pub fn app() -> App {
        let mut a = App::new(&Fonts::load(), Settings::default());
        a.ask_discard = || Unsaved::Discard;
        a
    }
}

#[cfg(test)]
mod tests {
    use super::tests_support::app;
    use super::*;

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
        let spec = NewDoc { kind: DocKind::Image, aspect: 1.2, cols: 120, template: false };
        a.new_from(spec);
        assert_eq!(a.doc.cols, 80, "cancelar conserva el documento");
        a.ask_discard = || Unsaved::Discard;
        a.new_from(spec);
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

    fn tmpdir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("imago-app-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn write_gif(p: &Path, n: usize) {
        use image::codecs::gif::GifEncoder;
        let mut enc = GifEncoder::new(std::fs::File::create(p).unwrap());
        for i in 0..n {
            let img = image::RgbaImage::from_pixel(40, 20, image::Rgba([200, (i * 60) as u8, 40, 255]));
            enc.encode_frame(image::Frame::from_parts(img, 0, 0, image::Delay::from_numer_denom_ms(100, 1))).unwrap();
        }
    }

    #[test]
    fn import_image_adds_source_layers_and_sets_aspect() {
        let mut a = app();
        let p = tmpdir("img").join("a.png");
        image::RgbImage::from_pixel(200, 100, image::Rgb([200, 100, 50])).save(&p).unwrap();
        a.open_path(&p);
        assert!(!a.status_err, "{}", a.status);
        assert!((a.doc.aspect - 2.0).abs() < 1e-6);
        assert!(a.doc.layer_id(LayerTag::Ascii).is_some());
        assert_eq!(a.active, a.doc.layer_id(LayerTag::Ascii).unwrap());
        a.undo();
        assert!(a.doc.media.frames.is_empty());
    }

    #[test]
    fn startup_document_is_blank_image() {
        let mut a = app();
        assert_eq!(a.doc.kind, DocKind::Image);
        assert!(a.doc.layer_id(LayerTag::Generative).is_none());
        assert!(a.compose().grid.cells.iter().all(|c| c.ch == ' '));
        assert!(!a.playing);
    }

    #[test]
    fn new_video_from_spec() {
        let mut a = app();
        a.new_from(NewDoc { kind: DocKind::Video, aspect: 16.0 / 9.0, cols: 100, template: true });
        assert_eq!(a.doc.kind, DocKind::Video);
        assert_eq!(a.doc.cols, 100);
        assert!(a.doc.layer_id(LayerTag::Generative).is_some());
        assert_eq!(a.active, a.doc.layer_id(LayerTag::Generative).unwrap());
    }

    #[test]
    fn paint_tool_creates_paint_layer() {
        let mut a = app();
        let d = a.doc.layer_id(LayerTag::Drawing).unwrap();
        paint_cells(&mut a.doc, d, &[(2, 2)], Some(DrawCell { ch: '#', fg: [255, 255, 255] }));
        a.tool = Tool::Paint;
        a.paint_color = [255, 0, 0];
        a.begin_gesture();
        a.apply_tool(2, 2, true);
        a.end_gesture();
        assert!(a.doc.layer_id(LayerTag::Paint).is_some());
        assert_eq!(a.compose().grid.get(2, 2).fg, imago_core::Rgb::new(255, 0, 0));
        a.undo();
        assert!(a.doc.layer_id(LayerTag::Paint).is_none(), "un solo deshacer quita capa y pintura");
    }

    #[test]
    fn brush_size_paints_square() {
        let mut a = app();
        a.tool = Tool::Brush;
        a.brush_size = 3;
        a.begin_gesture();
        a.apply_tool(5, 5, true);
        a.end_gesture();
        let id = a.doc.layer_id(LayerTag::Drawing).unwrap();
        for (x, y) in [(4, 4), (6, 6), (5, 4)] {
            assert!(a.doc.drawing_cell(id, x, y).is_some(), "({x},{y})");
        }
        assert!(a.doc.drawing_cell(id, 7, 5).is_none());
    }

    #[test]
    fn cut_paste_moves_cells() {
        let mut a = app();
        let id = a.doc.layer_id(LayerTag::Drawing).unwrap();
        paint_cells(&mut a.doc, id, &[(1, 1)], Some(DrawCell { ch: 'Z', fg: [9, 9, 9] }));
        a.selection = Some(SelRect { x: 1, y: 1, w: 1, h: 1 });
        a.cut();
        assert!(a.doc.drawing_cell(id, 1, 1).is_none());
        a.hover_cell = Some((4, 2));
        a.paste();
        assert_eq!(a.doc.drawing_cell(id, 4, 2).map(|c| c.ch), Some('Z'));
        assert_eq!(a.selection, Some(SelRect { x: 4, y: 2, w: 1, h: 1 }));
        a.nudge_selection(1, 0);
        assert_eq!(a.doc.drawing_cell(id, 5, 2).map(|c| c.ch), Some('Z'));
        assert!(a.doc.drawing_cell(id, 4, 2).is_none());
        a.undo();
        assert_eq!(a.doc.drawing_cell(id, 4, 2).map(|c| c.ch), Some('Z'));
    }

    #[test]
    fn image_doc_imports_first_gif_frame() {
        let mut a = app();
        let p = tmpdir("gif").join("a.gif");
        write_gif(&p, 3);
        a.open_path(&p);
        assert!(!a.status_err, "{}", a.status);
        assert_eq!(a.doc.media.frames.len(), 1);
    }

    #[test]
    fn video_doc_imports_gif_frames_and_fps() {
        let mut a = app();
        a.new_from(NewDoc { kind: DocKind::Video, aspect: 1.0, cols: 60, template: false });
        let p = tmpdir("gifv").join("a.gif");
        write_gif(&p, 3);
        a.open_path(&p);
        assert!(!a.status_err, "{}", a.status);
        assert_eq!(a.doc.media.frames.len(), 3);
        assert_eq!((a.doc.timeline.frames, a.doc.timeline.fps), (3, 10));
    }

    #[test]
    fn export_mp4_native_without_ffmpeg() {
        let mut a = app();
        a.new_from(NewDoc { kind: DocKind::Video, aspect: 1.0, cols: 30, template: true });
        a.doc.timeline.frames = 8;
        let p = tmpdir("mp4").join("a.mp4");
        let n = export::export_mp4(&p, &a.doc, a.cell_aspect, 8).unwrap();
        assert_eq!(n, 8);
        assert_eq!(imago_io::decode_mp4(&p, 2000, 100, 60.0).unwrap().frames.len(), 8);
    }

    #[test]
    fn trim_handles_keep_order() {
        let mut a = app();
        a.new_from(NewDoc { kind: DocKind::Video, aspect: 1.0, cols: 30, template: true });
        a.set_trim(Some(30), None);
        a.set_trim(None, Some(60));
        assert_eq!(a.doc.timeline.range(), (30, 60));
        a.set_trim(Some(70), None);
        assert_eq!(a.doc.timeline.range(), (70, a.doc.timeline.frames));
        a.set_trim(Some(0), Some(0));
        assert_eq!(a.doc.timeline.range(), (0, a.doc.timeline.frames));
    }

    #[test]
    fn nudge_at_edge_keeps_content() {
        let mut a = app();
        let id = a.doc.layer_id(LayerTag::Drawing).unwrap();
        let last = a.doc.cols - 1;
        paint_cells(&mut a.doc, id, &[(last, 0)], Some(DrawCell { ch: 'Q', fg: [1, 1, 1] }));
        a.select_all();
        a.nudge_selection(1, 0);
        assert_eq!(a.doc.drawing_cell(id, last, 0).map(|c| c.ch), Some('Q'), "mover contra el borde no borra");
    }

    #[test]
    fn step_frame_wraps_inside_trim() {
        let mut a = app();
        a.new_from(NewDoc { kind: DocKind::Video, aspect: 1.0, cols: 30, template: true });
        a.set_trim(Some(10), Some(20));
        a.frame = 19;
        a.step_frame(1);
        assert_eq!(a.frame, 10);
        a.step_frame(-1);
        assert_eq!(a.frame, 19);
    }

    #[test]
    fn new_document_resets_thumbnails() {
        let mut a = app();
        a.thumb_at = Some(Instant::now());
        a.new_from(NewDoc { kind: DocKind::Video, aspect: 1.0, cols: 30, template: false });
        assert!(a.thumb_at.is_none());
    }

    #[test]
    fn playback_stays_in_trim_range() {
        let mut a = app();
        a.new_from(NewDoc { kind: DocKind::Video, aspect: 1.0, cols: 30, template: true });
        a.doc.timeline.start = 10;
        a.doc.timeline.end = 20;
        a.frame = 19;
        a.advance(3);
        assert_eq!(a.frame, 12);
    }

    #[test]
    fn playback_wraps_frames() {
        let mut a = app();
        a.set_frame(-1);
        assert_eq!(a.frame, a.doc.timeline.frames - 1);
        a.set_frame(a.doc.timeline.frames as i64);
        assert_eq!(a.frame, 0);
    }

    fn video_mp4(name: &str, n: u32, fps: u32) -> std::path::PathBuf {
        let p = tmpdir(name).join("v.mp4");
        let mut enc = imago_io::Mp4Encoder::new(&p, 64, 48, fps).unwrap();
        for i in 0..n {
            enc.push(&imago_core::RgbImage::new(64, 48, imago_core::Rgb::new((i * 20) as u8, 90, 140))).unwrap();
        }
        enc.finish().unwrap();
        p
    }

    #[test]
    fn set_fps_keeps_duration_trim_and_keys() {
        let mut a = app();
        a.new_from(NewDoc { kind: DocKind::Video, aspect: 1.0, cols: 30, template: true });
        a.doc.timeline.frames = 48;
        a.doc.timeline.fps = 24;
        a.set_trim(Some(12), Some(36));
        a.doc.timeline.set_key(Param::Gamma, 24, 1.5, imago_doc::Ease::Linear);
        a.set_frame(30);
        a.set_fps(12);
        assert_eq!((a.doc.timeline.frames, a.doc.timeline.fps), (24, 12));
        assert_eq!(a.doc.timeline.range(), (6, 18));
        assert_eq!(a.doc.timeline.track(Param::Gamma).unwrap().keys[0].frame, 12);
        assert_eq!(a.frame, 15);
        assert!((a.seconds() - 2.0).abs() < 1e-6);
        a.undo();
        assert_eq!((a.doc.timeline.frames, a.doc.timeline.fps), (48, 24));
    }

    #[test]
    fn set_seconds_resizes_and_clamps_trim() {
        let mut a = app();
        a.new_from(NewDoc { kind: DocKind::Video, aspect: 1.0, cols: 30, template: true });
        a.doc.timeline.fps = 30;
        a.doc.timeline.frames = 300;
        a.set_trim(Some(100), Some(250));
        a.set_frame(280);
        a.set_seconds(5.0);
        assert_eq!(a.doc.timeline.frames, 150);
        let (s, e) = a.doc.timeline.range();
        assert!(s < e && e <= 150, "{s}..{e}");
        assert!(a.frame < 150);
        a.set_seconds(0.0);
        assert_eq!(a.doc.timeline.frames, 1);
        a.set_seconds(10_000.0);
        assert_eq!(a.doc.timeline.frames, MAX_TIMELINE_FRAMES);
    }

    #[test]
    fn import_limit_comes_from_settings_and_warns() {
        let mut a = app();
        a.new_from(NewDoc { kind: DocKind::Video, aspect: 1.0, cols: 30, template: false });
        a.settings.import_fps = 24;
        a.settings.import_seconds = 1;
        let p = video_mp4("trunc", 40, 24);
        a.import_media(&p).unwrap();
        assert_eq!(a.doc.media.frames.len(), 24);
        assert_eq!((a.doc.timeline.frames, a.doc.timeline.fps), (24, 24));
        assert!(a.status.contains("primeros 1 s"), "{}", a.status);
    }

    #[test]
    fn import_thins_fast_video_to_import_fps() {
        let mut a = app();
        a.new_from(NewDoc { kind: DocKind::Video, aspect: 1.0, cols: 30, template: false });
        a.settings.import_fps = 15;
        let p = video_mp4("fast", 30, 30);
        a.import_media(&p).unwrap();
        assert_eq!(a.doc.media.frames.len(), 15);
        assert_eq!((a.doc.timeline.frames, a.doc.timeline.fps), (15, 15));
        assert!(!a.status.contains("primeros"), "{}", a.status);
    }

    #[test]
    fn default_import_covers_thirty_seconds() {
        let s = crate::settings::Settings::default();
        assert!(s.import_seconds >= 30 && s.import_fps >= 24);
        assert!(media_frames(&s) >= 15 * 30);
    }
}
