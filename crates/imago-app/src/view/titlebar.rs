use super::border;
use crate::brand::contain;
use crate::state::{App, ExportFmt, Mode, Request};
use imago_render::{hex, FontId, Rect};
use imago_ui::{Icon, Ui};

const MENUS: [&str; 6] = ["Archivo", "Editar", "Capa", "Render", "Animación", "Exportar"];

pub fn draw(app: &mut App, ui: &mut Ui, r: Rect) {
    let t = ui.t;
    border(&mut ui.dl, r, t.line, [false, false, false, true]);
    let cy = r.y + r.h / 2.0;

    // Logo: cigarra completa en su caja Carbon, y la palabra IMAGO.
    let logo = Rect::new(r.x + 16.0, cy - 12.0, 51.0, 24.0);
    ui.dl.round_rect(logo, 3.0, hex(0x101110));
    ui.dl.round_rect_stroke(logo, 3.0, 1.0, t.line);
    if let Some((id, w, h)) = app.cicada {
        let inner = Rect::new(logo.x + 5.0, logo.y + 3.0, 41.0, 18.0);
        ui.dl.image(id, contain(inner, w, h), [255, 255, 255, 255]);
    }
    let x = logo.right() + 10.0;
    let w = ui.text_v(FontId::MonoBold, 12.0, x, cy, t.text, "IMAGO", 0.32);
    let mut x = x + w + 24.0 - 0.32 * 12.0;

    // Menús.
    let mut menu_rects = Vec::new();
    for name in MENUS {
        let w = ui.measure(FontId::Ui, 12.0, name, 0.0);
        let mr = Rect::new(x - 6.0, cy - 13.0, w + 12.0, 26.0);
        menu_rects.push(mr);
        let items = menu_items(app, name);
        let refs: Vec<(&str, &str)> = items.iter().map(|(a, b)| (a.as_str(), *b)).collect();
        if let Some(i) = ui.menu(&format!("menu.{name}"), mr, name, &refs) {
            run_menu(app, name, i);
        }
        x += w + 18.0;
    }

    // Derecha: controles de ventana, ajustes y backend.
    let mut rx = r.right() - 12.0;
    for (i, icon) in [Icon::Close, Icon::Maximize, Icon::Minimize].into_iter().enumerate() {
        let br = Rect::new(rx - 28.0, cy - 14.0, 28.0, 28.0);
        let resp = ui.interact(&format!("win.{i}"), br);
        if resp.hovered {
            ui.dl.round_rect(br, 4.0, if i == 0 { hex(0xC42B1C) } else { t.sel });
        }
        icon.draw(&mut ui.dl, br, 14.0, if resp.hovered && i == 0 { hex(0xFFFFFF) } else { t.muted });
        if resp.clicked {
            app.requests.push(match i {
                0 => Request::Close,
                1 => Request::ToggleMaximize,
                _ => Request::Minimize,
            });
        }
        rx -= 30.0;
    }
    rx -= 10.0;
    let gear = Rect::new(rx - 30.0, cy - 15.0, 30.0, 30.0);
    if ui.icon_button("settings", gear, Icon::Gear, 16.0, false, true).clicked {
        app.settings_open = true;
    }
    rx = gear.x - 14.0;
    let gpu = "GPU · wgpu";
    let gw = ui.measure(FontId::Mono, 11.0, gpu, 0.0);
    ui.text_v(FontId::Mono, 11.0, rx - gw, cy, t.muted, gpu, 0.0);
    let right_limit = rx - gw - 16.0;

    // Centro: nombre del archivo y punto de cambios sin guardar.
    let name = app.title();
    let nw = ui.measure(FontId::Mono, 11.0, &name, 0.0);
    let dot = if app.dirty { " ●" } else { "" };
    let dw = ui.measure(FontId::Mono, 11.0, dot, 0.0);
    let left_limit = menu_rects.last().map(|m| m.right() + 16.0).unwrap_or(0.0);
    let mut nx = r.x + (r.w - nw - dw) / 2.0;
    nx = nx.max(left_limit).min(right_limit - nw - dw);
    if nx >= left_limit {
        let w = ui.text_v(FontId::Mono, 11.0, nx, cy, t.muted, &name, 0.0);
        ui.text_v(FontId::Mono, 11.0, nx + w, cy, t.text, dot, 0.0);
    }

    // Arrastrar la ventana desde una zona libre de la barra.
    let free = ui.hover(r) && !menu_rects.iter().any(|m| m.contains(ui.input.mouse.0, ui.input.mouse.1)) && ui.input.mouse.0 > logo.x && ui.input.mouse.0 < gear.x - gw - 14.0;
    if free && ui.input.double_click {
        app.requests.push(Request::ToggleMaximize);
    } else if free && ui.input.pressed && !ui.state.any_popup() {
        app.requests.push(Request::DragWindow);
    }
}

