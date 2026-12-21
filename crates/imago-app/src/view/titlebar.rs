use super::border;
use crate::brand::contain;
use super::shortcuts::{run, Action, SHORTCUTS};
use crate::state::{App, ExportFmt, Request};
use imago_doc::DocKind;
use imago_render::{hex, FontId, Rect};
use imago_ui::{style::{FS_DATA, FS_UI}, Icon, Ui};

/// Menús visibles: «Video» solo en el editor de video.
fn menus(app: &App) -> Vec<&'static str> {
    let mut m = vec!["Archivo", "Editar", "Capa", "Vista"];
    if app.doc.kind == DocKind::Video {
        m.push("Video");
    }
    m.extend(["Exportar", "Ayuda"]);
    m
}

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
    let w = ui.text_v(FontId::MonoBold, 14.0, x, cy, t.text, "IMAGO", 0.34);
    let mut x = x + w + 28.0 - 0.34 * 14.0;

    // Menús.
    let mut menu_rects = Vec::new();
    for name in menus(app) {
        let w = ui.measure(FontId::Ui, 12.0, name, 0.0);
        let mr = Rect::new(x - 6.0, cy - 13.0, w + 12.0, 26.0);
        menu_rects.push(mr);
        let items = menu_items(app, name);
        let refs: Vec<(&str, &str)> = items.iter().map(|(a, act)| (a.as_str(), keys_for(*act))).collect();
        if let Some(i) = ui.menu(&format!("menu.{name}"), mr, name, &refs) {
            run(app, items[i].1);
        }
        x += w + 18.0;
    }

    // Derecha: controles de ventana, ajustes y backend.
    let mut rx = r.right() - 12.0;
    for (i, icon) in [Icon::Close, Icon::Maximize, Icon::Minimize].into_iter().enumerate() {
        let br = Rect::new(rx - 28.0, cy - 14.0, 28.0, 28.0);
        let resp = ui.interact(&format!("win.{i}"), br);
        if resp.hovered {
            ui.dl.rect(br, if i == 0 { hex(0xC42B1C) } else { t.sel });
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

    // Centro: nombre del archivo, punto de cambios sin guardar y tipo de editor.
    let name = app.title();
    let nw = ui.measure(FontId::Ui, FS_UI, &name, 0.0);
    let dot = if app.dirty { " ●" } else { "" };
    let kind = if app.doc.kind == DocKind::Video { "  video" } else { "  imagen" };
    let dw = ui.measure(FontId::Ui, FS_UI, dot, 0.0) + ui.measure(FontId::Mono, FS_DATA, kind, 0.0);
    let left_limit = menu_rects.last().map(|m| m.right() + 16.0).unwrap_or(0.0);
    let mut nx = r.x + (r.w - nw - dw) / 2.0;
    nx = nx.max(left_limit).min(right_limit - nw - dw);
    if nx >= left_limit {
        let w = ui.text_v(FontId::Ui, FS_UI, nx, cy, t.text, &name, 0.0);
        let w = w + ui.text_v(FontId::Ui, FS_UI, nx + w, cy, t.text, dot, 0.0);
        ui.text_v(FontId::Mono, FS_DATA, nx + w, cy, t.muted, kind, 0.0);
    }

    // Arrastrar la ventana desde una zona libre de la barra.
    let free = ui.hover(r) && !menu_rects.iter().any(|m| m.contains(ui.input.mouse.0, ui.input.mouse.1)) && ui.input.mouse.0 > logo.x && ui.input.mouse.0 < gear.x - gw - 14.0;
    if free && ui.input.double_click {
        app.requests.push(Request::ToggleMaximize);
    } else if free && ui.input.pressed && !ui.state.any_popup() {
        app.requests.push(Request::DragWindow);
    }
}

/// Teclas que muestra un menú para una acción (de la tabla de atajos).
pub fn keys_for(a: Action) -> &'static str {
    for r in SHORTCUTS {
        if let Some(i) = r.binds.iter().position(|(_, x)| *x == a) {
            let parts: Vec<&'static str> = r.keys.split(" · ").collect();
            return if parts.len() == r.binds.len() { parts[i] } else { parts[0] };
        }
    }
    ""
}

fn menu_items(app: &App, name: &str) -> Vec<(String, Action)> {
    let s = |x: &str| x.to_string();
    match name {
        "Archivo" => vec![
            (s("Nuevo…"), Action::New),
            (s("Abrir…"), Action::Open),
            (s("Guardar"), Action::Save),
            (s("Guardar como…"), Action::SaveAs),
            (s(if app.doc.kind == DocKind::Video { "Importar video o GIF…" } else { "Importar imagen…" }), Action::Import),
            (s("Salir"), Action::Quit),
        ],
        "Editar" => vec![
            (s("Deshacer"), Action::Undo),
            (s("Rehacer"), Action::Redo),
            (s("Cortar"), Action::Cut),
            (s("Copiar"), Action::Copy),
            (s("Pegar"), Action::Paste),
            (s("Seleccionar todo"), Action::SelectAll),
            (s("Borrar selección"), Action::DeleteSel),
            (s("Limpiar dibujo"), Action::ClearDrawing),
            (s("Ajustes…"), Action::Settings),
        ],
        "Capa" => vec![
            (s("Nueva capa de dibujo"), Action::AddDrawing),
            (s("Nueva capa de pintura de color"), Action::AddPaint),
            (s("Nueva capa generativa"), Action::AddGen),
            (s("Mostrar / ocultar capa activa"), Action::ToggleLayer),
            (s("Subir capa"), Action::LayerUp),
            (s("Bajar capa"), Action::LayerDown),
            (s("Eliminar capa activa"), Action::DeleteLayer),
        ],
        "Vista" => vec![
            (s("Restablecer zoom"), Action::ZoomReset),
            (s("Invertir luminancia"), Action::ToggleInvert),
            (s("Atajos de teclado"), Action::Shortcuts),
        ],
        "Video" => vec![
            (s(if app.playing { "Pausar" } else { "Reproducir" }), Action::Play),
            (s("Primer cuadro del recorte"), Action::First),
            (s("Último cuadro del recorte"), Action::Last),
            (s("Marcar entrada aquí"), Action::SetIn),
            (s("Marcar salida aquí"), Action::SetOut),
            (s("Quitar recorte"), Action::ClearTrim),
            (s("Borrar todas las claves"), Action::ClearKeys),
        ],
        "Exportar" => match app.doc.kind {
            DocKind::Image => vec![
                (s("Imagen PNG…"), Action::Export(ExportFmt::Png)),
                (s("Texto TXT…"), Action::Export(ExportFmt::Txt)),
                (s("Texto ANSI…"), Action::Export(ExportFmt::Ansi)),
            ],
            DocKind::Video => vec![
                (s("Video MP4…"), Action::Export(ExportFmt::Mp4)),
                (s("Secuencia PNG…"), Action::Export(ExportFmt::Seq)),
                (s("Cuadro actual PNG…"), Action::Export(ExportFmt::Png)),
            ],
        },
        _ => vec![(s("Tutorial guiado"), Action::Tutorial), (s("Atajos de teclado"), Action::Shortcuts)],
    }
}
