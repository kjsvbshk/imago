//! Atajos de teclado: una sola tabla que usan el teclado, los menús, el panel de ayuda y Ajustes.
use crate::state::{App, ExportFmt, Request, Tool};
use imago_doc::{DocKind, LayerKind, LayerTag};
use imago_render::{FontId, Rect};
use imago_ui::{
    style::{R_CARD, R_CTRL},
    Icon, Key, Mods, Ui,
};

/// Todo lo que se puede hacer desde un atajo o un menú.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    New,
    Open,
    Save,
    SaveAs,
    Import,
    Quit,
    Undo,
    Redo,
    Settings,
    Shortcuts,
    Tutorial,
    Escape,
    Cut,
    Copy,
    Paste,
    DeleteSel,
    SelectAll,
    NudgeLeft,
    NudgeRight,
    NudgeUp,
    NudgeDown,
    Tool(Tool),
    BrushSmaller,
    BrushBigger,
    ClearDrawing,
    ToggleLayer,
    LayerUp,
    LayerDown,
    AddDrawing,
    AddPaint,
    AddGen,
    DeleteLayer,
    ZoomReset,
    ToggleInvert,
    Play,
    First,
    Last,
    Prev,
    Next,
    SetIn,
    SetOut,
    ClearTrim,
    ClearKeys,
    ExportCurrent,
    Export(ExportFmt),
}

/// Combinación de teclas. Shift debe coincidir exactamente.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bind {
    pub ctrl: bool,
    pub shift: bool,
    pub key: Key,
}

const fn k(key: Key) -> Bind {
    Bind { ctrl: false, shift: false, key }
}
const fn c(ch: char) -> Bind {
    Bind { ctrl: true, shift: false, key: Key::Char(ch) }
}
const fn cs(ch: char) -> Bind {
    Bind { ctrl: true, shift: true, key: Key::Char(ch) }
}
const fn s(ch: char) -> Bind {
    Bind { ctrl: false, shift: true, key: Key::Char(ch) }
}
const fn ch(ch: char) -> Bind {
    k(Key::Char(ch))
}

/// Una fila del panel: sección, teclas tal como se muestran, qué hace y sus combinaciones.
/// Las filas sin combinaciones son gestos de ratón (también funcionan, solo que no son teclas).
pub struct Row {
    pub section: &'static str,
    pub keys: &'static str,
    pub desc: &'static str,
    pub binds: &'static [(Bind, Action)],
    /// Solo tiene efecto en el editor de video.
    pub video: bool,
}

const fn row(section: &'static str, keys: &'static str, desc: &'static str, binds: &'static [(Bind, Action)]) -> Row {
    Row { section, keys, desc, binds, video: false }
}
const fn vrow(section: &'static str, keys: &'static str, desc: &'static str, binds: &'static [(Bind, Action)]) -> Row {
    Row { section, keys, desc, binds, video: true }
}

pub const SECTIONS: [&str; 8] =
    ["GENERALES", "ARCHIVO", "SELECCIÓN Y ELEMENTOS", "COPIAR Y FORMATO", "TEXTO Y DIBUJO", "ORGANIZAR", "VISTA Y PANELES", "VIDEO"];

