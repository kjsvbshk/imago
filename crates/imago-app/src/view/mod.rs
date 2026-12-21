//! Dibujo de la interfaz del editor, panel por panel, según el mockup aprobado.
mod canvas;
mod color;
mod left;
mod newdoc;
mod radial;
mod right;
mod settings_dialog;
pub mod shortcuts;
mod status;
mod timeline;
mod titlebar;
mod toolrail;
pub mod tutorial;

use crate::state::{App, Tool};
use imago_doc::DocKind;
use imago_render::{DrawList, FontId, Fonts, Rect, Renderer};
use imago_ui::{theme, Cursor, Input, Key, Ui};
use std::time::Instant;

/// Medidas del mockup (px lógicos).
pub const TITLE_H: f32 = 40.0;
pub const RAIL_W: f32 = 56.0;
pub const LEFT_W: f32 = 240.0;
pub const RIGHT_W: f32 = 300.0;
pub const STATUS_H: f32 = 24.0;

/// Construye un cuadro completo de la interfaz.
pub fn frame(app: &mut App, fonts: &Fonts, input: &Input, size: (f32, f32), r: &mut Renderer) -> (DrawList, Cursor) {
    app.tick();
    app.input_begin(input.pressed, input.wheel, input.down);
    let mut st = std::mem::take(&mut app.ui);
    let t = theme(&app.settings.theme);
    let mut ui = Ui::begin(fonts, t, input, &mut st, size);

    if !ui.state.typing() {
        shortcuts(app, &ui);
    }
    app.compose();

    let full = Rect::new(0.0, 0.0, size.0, size.1);
    app.zones.clear();
    ui.dl.rect(full, t.bg);
    let (title, rest) = full.cut_top(TITLE_H);
    let (status_r, rest) = rest.cut_bottom(STATUS_H);
    let video = app.doc.kind == DocKind::Video;
    let (tl, body) = if video { rest.cut_bottom(timeline::HEIGHT) } else { (Rect::new(rest.x, rest.bottom(), rest.w, 0.0), rest) };
    let (rail, body) = body.cut_left(RAIL_W);
    let (left_r, body) = body.cut_left(LEFT_W);
    let (right_r, canvas_r) = body.cut_right(RIGHT_W);

    // Pantalla de carga: un clic o una tecla la llevan al fundido de salida.
    let intro = app.intro.as_mut().map(|i| {
        let t = i.elapsed(Instant::now());
        if ui.input.pressed || ui.input.right_pressed || !ui.input.keys.is_empty() {
            i.skip(t);
        }
        (t, i.exit)
    });
    let splash = intro.is_some();
    let modal = app.settings_open || app.new_dialog.is_some() || app.tutorial.is_some();
    let radial_open = app.radial.is_some();
    ui.set_blocked(modal || splash || radial_open || app.shortcuts_open && ui.input.mouse.0 > full.right() - 420.0 && ui.input.mouse.1 > TITLE_H);
    titlebar::draw(app, &mut ui, title);
    toolrail::draw(app, &mut ui, rail);
    left::draw(app, &mut ui, left_r);
    canvas::draw(app, &mut ui, canvas_r, r);
    right::draw(app, &mut ui, right_r);
    if video {
        timeline::draw(app, &mut ui, tl, r);
    }
    status::draw(app, &mut ui, status_r);
    ui.set_blocked(modal || splash);
    if !modal && !splash {
        radial::update(app, &mut ui, canvas_r);
    }
    if app.shortcuts_open {
        shortcuts::draw(app, &mut ui, Rect::new(full.x, TITLE_H, full.w, full.h - TITLE_H - STATUS_H));
    }
    ui.set_blocked(splash);
    if app.new_dialog.is_some() {
        newdoc::draw(app, &mut ui, full);
    } else if app.settings_open {
        settings_dialog::draw(app, &mut ui, full);
    } else if app.tutorial.is_some() && !splash {
        tutorial::draw(app, &mut ui, full);
    }
    if let Some((t, exit)) = intro {
        match crate::brand::intro_frame(t, exit) {
            Some(f) => crate::brand::splash(&mut ui.overlay, fonts, size, app.cicada, &f),
            None => app.intro = None,
        }
    }
    let (dl, cursor) = ui.end();
    app.ui = st;
    app.input_end(input.released, input.down);
    (dl, cursor)
}

fn shortcuts(app: &mut App, ui: &Ui) {
    let i = ui.input;
    if app.new_dialog.is_some() || app.tutorial.is_some() || app.radial.is_some() {
        return; // el diálogo, el tutorial y el menú radial leen sus propias teclas
    }
    if app.settings_open {
        if i.key(Key::Escape) && !ui.state.any_popup() {
            app.settings_open = false;
            app.settings.save();
        }
        return;
    }
    if ui.state.any_popup() && i.key(Key::Escape) {
        return; // Esc cierra primero el menú abierto
    }
    // Con la herramienta Texto activa, las teclas escriben (salvo los atajos con Ctrl).
    if app.tool == Tool::Text && app.text_at.is_some() && !i.mods.ctrl {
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
    let keys = i.keys.clone();
    for k in keys {
        // '?' llega como texto en algunas distribuciones de teclado.
        if let Some(a) = shortcuts::shortcut_action(k, i.mods) {
            shortcuts::run(app, a);
        }
    }
    if i.text.contains('?') && !i.keys.contains(&Key::Char('?')) && !i.mods.ctrl {
        shortcuts::run(app, shortcuts::Action::Shortcuts);
    }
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

/// Sombra suave bajo una tarjeta o diálogo flotante (sin borde).
pub fn soft_shadow(dl: &mut DrawList, r: Rect, rad: f32) {
    for (g, a) in [(24.0, 0.06), (14.0, 0.09), (6.0, 0.14)] {
        dl.round_rect(Rect::new(r.x - g * 0.5, r.y - g * 0.2 + g * 0.5, r.w + g, r.h + g * 0.6), rad + g * 0.5, [0, 0, 0, (a * 255.0) as u8]);
    }
}

