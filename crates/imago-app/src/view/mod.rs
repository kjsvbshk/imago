//! Dibujo de la interfaz del editor, panel por panel, según el mockup aprobado.
mod canvas;
mod left;
mod right;
mod settings_dialog;
mod status;
mod timeline;
mod titlebar;
mod toolrail;

use crate::state::{App, ExportFmt, Mode, Tool};
use imago_render::{Color, DrawList, FontId, Fonts, Rect, Renderer};
use imago_ui::{theme, Cursor, Input, Key, Ui};
use std::time::Instant;

/// Medidas del mockup (px lógicos).
pub const TITLE_H: f32 = 40.0;
pub const RAIL_W: f32 = 56.0;
pub const LEFT_W: f32 = 240.0;
pub const RIGHT_W: f32 = 300.0;
pub const TIMELINE_H: f32 = 176.0;
pub const STATUS_H: f32 = 24.0;

/// Construye un cuadro completo de la interfaz.
pub fn frame(app: &mut App, fonts: &Fonts, input: &Input, size: (f32, f32), r: &mut Renderer) -> (DrawList, Cursor) {
    app.tick();
    if input.pressed {
        app.begin_gesture();
    }
    let mut st = std::mem::take(&mut app.ui);
    let t = theme(&app.settings.theme);
    let mut ui = Ui::begin(fonts, t, input, &mut st, size);

    if !ui.state.typing() {
        shortcuts(app, &ui);
    }
    app.compose();

    let full = Rect::new(0.0, 0.0, size.0, size.1);
    ui.dl.rect(full, t.bg);
    let (title, rest) = full.cut_top(TITLE_H);
    let (status_r, rest) = rest.cut_bottom(STATUS_H);
    let (tl, body) = rest.cut_bottom(TIMELINE_H);
    let (rail, body) = body.cut_left(RAIL_W);
    let (left_r, body) = body.cut_left(LEFT_W);
    let (right_r, canvas_r) = body.cut_right(RIGHT_W);

    let splash = app.splash_until.is_some_and(|t| Instant::now() < t);
    ui.set_blocked(app.settings_open || splash);
    titlebar::draw(app, &mut ui, title);
    toolrail::draw(app, &mut ui, rail);
    left::draw(app, &mut ui, left_r);
    canvas::draw(app, &mut ui, canvas_r, r);
    right::draw(app, &mut ui, right_r);
    timeline::draw(app, &mut ui, tl);
    status::draw(app, &mut ui, status_r);
    ui.set_blocked(splash);
    if app.settings_open {
        settings_dialog::draw(app, &mut ui, full);
    }
    if let Some(until) = app.splash_until {
        let now = Instant::now();
        if now < until {
            let left = until.duration_since(now).as_secs_f32();
            let alpha = (left / 0.35).min(1.0);
            crate::brand::splash(&mut ui.overlay, fonts, size, app.cicada, alpha);
        } else {
            app.splash_until = None;
        }
    }
    let (dl, cursor) = ui.end();
    app.ui = st;
    if input.released || (!input.down && app.press_snapshot.is_some()) {
        app.end_gesture();
    }
    (dl, cursor)
}

fn shortcuts(app: &mut App, ui: &Ui) {
    let i = ui.input;
    if app.settings_open {
        if i.key(Key::Escape) && !ui.state.any_popup() {
            app.settings_open = false;
            app.settings.save();
        }
        return;
    }
    if i.shortcut('z', false) {
        app.undo();
    } else if i.shortcut('z', true) || i.shortcut('y', false) {
        app.redo();
    } else if i.shortcut('s', false) {
        app.dlg_save(false);
    } else if i.shortcut('s', true) {
        app.dlg_save(true);
    } else if i.shortcut('o', false) {
        app.dlg_open();
    } else if i.shortcut('n', false) {
        app.new_document();
    } else if i.shortcut('i', false) {
        app.dlg_import(false);
    } else if i.shortcut('e', false) {
        app.export(app.export_fmt);
    } else if i.mods.ctrl && i.key(Key::Char(',')) {
        app.settings_open = true;
    }
    if i.mods.ctrl || i.mods.alt {
        return;
    }
    if app.tool == Tool::Text && app.text_at.is_some() {
        let back = i.key(Key::Backspace);
        let enter = i.key(Key::Enter);
        if i.key(Key::Escape) {
            app.text_at = None;
        } else if !i.text.is_empty() || back || enter {
            let s: String = i.text.chars().filter(|c| !c.is_control()).collect();
            app.type_chars(&s, back, enter);
        }
        return;
    }
    for k in &i.keys {
        match k {
            Key::Space => app.playing = !app.playing,
            Key::Left => app.set_frame(app.frame as i64 - 1),
            Key::Right => app.set_frame(app.frame as i64 + 1),
            Key::Home => app.set_frame(0),
            Key::End => app.set_frame(app.doc.timeline.frames as i64 - 1),
            Key::Char('v') => app.tool = Tool::Select,
            Key::Char('b') => {
                app.tool = Tool::Brush;
                app.set_mode(Mode::Draw);
            }
            Key::Char('e') => {
                app.tool = Tool::Eraser;
                app.set_mode(Mode::Draw);
            }
            Key::Char('g') => {
                app.tool = Tool::Fill;
                app.set_mode(Mode::Draw);
            }
            Key::Char('t') => {
                app.tool = Tool::Text;
                app.set_mode(Mode::Draw);
            }
            Key::Char('i') => app.tool = Tool::Picker,
            Key::Char('0') => {
                app.zoom = 1.0;
                app.pan = (0.0, 0.0);
            }
            _ => {}
        }
    }
    let _ = ExportFmt::Png;
}

/// Parte un texto en líneas que caben en `width`.
pub fn wrap(fonts: &Fonts, font: FontId, px: f32, text: &str, width: f32) -> Vec<String> {
    let mut lines = Vec::new();
    let mut cur = String::new();
    for word in text.split_whitespace() {
        let cand = if cur.is_empty() { word.to_string() } else { format!("{cur} {word}") };
        if fonts.measure(font, px, &cand, 0.0) > width && !cur.is_empty() {
            lines.push(std::mem::take(&mut cur));
            cur = word.to_string();
        } else {
            cur = cand;
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}

/// Borde de 1 px dentro del rectángulo, solo en los lados pedidos (izq, arriba, der, abajo).
pub fn border(dl: &mut DrawList, r: Rect, c: Color, sides: [bool; 4]) {
    if sides[0] {
        dl.rect(Rect::new(r.x, r.y, 1.0, r.h), c);
    }
    if sides[1] {
        dl.rect(Rect::new(r.x, r.y, r.w, 1.0), c);
    }
    if sides[2] {
        dl.rect(Rect::new(r.right() - 1.0, r.y, 1.0, r.h), c);
    }
    if sides[3] {
        dl.rect(Rect::new(r.x, r.bottom() - 1.0, r.w, 1.0), c);
    }
}
