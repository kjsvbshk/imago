use super::wrap;
use crate::state::{App, PRESETS};
use imago_doc::{LayerKind, LayerTag};
use imago_render::{with_alpha, FontId, Fonts, Rect};
use imago_ui::{
    style::{mix, FS_DATA, FS_LABEL, FS_UI, R_CARD, R_CTRL},
    Icon, Ui,
};

/// Ícono de cada tipo de capa.
pub fn layer_icon(tag: LayerTag) -> Icon {
    match tag {
        LayerTag::Background => Icon::Square,
        LayerTag::Source => Icon::Image,
        LayerTag::Ascii => Icon::Grid,
        LayerTag::Drawing => Icon::Pencil,
        LayerTag::Generative => Icon::Generator,
        LayerTag::Paint => Icon::Paint,
    }
}

/// Capas que se pueden añadir con +.
pub const ADDABLE: [(LayerTag, &str); 3] =
    [(LayerTag::Drawing, "Dibujo a mano"), (LayerTag::Paint, "Pintura de color"), (LayerTag::Generative, "Generativo · planeta")];

/// Altura de una fila de capa: 44 px, o 58 si la descripción necesita una segunda línea en `width`.
pub fn layer_row_height(fonts: &Fonts, desc: &str, width: f32) -> f32 {
    if wrap(fonts, FontId::Ui, FS_LABEL, desc, width).len() > 1 {
        58.0
    } else {
        44.0
    }
}