pub const SHORTCUTS: &[Row] = &[
    row("GENERALES", "Ctrl+Z", "Deshacer", &[(c('z'), Action::Undo)]),
    row("GENERALES", "Ctrl+Shift+Z · Ctrl+Y", "Rehacer", &[(cs('z'), Action::Redo), (c('y'), Action::Redo)]),
    row("GENERALES", "? · Ctrl+/ · F1", "Mostrar u ocultar los atajos", &[(s('?'), Action::Shortcuts), (ch('?'), Action::Shortcuts), (c('/'), Action::Shortcuts), (k(Key::F1), Action::Shortcuts)]),
    row("GENERALES", "Ctrl+,", "Ajustes", &[(c(','), Action::Settings)]),
    row("GENERALES", "Esc", "Quitar la selección · cerrar paneles", &[(k(Key::Escape), Action::Escape)]),
    row("ARCHIVO", "Ctrl+N", "Nuevo: imagen o video", &[(c('n'), Action::New)]),
    row("ARCHIVO", "Ctrl+O", "Abrir proyecto, imagen, GIF o video", &[(c('o'), Action::Open)]),
    row("ARCHIVO", "Ctrl+S", "Guardar", &[(c('s'), Action::Save)]),
    row("ARCHIVO", "Ctrl+Shift+S", "Guardar como…", &[(cs('s'), Action::SaveAs)]),
    row("ARCHIVO", "Ctrl+I", "Importar fuente al documento", &[(c('i'), Action::Import)]),
    row("ARCHIVO", "Ctrl+E", "Exportar en el formato elegido", &[(c('e'), Action::ExportCurrent)]),
    row("SELECCIÓN Y ELEMENTOS", "V", "Mover lienzo", &[(ch('v'), Action::Tool(Tool::Select))]),
    row("SELECCIÓN Y ELEMENTOS", "M", "Selección rectangular", &[(ch('m'), Action::Tool(Tool::Marquee))]),
    row("SELECCIÓN Y ELEMENTOS", "Ctrl+A", "Seleccionar todo el lienzo", &[(c('a'), Action::SelectAll)]),
    row("SELECCIÓN Y ELEMENTOS", "Supr · Retroceso", "Borrar lo seleccionado", &[(k(Key::Delete), Action::DeleteSel), (k(Key::Backspace), Action::DeleteSel)]),
    row(
        "SELECCIÓN Y ELEMENTOS",
        "← → ↑ ↓",
        "Mover la selección una celda",
        &[(k(Key::Left), Action::NudgeLeft), (k(Key::Right), Action::NudgeRight), (k(Key::Up), Action::NudgeUp), (k(Key::Down), Action::NudgeDown)],
    ),
    row("COPIAR Y FORMATO", "Ctrl+C", "Copiar la selección", &[(c('c'), Action::Copy)]),
    row("COPIAR Y FORMATO", "Ctrl+X", "Cortar la selección", &[(c('x'), Action::Cut)]),
    row("COPIAR Y FORMATO", "Ctrl+V", "Pegar bajo el cursor", &[(c('v'), Action::Paste)]),
    row("COPIAR Y FORMATO", "I", "Cuentagotas: tomar carácter y color", &[(ch('i'), Action::Tool(Tool::Picker))]),
    row("TEXTO Y DIBUJO", "C (mantener)", "Menú radial: elegir el carácter del pincel", &[]),
    row("COPIAR Y FORMATO", "P", "Pintar color sobre lo dibujado", &[(ch('p'), Action::Tool(Tool::Paint))]),
    row("COPIAR Y FORMATO", "G", "Relleno (en Pintura de color: área de color)", &[(ch('g'), Action::Tool(Tool::Fill))]),
    row("TEXTO Y DIBUJO", "B", "Pincel de caracteres", &[(ch('b'), Action::Tool(Tool::Brush))]),
    row("TEXTO Y DIBUJO", "E", "Borrador", &[(ch('e'), Action::Tool(Tool::Eraser))]),
    row("TEXTO Y DIBUJO", "T", "Texto: clic en el lienzo y escribe", &[(ch('t'), Action::Tool(Tool::Text))]),
    row("TEXTO Y DIBUJO", "[ · ]", "Pincel más pequeño · más grande", &[(ch('['), Action::BrushSmaller), (ch(']'), Action::BrushBigger)]),
    row("TEXTO Y DIBUJO", "Enter · Retroceso", "Con Texto: nueva línea · borrar", &[]),
    row("ORGANIZAR", "Ctrl+Shift+N", "Nueva capa de dibujo", &[(cs('n'), Action::AddDrawing)]),
    row("ORGANIZAR", "Ctrl+Shift+P", "Nueva capa de pintura de color", &[(cs('p'), Action::AddPaint)]),
    row("ORGANIZAR", "Ctrl+] · Ctrl+[", "Subir · bajar la capa activa", &[(c(']'), Action::LayerUp), (c('['), Action::LayerDown)]),
    row("ORGANIZAR", "Ctrl+H", "Mostrar u ocultar la capa activa", &[(c('h'), Action::ToggleLayer)]),
    row("ORGANIZAR", "Ctrl+Supr", "Eliminar la capa activa", &[(Bind { ctrl: true, shift: false, key: Key::Delete }, Action::DeleteLayer)]),
    row("ORGANIZAR", "Rueda sobre una capa", "Cambiar su opacidad", &[]),
    row("VISTA Y PANELES", "0", "Restablecer el zoom", &[(ch('0'), Action::ZoomReset)]),
    row("VISTA Y PANELES", "Rueda", "Zoom hacia el cursor", &[]),
    row("VISTA Y PANELES", "Botón central", "Mover el lienzo", &[]),
    vrow("VIDEO", "Espacio", "Reproducir · pausar", &[(k(Key::Space), Action::Play)]),
    vrow("VIDEO", ", · .", "Cuadro anterior · siguiente", &[(ch(','), Action::Prev), (ch('.'), Action::Next)]),
    vrow("VIDEO", "Inicio · Fin", "Primer · último cuadro del recorte", &[(k(Key::Home), Action::First), (k(Key::End), Action::Last)]),
    vrow("VIDEO", "Shift+I · Shift+O", "Marcar entrada · salida del recorte", &[(s('i'), Action::SetIn), (s('o'), Action::SetOut)]),
    vrow("VIDEO", "Clic · clic derecho en una pista", "Añadir · quitar clave", &[]),
];

