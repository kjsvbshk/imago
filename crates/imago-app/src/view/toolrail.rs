use super::border;
use crate::state::{App, Tool};
use imago_render::{FontId, Rect};
use imago_ui::{Icon, Ui};

/// Herramientas del riel: (herramienta, ícono, ayuda).
pub const TOOLS: [(Tool, Option<Icon>, &str); 8] = [
    (Tool::Select, Some(Icon::Select), "Mover lienzo · V"),
    (Tool::Marquee, Some(Icon::Marquee), "Selección · M — arrastra para elegir un área, luego Ctrl+C / Ctrl+X / flechas"),
    (Tool::Brush, None, "Pincel de caracteres · B — dibuja con el carácter y color elegidos"),
    (Tool::Eraser, Some(Icon::Eraser), "Borrador · E"),
    (Tool::Paint, Some(Icon::Paint), "Pintar color · P — tiñe lo que ya hay con el color elegido"),
    (Tool::Fill, Some(Icon::Fill), "Relleno · G — en Pintura de color rellena un área de color"),
    (Tool::Text, Some(Icon::Text), "Texto · T"),
    (Tool::Picker, Some(Icon::Picker), "Cuentagotas · I — toma carácter y color del lienzo"),
];

pub fn draw(app: &mut App, ui: &mut Ui, r: Rect) {
    let t = ui.t;
    border(&mut ui.dl, r, t.line, [false, false, true, false]);
    let x = r.x + 8.0;
    let mut y = r.y + 10.0;
    app.zones.push(("tools", Rect::new(r.x, r.y, r.w, 10.0 + 44.0 * TOOLS.len() as f32 + 50.0)));
    for (tool, icon, tip) in TOOLS {
        let br = Rect::new(x, y, 40.0, 40.0);
        let on = app.tool == tool;
        let clicked = match icon {
            Some(ic) => ui.icon_button(&format!("tool.{tip}"), br, ic, 18.0, on, false).clicked,
            None => {
                let resp = ui.interact("tool.brush", br);
                if on {
                    ui.dl.round_rect(br, 6.0, t.accent);
                } else if resp.hovered {
                    ui.dl.round_rect(br, 6.0, t.sel);
                }
                let ch = app.brush.ch.to_string();
                ui.text_in(br, FontId::MonoBold, 15.0, if on { t.ink } else { t.text }, &ch, 0.5, 0.0);
                resp.clicked
            }
        };
        if tool == Tool::Paint {
            // Muestra del color de pintura.
            let c = app.paint_color;
            ui.dl.round_rect(Rect::new(br.right() - 11.0, br.bottom() - 11.0, 8.0, 8.0), 2.0, [c[0], c[1], c[2], 255]);
        }
        if ui.hover(br) {
            app.hint = Some(tip.to_string());
        }
        if clicked {
            app.tool = tool;
        }
        y += 44.0;
    }
    ui.dl.rect(Rect::new(r.x + 16.0, y + 2.0, 24.0, 1.0), t.line);
    y += 13.0;
    // Tamaño del pincel.
    let label = format!("{}×", app.brush_size);
    let sr = Rect::new(x, y, 40.0, 28.0);
    if ui.button_styled("tool.size", sr, &label, None, t.text, t.line, FontId::Mono, 11.0).clicked {
        app.brush_size = if app.brush_size >= 9 { 1 } else { app.brush_size + 2 };
    }
    if ui.hover(sr) {
        app.hint = Some("Tamaño del pincel · [ y ] — 1×, 3×, 5×, 7×, 9×".into());
    }
    let hr = Rect::new(x, r.bottom() - 50.0, 40.0, 40.0);
    if ui.icon_button("tool.help", hr, Icon::Help, 18.0, app.shortcuts_open, false).clicked {
        app.shortcuts_open = !app.shortcuts_open;
    }
    if ui.hover(hr) {
        app.hint = Some("Atajos de teclado · Ctrl+/".into());
    }
}