pub fn draw(app: &mut App, ui: &mut Ui, r: Rect) {
    let t = ui.t;
    ui.dl.round_rect(r.pad(0.0, 0.0, 4.0, 4.0), R_CARD, t.panel);
    let x = r.x + 16.0;
    let w = r.w - 32.0;
    ui.heading(x, r.y + 20.0, "01", "Capas");
    // Añadir capa y eliminar la activa.
    let addr = Rect::new(r.right() - 16.0 - 52.0, r.y + 8.0, 24.0, 24.0);
    let labels: Vec<&str> = ADDABLE.iter().map(|a| a.1).collect();
    let items: Vec<(&str, &str)> = labels.iter().map(|l| (*l, "")).collect();
    Icon::Plus.draw(&mut ui.dl, addr, 14.0, t.text);
    if let Some(i) = ui.menu("layer.add", addr, "", &items) {
        app.add_layer(ADDABLE[i].0);
    }
    if ui.hover(addr) {
        app.hint = Some("Añadir capa: dibujo, pintura de color o generativo".into());
    }
    app.zones.push(("add", addr));
    let delr = Rect::new(r.right() - 16.0 - 24.0, r.y + 8.0, 24.0, 24.0);
    let can = app.can_delete(app.active);
    let dresp = ui.interact("layer.del", delr);
    Icon::Trash.draw(&mut ui.dl, delr, 14.0, if can && dresp.hovered { t.accent } else if can { t.text } else { t.line });
    if dresp.clicked && can {
        app.delete_active_layer();
    }
    if dresp.hovered {
        app.hint = Some(if can { "Eliminar la capa activa (Supr con Ctrl)" } else { "Esta capa es fija y no se puede eliminar" }.into());
    }

    // Capas: de arriba (la última) hacia abajo.
    let mut y = r.y + 36.0;
    let top = y;
    let ids: Vec<u64> = app.doc.layers.iter().rev().map(|l| l.id).collect();
    for id in ids {
        let Some(layer) = app.doc.layer(id).cloned() else { continue };
        let partial = layer.kind.tag() != LayerTag::Background && layer.opacity < 1.0;
        let right_w = if partial { 76.0 } else { 46.0 };
        let text_w = r.right() - 1.0 - right_w - (x + 22.0);
        let row_h = layer_row_height(ui.fonts, layer.kind.describe(), text_w);
        let row = Rect::new(r.x, y, r.w - 1.0, row_h);
        let active = id == app.active;
        let tag = layer.kind.tag();
        let is_bg = tag == LayerTag::Background;
        let resp = ui.interact(&format!("layer.{id}"), row);
        let pill = row.pad(8.0, 1.0, 10.0, 1.0);
        if active {
            ui.dl.round_rect(pill, R_CTRL + 2.0, t.sel);
            ui.dl.round_rect(Rect::new(pill.x + 3.0, pill.y + 10.0, 3.0, pill.h - 20.0), 1.5, t.accent);
        } else if resp.hovered {
            ui.dl.round_rect(pill, R_CTRL + 2.0, with_alpha(t.sel, 0.6));
        }
        let fg = if active || layer.visible { t.text } else { t.muted };
        let cy = row.y + 15.0;
        layer_icon(tag).draw(&mut ui.dl, Rect::new(x - 4.0, row.y + 4.0, 22.0, 22.0), 14.0, if active { t.accent } else { fg });
        let font = if active { FontId::UiMedium } else { FontId::Ui };
        let name = match &layer.kind {
            LayerKind::Ascii { .. } if app.doc.media.frames.is_empty() => format!("{} · sin fuente", layer.name),
            _ => layer.name.clone(),
        };
        // Nombre en una línea; descripción completa debajo, en hasta dos líneas.
        ui.dl.push_clip(Rect::new(x + 22.0, row.y, text_w, row.h));
        ui.text_v(font, FS_UI, x + 22.0, cy, fg, &name, 0.0);
        ui.dl.pop_clip();
        for (i, l) in wrap(ui.fonts, FontId::Ui, FS_LABEL, layer.kind.describe(), text_w).iter().take(2).enumerate() {
            ui.text_v(FontId::Ui, FS_LABEL, x + 22.0, cy + 16.0 + i as f32 * 14.0, t.muted, l, 0.0);
        }
        // Opacidad y ojo de visibilidad.
        let tag_s = if partial { format!("{}%", (layer.opacity * 100.0).round()) } else { String::new() };
        let tw = ui.measure(FontId::Mono, FS_DATA, &tag_s, 0.0);
        let eye = Rect::new(row.right() - 36.0, row.y + 4.0, 26.0, 22.0);
        ui.text_v(FontId::Mono, FS_DATA, eye.x - 4.0 - tw, cy, t.muted, &tag_s, 0.0);
        let eye_resp = ui.interact(&format!("eye.{id}"), eye);
        let eicon = if layer.visible { Icon::Eye } else { Icon::EyeOff };
        eicon.draw(&mut ui.dl, eye, 15.0, if eye_resp.hovered { t.accent } else { fg });
        if eye_resp.clicked {
            app.toggle_visible(id);
        } else if resp.clicked && !eye_resp.hovered {
            app.select_layer(id);
        }
        // Rueda sobre la fila: opacidad en pasos de 5 %.
        if resp.hovered && ui.input.wheel != 0.0 && !is_bg {
            let d = 0.05 * ui.input.wheel.signum();
            app.change(|a| {
                if let Some(l) = a.doc.layer_mut(id) {
                    l.opacity = ((l.opacity + d) * 20.0).round().clamp(0.0, 20.0) / 20.0;
                }
            });
        }
        if resp.hovered {
            app.hint = Some(format!("{} — clic: editar sus parámetros · ojo: mostrar/ocultar · rueda: opacidad", layer.kind.describe()));
        }
        y += row_h;
    }
    app.zones.push(("layers", Rect::new(r.x, top, r.w, y - top)));

    // Charset.
    y += 18.0;
    let charset_top = y;
    ui.heading(x, y + 6.0, "02", "Charset");
    let ramp: Vec<char> = app.doc.ramp.chars().collect();
    // Un botón por carácter, de menos a más tinta, en filas de siete.
    let cells = charset_cells(ramp.len(), Rect::new(x, charset_top + 36.0, w, 0.0));
    for (i, (ch, cr)) in ramp.iter().zip(&cells).enumerate() {
        let cr = *cr;
        let resp = ui.interact(&format!("ramp.{i}"), cr);
        let blank = *ch == ' ';
        let selected = !blank && *ch == app.brush.ch;
        let fill = if selected {
            mix(t.sel, t.accent, 0.22)
        } else if resp.hovered && !blank {
            mix(t.sel, t.text, 0.08)
        } else {
            t.sel
        };
        ui.dl.round_rect(cr, R_CTRL, if blank { with_alpha(fill, 0.5) } else { fill });
        if selected {
            ui.dl.round_rect_stroke(cr, R_CTRL, 1.0, t.accent);
        }
        if !blank {
            ui.text_in(cr, FontId::Mono, 15.0, if selected { t.accent } else { t.text }, &ch.to_string(), 0.5, 0.0);
        }
        if resp.clicked && !blank {
            app.brush.ch = *ch;
            app.ok(format!("pincel: «{ch}»"));
        }
        if resp.hovered {
            app.hint = Some(if blank { "espacio: el tono más claro (sin tinta)".into() } else { format!("«{ch}» — clic: usarlo en el pincel · mantén C sobre el lienzo para elegir rápido") });
        }
    }
    y = cells.last().map_or(charset_top + 36.0, |c| c.bottom()) + 6.0;
    ui.text_v(FontId::Mono, FS_DATA, x, y + 6.0, t.muted, "menos tinta", 0.0);
    let mw = ui.measure(FontId::Mono, FS_DATA, "más tinta", 0.0);
    ui.text_v(FontId::Mono, FS_DATA, x + w - mw, y + 6.0, t.muted, "más tinta", 0.0);
    y += 12.0 + 14.0;
    let sel = app.preset_index();
    let bw = (w - 6.0) / 2.0;
    for (i, (label, _)) in PRESETS.iter().enumerate() {
        let br = Rect::new(x + (i % 2) as f32 * (bw + 6.0), y + (i / 2) as f32 * 38.0, bw, 32.0);
        let on = sel == Some(i);
        if ui
            .button_styled(&format!("preset.{i}"), br, label, None, if on { t.accent } else { t.muted }, if on { t.accent } else { t.line }, FontId::Mono, FS_DATA)
            .clicked
        {
            app.pick_preset(i);
        }
    }

    app.zones.push(("charset", Rect::new(r.x, charset_top, r.w, y + 76.0 - charset_top)));

    // Pie (solo si cabe).
    let note = "Densidad calibrada midiendo la cobertura real de cada glifo de JetBrains Mono.";
    let lines = wrap(ui.fonts, FontId::Ui, 11.0, note, w);
    let foot_h = 14.0 * 2.0 + lines.len() as f32 * 16.5;
    let foot = Rect::new(r.x, r.bottom() - foot_h, r.w - 1.0, foot_h);
    if foot.y < y + 80.0 {
        return;
    }
    for (i, l) in lines.iter().enumerate() {
        ui.text_v(FontId::Ui, 11.0, x, foot.y + 14.0 + 8.25 + i as f32 * 16.5, t.muted, l, 0.0);
    }
}