/// Acción del atajo pulsado, según la tabla.
pub fn shortcut_action(key: Key, mods: Mods) -> Option<Action> {
    if mods.alt {
        return None;
    }
    SHORTCUTS.iter().flat_map(|r| r.binds.iter()).find(|(b, _)| b.key == key && b.ctrl == mods.ctrl && b.shift == mods.shift).map(|(_, a)| *a)
}

/// Ejecuta una acción.
pub fn run(app: &mut App, a: Action) {
    let video = app.doc.kind == DocKind::Video;
    let need_video = matches!(a, Action::Play | Action::First | Action::Last | Action::Prev | Action::Next | Action::SetIn | Action::SetOut | Action::ClearTrim | Action::ClearKeys);
    if need_video && !video {
        app.ok("la línea de tiempo es del editor de video (Archivo → Nuevo → Video)");
        return;
    }
    match a {
        Action::New => app.new_document(),
        Action::Open => app.dlg_open(),
        Action::Save => app.dlg_save(false),
        Action::SaveAs => app.dlg_save(true),
        Action::Import => app.dlg_import(),
        Action::Quit => app.requests.push(Request::Close),
        Action::Undo => app.undo(),
        Action::Redo => app.redo(),
        Action::Settings => app.settings_open = true,
        Action::Shortcuts => app.shortcuts_open = !app.shortcuts_open,
        Action::Tutorial => {
            app.shortcuts_open = false;
            app.tutorial = Some(0);
        }
        Action::Escape => {
            if app.shortcuts_open {
                app.shortcuts_open = false;
            } else {
                app.deselect();
            }
        }
        Action::Cut => app.cut(),
        Action::Copy => {
            app.copy();
        }
        Action::Paste => app.paste(),
        Action::DeleteSel => app.delete_selection(),
        Action::SelectAll => app.select_all(),
        Action::NudgeLeft | Action::NudgeRight | Action::NudgeUp | Action::NudgeDown => {
            let (dx, dy) = match a {
                Action::NudgeLeft => (-1, 0),
                Action::NudgeRight => (1, 0),
                Action::NudgeUp => (0, -1),
                _ => (0, 1),
            };
            if app.selection.is_some() {
                app.nudge_selection(dx, dy);
            } else if video && dy == 0 {
                // Sin selección, en video las flechas recorren los cuadros.
                app.playing = false;
                app.step_frame(dx as i64);
            }
        }
        Action::Tool(t) => {
            app.tool = t;
            if t == Tool::Paint && app.active_tag() != Some(LayerTag::Paint) {
                if let Some(id) = app.doc.layers.iter().rev().find(|l| l.kind.tag() == LayerTag::Paint).map(|l| l.id) {
                    app.active = id;
                }
            }
        }
        Action::BrushSmaller => app.set_brush_size(-2),
        Action::BrushBigger => app.set_brush_size(2),
        Action::ClearDrawing => app.clear_drawing(),
        Action::ToggleLayer => app.toggle_visible(app.active),
        Action::LayerUp => app.move_active_layer(true),
        Action::LayerDown => app.move_active_layer(false),
        Action::AddDrawing => app.add_layer(LayerTag::Drawing),
        Action::AddPaint => app.add_layer(LayerTag::Paint),
        Action::AddGen => app.add_layer(LayerTag::Generative),
        Action::DeleteLayer => app.delete_active_layer(),
        Action::ZoomReset => {
            app.zoom = 1.0;
            app.pan = (0.0, 0.0);
        }
        Action::ToggleInvert => app.change(|a| {
            for l in &mut a.doc.layers {
                if let LayerKind::Ascii { settings } = &mut l.kind {
                    settings.invert = !settings.invert;
                }
            }
        }),
        Action::Play => app.playing = !app.playing,
        Action::First => {
            app.playing = false;
            app.set_frame(app.doc.timeline.range().0 as i64);
        }
        Action::Last => {
            app.playing = false;
            app.set_frame(app.doc.timeline.range().1 as i64 - 1);
        }
        Action::Prev => {
            app.playing = false;
            app.step_frame(-1);
        }
        Action::Next => {
            app.playing = false;
            app.step_frame(1);
        }
        Action::SetIn => app.set_trim(Some(app.frame), None),
        Action::SetOut => app.set_trim(None, Some(app.frame + 1)),
        Action::ClearTrim => app.set_trim(Some(0), Some(0)),
        Action::ClearKeys => app.change(|a| a.doc.timeline.tracks.clear()),
        Action::ExportCurrent => app.export(app.export_fmt),
        Action::Export(f) => app.export(f),
    }
}

