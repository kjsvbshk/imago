use super::border;
use crate::state::{App, Mode, Tool};
use imago_render::{FontId, Rect};
use imago_ui::{Icon, Ui};

pub fn draw(app: &mut App, ui: &mut Ui, r: Rect) {
    let t = ui.t;
    border(&mut ui.dl, r, t.line, [false, false, true, false]);
    let x = r.x + 8.0;
    let mut y = r.y + 10.0;
    let tools: [(Tool, Option<Icon>, &str); 6] = [
        (Tool::Select, Some(Icon::Select), "Seleccionar · V"),
        (Tool::Brush, None, "Pincel de caracteres · B"),
        (Tool::Eraser, Some(Icon::Eraser), "Borrador · E"),
        (Tool::Fill, Some(Icon::Fill), "Relleno · G"),
        (Tool::Text, Some(Icon::Text), "Texto · T"),
        (Tool::Picker, Some(Icon::Picker), "Cuentagotas · I"),
    ];
    for (tool, icon, tip) in tools {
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
        if ui.hover(br) {
            app.hint = Some(tip.to_string());
        }
        if clicked {
            app.tool = tool;
            if !matches!(tool, Tool::Select | Tool::Picker) {
                app.set_mode(Mode::Draw);
            }
        }
        y += 44.0;
    }
    ui.dl.rect(Rect::new(r.x + 16.0, y + 2.0, 24.0, 1.0), t.line);
    y += 13.0;
    let gr = Rect::new(x, y, 40.0, 40.0);
    if ui.icon_button("tool.gen", gr, Icon::Generator, 18.0, app.mode == Mode::Gen, false).clicked {
        app.set_mode(Mode::Gen);
        app.tool = Tool::Select;
    }
    if ui.hover(gr) {
        app.hint = Some("Generador · planeta".into());
    }
}