/// Botones del charset: siete por fila, separados, dentro de `area` (se usa su x, y y ancho).
pub fn charset_cells(n: usize, area: Rect) -> Vec<Rect> {
    const COLS: usize = 7;
    const GAP: f32 = 4.0;
    let cw = (area.w - GAP * (COLS - 1) as f32) / COLS as f32;
    (0..n)
        .map(|i| Rect::new(area.x + (i % COLS) as f32 * (cw + GAP), area.y + (i / COLS) as f32 * (30.0 + GAP), cw, 30.0))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use imago_render::Fonts;

    #[test]
    fn layer_row_grows_for_long_descriptions() {
        let fonts = Fonts::load();
        assert_eq!(layer_row_height(&fonts, "Tu dibujo con caracteres", 150.0), 44.0);
        assert_eq!(layer_row_height(&fonts, "Fuente convertida a ASCII", 120.0), 58.0);
    }

    #[test]
    fn charset_cells_are_separate_buttons_in_rows_of_seven() {
        let cells = charset_cells(27, Rect::new(16.0, 300.0, 208.0, 0.0));
        assert_eq!(cells.len(), 27);
        assert!(cells.iter().all(|c| c.w >= 24.0 && c.h >= 28.0 && c.right() <= 224.0 + 0.01));
        assert_eq!(cells[6].y, cells[0].y);
        assert!(cells[7].y > cells[0].bottom(), "fila nueva con separación");
        assert!(cells[1].x > cells[0].right(), "botones separados, no una barra");
    }

    #[test]
    fn clicking_a_charset_button_picks_that_character() {
        let fonts = Fonts::load();
        let mut app = crate::state::tests_support::app();
        app.doc.ramp = " .:-=+*xoa0#%@".into();
        let r = Rect::new(0.0, 0.0, 240.0, 900.0);
        let mut st = imago_ui::UiState::default();
        let mut cell = None;
        let run = |app: &mut crate::state::App, st: &mut imago_ui::UiState, inp: imago_ui::Input| {
            let mut ui = Ui::begin(&fonts, imago_ui::theme("especimen"), &inp, st, (1440.0, 900.0));
            draw(app, &mut ui, r);
            ui.end();
        };
        run(&mut app, &mut st, imago_ui::Input::default());
        if let Some((_, z)) = app.zones.iter().find(|z| z.0 == "charset") {
            let cells = charset_cells(14, Rect::new(16.0, z.y + 36.0, 208.0, 0.0));
            cell = Some(cells[7]);
        }
        let c = cell.expect("zona charset").center();
        run(&mut app, &mut st, imago_ui::Input { mouse: c, pressed: true, down: true, ..Default::default() });
        run(&mut app, &mut st, imago_ui::Input { mouse: c, released: true, ..Default::default() });
        assert_eq!(app.brush.ch, 'x');
    }
}
