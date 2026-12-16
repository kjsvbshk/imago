use super::{border, wrap};
use crate::state::{App, PRESETS};
use imago_doc::LayerKind;
use imago_render::{FontId, Rect};
use imago_ui::Ui;

pub fn draw(app: &mut App, ui: &mut Ui, r: Rect) {
    let t = ui.t;
    ui.dl.rect(r, t.panel);
    border(&mut ui.dl, r, t.line, [false, false, true, false]);
    let x = r.x + 16.0;
    let w = r.w - 32.0;
    ui.section(x, r.y + 14.0 + 6.0, "01 — CAPAS");

    // Capas: de arriba (la última) hacia abajo.
    let mut y = r.y + 34.0;
    let row_h = 33.0;
    let ids: Vec<u64> = app.doc.layers.iter().rev().map(|l| l.id).collect();
    for id in ids {
        let Some(layer) = app.doc.layer(id).cloned() else { continue };
        let row = Rect::new(r.x, y, r.w - 1.0, row_h);
        let active = id == app.active;
        let is_bg = matches!(layer.kind, LayerKind::Background { .. });
        let is_src = matches!(layer.kind, LayerKind::Source { .. });
        let resp = ui.interact(&format!("layer.{id}"), row);
        if active {
            ui.dl.rect(row, t.sel);
            ui.dl.rect(Rect::new(row.x, row.y, 2.0, row.h), t.accent);
        } else if resp.hovered {
            ui.dl.rect(row, t.sel);
        }
        let muted = !layer.visible || layer.opacity < 1.0 || is_bg || is_src;
        let fg = if active || !muted { t.text } else { t.muted };
        let cy = row.y + row.h / 2.0;
        // Ojo de visibilidad: ◉ visible, ○ oculta.
        let eye = Rect::new(x - 4.0, row.y, 20.0, row.h);
        let eye_resp = ui.interact(&format!("eye.{id}"), eye);
        let ec = if active { t.accent } else { fg };
        ui.dl.circle_stroke(x + 5.0, cy, 5.0, 1.2, ec);
        if layer.visible {
            ui.dl.circle(x + 5.0, cy, 2.6, ec);
        }
        if eye_resp.clicked {
            app.toggle_visible(id);
        } else if resp.clicked && !eye_resp.hovered {
            app.select_layer(id);
        }
        let font = if active { FontId::UiMedium } else { FontId::Ui };
        let name = match &layer.kind {
            LayerKind::Ascii { .. } if app.doc.media.frames.is_empty() => format!("{} · sin fuente", layer.name),
            _ => layer.name.clone(),
        };
        ui.text_v(font, 12.0, x + 20.0, cy, fg, &name, 0.0);
        let tag = if is_bg {
            String::new()
        } else if !layer.visible {
            "oculta".into()
        } else {
            format!("{}%", (layer.opacity * 100.0).round())
        };
        let tw = ui.measure(FontId::Mono, 10.0, &tag, 0.0);
        let tag_c = if active { t.text } else { t.muted };
        ui.text_v(FontId::Mono, 10.0, row.right() - 16.0 - tw, cy, tag_c, &tag, 0.0);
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
            app.hint = Some("clic: activar · ◉: mostrar/ocultar · rueda: opacidad".into());
        }
        y += row_h;
    }

    // Charset.
    y += 22.0;
    ui.section(x, y + 6.0, "02 — CHARSET");
    y += 12.0 + 8.0;
    let ramp: Vec<char> = app.doc.ramp.chars().collect();
    let boxr = Rect::new(x, y, w, 36.0);
    ui.dl.round_rect(boxr, 4.0, t.surf);
    ui.dl.round_rect_stroke(boxr, 4.0, 1.0, t.line);
    let cw = ui.measure(FontId::Mono, 11.0, "M", 0.04);
    ui.dl.push_clip(boxr.inset(1.0));
    let mut cx = boxr.x + 10.0;
    for (i, ch) in ramp.iter().enumerate() {
        let cr = Rect::new(cx, boxr.y + 4.0, cw, boxr.h - 8.0);
        let resp = ui.interact(&format!("ramp.{i}"), cr);
        let selected = *ch == app.brush.ch;
        if selected {
            ui.dl.rect(cr, t.sel);
        } else if resp.hovered {
            ui.dl.rect(cr, t.line);
        }
        ui.text_v(FontId::Mono, 11.0, cx, boxr.y + boxr.h / 2.0, if selected { t.accent } else { t.text }, &ch.to_string(), 0.0);
        if resp.clicked && *ch != ' ' {
            app.brush.ch = *ch;
            app.ok(format!("pincel: «{ch}»"));
        }
        cx += cw;
    }
    ui.dl.pop_clip();
    if ui.hover(boxr) {
        app.hint = Some("clic en un carácter: usarlo en el pincel".into());
    }
    y = boxr.bottom() + 6.0;
    ui.text_v(FontId::Mono, 10.0, x, y + 6.0, t.muted, "menos tinta", 0.0);
    let mw = ui.measure(FontId::Mono, 10.0, "más tinta", 0.0);
    ui.text_v(FontId::Mono, 10.0, x + w - mw, y + 6.0, t.muted, "más tinta", 0.0);
    y += 12.0 + 14.0;
    let sel = app.preset_index();
    let bw = (w - 6.0) / 2.0;
    for (i, (label, _)) in PRESETS.iter().enumerate() {
        let br = Rect::new(x + (i % 2) as f32 * (bw + 6.0), y + (i / 2) as f32 * 38.0, bw, 32.0);
        let on = sel == Some(i);
        if ui
            .button_styled(&format!("preset.{i}"), br, label, Some(t.surf), if on { t.accent } else { t.muted }, if on { t.accent } else { t.line }, FontId::Mono, 11.0)
            .clicked
        {
            app.pick_preset(i);
        }
    }

    // Pie.
    let note = "Densidad calibrada midiendo la cobertura real de cada glifo de JetBrains Mono.";
    let lines = wrap(ui.fonts, FontId::Ui, 11.0, note, w);
    let foot_h = 14.0 * 2.0 + lines.len() as f32 * 16.5;
    let foot = Rect::new(r.x, r.bottom() - foot_h, r.w - 1.0, foot_h);
    ui.dl.rect(Rect::new(foot.x, foot.y, foot.w, 1.0), t.line);
    for (i, l) in lines.iter().enumerate() {
        ui.text_v(FontId::Ui, 11.0, x, foot.y + 14.0 + 8.25 + i as f32 * 16.5, t.muted, l, 0.0);
    }
}
