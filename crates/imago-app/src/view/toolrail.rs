use super::border;
use crate::state::{App, Tool};
use imago_render::{FontId, Rect};
use imago_ui::{style::SP, Icon, Ui};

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

/// Grupos del riel: navegar y seleccionar · dibujar · color.
pub const TOOL_GROUPS: [&[Tool]; 3] = [&[Tool::Select, Tool::Marquee], &[Tool::Brush, Tool::Eraser, Tool::Fill, Tool::Text], &[Tool::Paint, Tool::Picker]];

pub fn draw(app: &mut App, ui: &mut Ui, r: Rect) {
    let t = ui.t;
    border(&mut ui.dl, r, t.line, [false, false, true, false]);
    let x = r.x + 8.0;
    let mut y = r.y + 10.0;
    app.zones.push(("tools", r));
    for (g, group) in TOOL_GROUPS.iter().enumerate() {
        if g > 0 {
            y += SP[3] - 4.0;
        }
        for &tool in group.iter() {
            let Some(&(_, icon, tip)) = TOOLS.iter().find(|x| x.0 == tool) else { continue };
            let br = Rect::new(x, y, 40.0, 40.0);
            let on = app.tool == tool;
            let clicked = match icon {
                Some(ic) => ui.icon_button(&format!("tool.{tip}"), br, ic, 18.0, on, false).clicked,
                None => {
                    // Pincel: muestra el carácter elegido.
                    let resp = ui.interact("tool.brush", br);
                    if on || resp.hovered {
                        ui.dl.rect(br, t.sel);
                    }
                    let ch = app.brush.ch.to_string();
                    ui.text_in(br, FontId::MonoBold, 15.0, if on { t.accent } else { t.text }, &ch, 0.5, 0.0);
                    resp.clicked
                }
            };
            if tool == Tool::Paint {
                // Muestra del color de pintura.
                let c = app.paint_color;
                ui.dl.rect(Rect::new(br.right() - 11.0, br.bottom() - 11.0, 8.0, 8.0), [c[0], c[1], c[2], 255]);
            }
            if ui.hover(br) {
                app.hint = Some(tip.to_string());
            }
            if clicked {
                app.tool = tool;
            }
            y += 44.0;
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tool_groups_cover_all_tools_once() {
        let flat: Vec<Tool> = TOOL_GROUPS.iter().flat_map(|g| g.iter().copied()).collect();
        assert_eq!(flat.len(), TOOLS.len());
        for (tool, _, _) in TOOLS {
            assert_eq!(flat.iter().filter(|t| **t == tool).count(), 1, "{tool:?}");
        }
        assert_eq!(flat, [Tool::Select, Tool::Marquee, Tool::Brush, Tool::Eraser, Tool::Fill, Tool::Text, Tool::Paint, Tool::Picker]);
    }
}
