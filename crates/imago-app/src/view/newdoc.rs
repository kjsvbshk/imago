//! Diálogo «Nuevo»: editor de imagen o de video, proporción, columnas y plantilla.
use super::wrap;
use crate::state::App;
use imago_doc::DocKind;
use imago_render::{with_alpha, FontId, Rect};
use imago_ui::{
    style::{R_CARD, R_DIALOG},
    Icon, Key, Ui,
};

pub const ASPECTS: [(&str, f32); 5] = [("1:1", 1.0), ("4:3", 4.0 / 3.0), ("16:9", 16.0 / 9.0), ("9:16", 9.0 / 16.0), ("3:2", 1.5)];

pub fn draw(app: &mut App, ui: &mut Ui, full: Rect) {
    if app.new_dialog.is_none() {
        return;
    }
    // Entra con un fundido y un leve ascenso.
    let a = ui.anim_from("dlg.new", 0.0, 1.0);
    let veil = ui.dl.mark();
    ui.dl.rect(full, with_alpha([0, 0, 0, 255], 0.55));
    let m = ui.dl.mark();
    body(app, ui, full);
    ui.dl.shift_since(m, 0.0, (1.0 - a) * 14.0);
    ui.dl.fade_since(veil, a);
}

fn body(app: &mut App, ui: &mut Ui, full: Rect) {
    let Some(mut spec) = app.new_dialog else { return };
    let t = ui.t;
    let d = full.centered(640.0, 470.0);
    let d = Rect::new(d.x.round(), d.y.round(), d.w, d.h);
    if ui.input.key(Key::Escape) {
        app.new_dialog = None;
        return;
    }
    super::soft_shadow(&mut ui.dl, d, R_DIALOG);
    ui.dl.round_rect(d, R_DIALOG, t.panel);
    let c = d.pad(28.0, 24.0, 28.0, 24.0);
    ui.dialog_title(c.x, c.y + 14.0, "Nuevo");
    let close = Rect::new(c.right() - 30.0, c.y, 30.0, 30.0);
    if ui.icon_button("new.close", close, Icon::Close, 13.0, false, false).clicked {
        app.new_dialog = None;
        return;
    }

    // Tipo de editor.
    let mut y = c.y + 44.0;
    ui.section(c.x, y + 6.0, "EDITOR");
    y += 20.0;
    let cw = (c.w - 12.0) / 2.0;
    let kinds = [
        (DocKind::Image, Icon::Image, "Imagen", "Una sola imagen: convierte una foto a ASCII, dibuja con caracteres y pinta color. Exporta PNG, TXT o ANSI."),
        (DocKind::Video, Icon::Video, "Video", "Animación cuadro a cuadro: importa MP4 o GIF, recorta, anima parámetros con claves. Exporta MP4 o PNG."),
    ];
    for (i, (kind, icon, title, desc)) in kinds.iter().enumerate() {
        let card = Rect::new(c.x + i as f32 * (cw + 12.0), y, cw, 124.0);
        let on = spec.kind == *kind;
        let resp = ui.interact(&format!("new.kind.{i}"), card);
        ui.dl.round_rect(card, R_CARD, if on || resp.hovered { t.sel } else { t.surf });
        if on {
            ui.dl.round_rect_stroke(card, R_CARD, 1.0, t.accent);
        }
        icon.draw(&mut ui.dl, Rect::new(card.x + 14.0, card.y + 12.0, 24.0, 24.0), 20.0, if on { t.accent } else { t.text });
        ui.text_v(FontId::UiMedium, 13.0, card.x + 46.0, card.y + 24.0, t.text, title, 0.0);
        for (j, l) in wrap(ui.fonts, FontId::Ui, 11.0, desc, card.w - 28.0).iter().enumerate() {
            ui.text_v(FontId::Ui, 11.0, card.x + 14.0, card.y + 52.0 + j as f32 * 16.0, t.muted, l, 0.0);
        }
        if resp.clicked {
            spec.kind = *kind;
        }
    }
    y += 124.0 + 20.0;

    // Proporción.
    ui.section(c.x, y + 6.0, "PROPORCIÓN DEL LIENZO");
    y += 20.0;
    let bw = (c.w - 4.0 * 6.0) / 5.0;
    for (i, (label, a)) in ASPECTS.iter().enumerate() {
        let br = Rect::new(c.x + i as f32 * (bw + 6.0), y, bw, 28.0);
        let on = (spec.aspect - a).abs() < 0.01;
        if ui.button_styled(&format!("new.ar.{i}"), br, label, None, if on { t.accent } else { t.text }, if on { t.accent } else { t.line }, FontId::Mono, 11.0).clicked {
            spec.aspect = *a;
        }
    }
    y += 28.0 + 20.0;

    // Columnas.
    ui.text_v(FontId::Ui, 12.0, c.x, y + 7.5, t.text, "Columnas (ancho en caracteres)", 0.0);
    let v = spec.cols.to_string();
    let vw = ui.measure(FontId::Mono, 12.0, &v, 0.0);
    ui.text_v(FontId::Mono, 12.0, c.right() - vw, y + 7.5, t.text, &v, 0.0);
    let mut cols = spec.cols as f32;
    if ui.slider("new.cols", Rect::new(c.x - 8.0, y + 22.0, c.w + 16.0, 16.0), &mut cols, 40.0, 240.0, 2.0) {
        spec.cols = cols as u32;
    }
    y += 52.0;

    // Plantilla.
    let tr = Rect::new(c.x, y, c.w, 24.0);
    let resp = ui.interact("new.template", tr);
    let bx = Rect::new(c.x, y + 4.0, 16.0, 16.0);
    ui.dl.round_rect_stroke(bx, 2.0, 1.0, if spec.template { t.accent } else { t.line });
    if spec.template {
        ui.dl.rect(bx.inset(4.0), t.accent);
    }
    ui.text_v(FontId::Ui, 12.0, c.x + 26.0, y + 12.0, if resp.hovered { t.text } else { t.muted }, "Empezar con la plantilla generativa (planeta con luz)", 0.0);
    if resp.clicked {
        spec.template = !spec.template;
    }

    // Botones.
    let create = Rect::new(c.right() - 150.0, c.bottom() - 40.0, 150.0, 40.0);
    let cancel = Rect::new(create.x - 10.0 - 110.0, create.y, 110.0, 40.0);
    if ui.button_tertiary("new.cancel", cancel, "Cancelar").clicked {
        app.new_dialog = None;
        return;
    }
    let label = if spec.kind == DocKind::Video { "CREAR VIDEO →" } else { "CREAR IMAGEN →" };
    let go = ui.button_primary("new.create", create, label).clicked;
    app.new_dialog = Some(spec);
    if go || ui.input.key(Key::Enter) {
        app.new_from(spec);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aspects_are_distinct() {
        for (i, a) in ASPECTS.iter().enumerate() {
            assert!(ASPECTS[i + 1..].iter().all(|b| (a.1 - b.1).abs() > 0.01));
        }
        let _ = crate::state::NewDoc { kind: DocKind::Image, aspect: ASPECTS[0].1, cols: 120, template: false };
    }
}