fn menu_items(app: &App, name: &str) -> Vec<(String, &'static str)> {
    let s = |x: &str| x.to_string();
    match name {
        "Archivo" => vec![
            (s("Nuevo"), "Ctrl+N"),
            (s("Abrir…"), "Ctrl+O"),
            (s("Guardar"), "Ctrl+S"),
            (s("Guardar como…"), "Ctrl+Shift+S"),
            (s("Importar imagen…"), "Ctrl+I"),
            (s("Importar video…"), ""),
            (s("Salir"), "Alt+F4"),
        ],
        "Editar" => vec![
            (s("Deshacer"), "Ctrl+Z"),
            (s("Rehacer"), "Ctrl+Shift+Z"),
            (s("Limpiar dibujo"), ""),
            (s("Ajustes…"), "Ctrl+,"),
        ],
        "Capa" => vec![
            (s("Mostrar / ocultar capa activa"), ""),
            (s("Subir capa"), ""),
            (s("Bajar capa"), ""),
            (s("Nueva capa de dibujo"), ""),
            (s("Eliminar capa de dibujo"), ""),
        ],
        "Render" => vec![
            (s("Imagen → ASCII"), ""),
            (s("Dibujo"), ""),
            (s("Generativo"), ""),
            (if app.doc.ink == "fuente" { s("✓ Tinta: color de la imagen") } else { s("Tinta: color de la imagen") }, ""),
            (s("Invertir luminancia"), ""),
            (s("Restablecer zoom"), "0"),
        ],
        "Animación" => vec![
            (s(if app.playing { "Pausar" } else { "Reproducir" }), "Espacio"),
            (s("Ir al inicio"), "Inicio"),
            (s("Fotograma anterior"), "←"),
            (s("Fotograma siguiente"), "→"),
            (s("Borrar todas las claves"), ""),
        ],
        _ => vec![
            (s("Fotograma PNG…"), "Ctrl+E"),
            (s("Texto TXT…"), ""),
            (s("Texto ANSI…"), ""),
            (s("Secuencia PNG…"), ""),
            (s("Video MP4…"), ""),
        ],
    }
}

fn run_menu(app: &mut App, name: &str, i: usize) {
    use imago_doc::LayerKind;
    match (name, i) {
        ("Archivo", 0) => app.new_document(),
        ("Archivo", 1) => app.dlg_open(),
        ("Archivo", 2) => app.dlg_save(false),
        ("Archivo", 3) => app.dlg_save(true),
        ("Archivo", 4) => app.dlg_import(false),
        ("Archivo", 5) => app.dlg_import(true),
        ("Archivo", 6) => app.requests.push(Request::Close),
        ("Editar", 0) => app.undo(),
        ("Editar", 1) => app.redo(),
        ("Editar", 2) => app.clear_drawing(),
        ("Editar", 3) => app.settings_open = true,
        ("Capa", 0) => app.toggle_visible(app.active),
        ("Capa", 1) => app.move_active_layer(true),
        ("Capa", 2) => app.move_active_layer(false),
        ("Capa", 3) => app.add_drawing_layer(),
        ("Capa", 4) => app.delete_active_layer(),
        ("Render", 0) => app.set_mode(Mode::Image),
        ("Render", 1) => app.set_mode(Mode::Draw),
        ("Render", 2) => app.set_mode(Mode::Gen),
        ("Render", 3) => app.change(|a| a.doc.ink = if a.doc.ink == "fuente" { "espectro".into() } else { "fuente".into() }),
        ("Render", 4) => app.change(|a| {
            for l in &mut a.doc.layers {
                if let LayerKind::Ascii { settings } = &mut l.kind {
                    settings.invert = !settings.invert;
                }
            }
        }),
        ("Render", 5) => {
            app.zoom = 1.0;
            app.pan = (0.0, 0.0);
        }
        ("Animación", 0) => app.playing = !app.playing,
        ("Animación", 1) => app.set_frame(0),
        ("Animación", 2) => app.set_frame(app.frame as i64 - 1),
        ("Animación", 3) => app.set_frame(app.frame as i64 + 1),
        ("Animación", 4) => app.change(|a| a.doc.timeline.tracks.clear()),
        ("Exportar", 0) => app.export(ExportFmt::Png),
        ("Exportar", 1) => app.export(ExportFmt::Txt),
        ("Exportar", 2) => app.export(ExportFmt::Ansi),
        ("Exportar", 3) => app.export_sequence_dialog(),
        ("Exportar", 4) => app.export(ExportFmt::Mp4),
        _ => {}
    }
}