/// Panel lateral con todos los atajos, agrupados.
pub fn draw(app: &mut App, ui: &mut Ui, area: Rect) {
    // Entra deslizándose desde la derecha.
    let a = ui.anim_from("dlg.shortcuts", 0.0, 1.0);
    let m = ui.dl.mark();
    panel(app, ui, area);
    ui.dl.shift_since(m, (1.0 - a) * 48.0, 0.0);
    ui.dl.fade_since(m, a);
}

fn panel(app: &mut App, ui: &mut Ui, area: Rect) {
    let t = ui.t;
    let w = 420.0_f32.min(area.w);
    let d = Rect::new(area.right() - w, area.y, w, area.h).pad(0.0, 6.0, 6.0, 6.0);
    super::soft_shadow(&mut ui.dl, d, R_CARD + 4.0);
    ui.dl.round_rect(d, R_CARD + 4.0, t.panel);
    // Cabecera.
    let (head, body) = d.cut_top(56.0);
    ui.dialog_title(head.x + 22.0, head.y + 28.0, "Atajos de teclado");
    let close = Rect::new(head.right() - 22.0 - 30.0, head.y + 13.0, 30.0, 30.0);
    if ui.icon_button("sc.close", close, Icon::Close, 13.0, false, false).clicked {
        app.shortcuts_open = false;
    }
    let tut = Rect::new(close.x - 8.0 - 96.0, head.y + 13.0, 96.0, 30.0);
    if ui.button_styled("sc.tutorial", tut, "Tutorial", None, t.text, t.line, FontId::UiMedium, 12.0).clicked {
        run(app, Action::Tutorial);
    }
    // Contenido desplazable.
    let video = app.doc.kind == DocKind::Video;
    let rows_h: f32 = SECTIONS.len() as f32 * 44.0 + SHORTCUTS.len() as f32 * 30.0 + 40.0;
    let max_scroll = (rows_h - body.h).max(0.0);
    if ui.hover(body) && ui.input.wheel != 0.0 {
        app.shortcuts_scroll = (app.shortcuts_scroll - ui.input.wheel * 40.0).clamp(0.0, max_scroll);
    }
    app.shortcuts_scroll = app.shortcuts_scroll.clamp(0.0, max_scroll);
    ui.dl.push_clip(body);
    let x = body.x + 22.0;
    let kw = 150.0;
    let mut y = body.y + 14.0 - app.shortcuts_scroll;
    for sec in SECTIONS {
        let dim = sec == "VIDEO" && !video;
        ui.section(x, y + 14.0, sec);
        if dim {
            let lw = ui.measure(FontId::Mono, 10.0, sec, 0.14) + 10.0;
            ui.text_v(FontId::Ui, 10.0, x + lw, y + 14.0, t.muted, "· solo en el editor de video", 0.0);
        }
        y += 34.0;
        for r in SHORTCUTS.iter().filter(|r| r.section == sec) {
            let fg = if dim { t.muted } else { t.text };
            // Teclas como «chips» mono a la izquierda.
            let mut kx = x;
            for (i, part) in r.keys.split(" · ").enumerate() {
                if i > 0 {
                    kx += ui.text_v(FontId::Mono, 10.0, kx + 3.0, y + 13.0, t.muted, "·", 0.0) + 6.0;
                }
                let pw = ui.measure(FontId::Mono, 10.0, part, 0.0) + 12.0;
                let pr = Rect::new(kx, y + 3.0, pw, 20.0);
                ui.dl.round_rect(pr, R_CTRL - 1.0, t.sel);
                ui.text_in(pr, FontId::Mono, 10.0, fg, part, 0.5, 0.0);
                kx += pw;
            }
            let dx = (x + kw).max(kx + 10.0);
            ui.text_v(FontId::Ui, 12.0, dx, y + 13.0, fg, r.desc, 0.0);
            y += 30.0;
        }
        y += 10.0;
    }
    ui.dl.pop_clip();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_listed_shortcut_is_handled() {
        for r in SHORTCUTS {
            assert!(SECTIONS.contains(&r.section), "sección desconocida: {}", r.section);
            for (b, a) in r.binds {
                let mods = Mods { ctrl: b.ctrl, shift: b.shift, alt: false };
                assert_eq!(shortcut_action(b.key, mods), Some(*a), "«{}» ({:?})", r.keys, b);
            }
        }
    }

    #[test]
    fn binds_are_unique() {
        let all: Vec<Bind> = SHORTCUTS.iter().flat_map(|r| r.binds.iter().map(|(b, _)| *b)).collect();
        for (i, b) in all.iter().enumerate() {
            assert!(!all[i + 1..].contains(b), "atajo repetido: {b:?}");
        }
    }

    #[test]
    fn every_action_runs_without_panicking() {
        let mut a = crate::state::tests_support::app();
        for r in SHORTCUTS {
            for (_, act) in r.binds {
                if matches!(act, Action::New | Action::Open | Action::Save | Action::SaveAs | Action::Import | Action::ExportCurrent | Action::Export(_)) {
                    continue; // abren diálogos del sistema
                }
                run(&mut a, *act);
            }
        }
        a.new_from(crate::state::NewDoc { kind: DocKind::Video, aspect: 1.0, cols: 40, template: true });
        for r in SHORTCUTS.iter().filter(|r| r.video) {
            for (_, act) in r.binds {
                run(&mut a, *act);
            }
        }
    }
}
