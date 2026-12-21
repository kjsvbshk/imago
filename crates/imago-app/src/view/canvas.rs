use crate::state::{App, Tool};
use imago_doc::DocKind;
use imago_render::{hex, FontId, Rect, Renderer};

/// Rótulo de la lámina: «LÁMINA 01 · nombre» sin la extensión.
pub fn plate_label(title: &str) -> String {
    let stem = title.strip_suffix(".imago").unwrap_or(title);
    format!("LÁMINA 01 · {stem}")
}
use imago_ui::{
    style::{FS_DATA, FS_UI},
    Cursor, Ui,
};

/// Interacción del lienzo y de «Importar…»: el botón gana la pulsación sobre su rectángulo.
pub fn pointer_targets(ui: &mut Ui, area: Rect, br: Rect) -> (imago_ui::Response, imago_ui::Response) {
    let canvas = ui.interact("canvas", area);
    let import = ui.interact("canvas.import", br);
    let canvas = if br.contains(ui.input.mouse.0, ui.input.mouse.1) { imago_ui::Response::default() } else { canvas };
    (import, canvas)
}

pub fn draw(app: &mut App, ui: &mut Ui, r: Rect, renderer: &mut Renderer) {
    let t = ui.t;
    // La mesa de trabajo: el lienzo es una lámina sobre ella.
    ui.dl.round_rect(r.pad(0.0, 0.0, 0.0, 4.0), imago_ui::style::R_CARD, t.surf);
    let area = r;
    let label = if app.doc.kind == DocKind::Video { "Importar video o GIF…" } else { "Importar imagen…" };
    let iw = ui.measure(FontId::Ui, FS_UI, label, 0.0);
    let br = Rect::new(area.right() - 16.0 - iw, area.y + 8.0, iw, 24.0);
    app.zones.push(("import", br));

    // Geometría del arte: encaja en la zona y aplica zoom y desplazamiento.
    let (cols, rows) = (app.doc.cols as f32, app.doc.rows as f32);
    let fit = (area.w * 0.664, area.h * 0.705);
    let fs_fit = (fit.0 / (cols * app.cell_aspect)).min(fit.1 / rows).max(0.5);
    let fs = fs_fit * app.zoom;
    let cw = fs * app.cell_aspect;
    let (aw, ah) = (cols * cw, rows * fs);
    let (cx, cy) = area.center();
    let art = Rect::new((cx - aw / 2.0 + app.pan.0).round(), (cy - ah / 2.0 + app.pan.1).round(), aw, ah);

    // Interacción.
    let (iresp, resp) = pointer_targets(ui, area, br);
    if iresp.clicked {
        app.dlg_import();
    }
    let (mx, my) = ui.input.mouse;
    let over_art = resp.hovered && art.contains(mx, my);
    app.hover_cell = over_art.then(|| (((mx - art.x) / cw) as u32, ((my - art.y) / fs) as u32)).filter(|(c, r)| *c < app.doc.cols && *r < app.doc.rows);
    if resp.hovered && ui.input.wheel != 0.0 {
        let old = app.zoom;
        app.zoom = (app.zoom * 1.15f32.powf(ui.input.wheel)).clamp(0.25, 12.0);
        let k = app.zoom / old;
        // Zoom hacia el cursor.
        let (ox, oy) = (mx - cx - app.pan.0, my - cy - app.pan.1);
        app.pan.0 -= ox * (k - 1.0);
        app.pan.1 -= oy * (k - 1.0);
    }
    let pan_tool = app.tool == Tool::Select;
    if resp.pressed && (pan_tool || ui.input.middle_down) {
        app.panning = true;
    }
    if !resp.hovered && ui.input.middle_down && !app.panning {
        // nada
    } else if ui.input.middle_down && resp.hovered {
        app.panning = true;
    }
    if app.panning {
        if ui.input.down || ui.input.middle_down {
            app.pan.0 += mx - app.last_mouse.0;
            app.pan.1 += my - app.last_mouse.1;
            ui.cursor = Cursor::Move;
        } else {
            app.panning = false;
        }
    } else if let Some((c, rr)) = app.hover_cell {
        if resp.pressed {
            app.apply_tool(c, rr, true);
        } else if resp.dragging && matches!(app.tool, Tool::Brush | Tool::Eraser | Tool::Paint | Tool::Marquee) {
            app.apply_tool(c, rr, false);
        }
    }
    if resp.hovered && !app.panning {
        ui.cursor = match app.tool {
            Tool::Select => Cursor::Grab,
            Tool::Text => Cursor::Text,
            Tool::Marquee if over_art => Cursor::Crosshair,
            _ if over_art => Cursor::Crosshair,
            _ => Cursor::Default,
        };
    }
    app.last_mouse = (mx, my);

    // Dibujo.
    ui.dl.push_clip(area);
    ui.text_v(FontId::Mono, FS_DATA, area.x + 16.0, area.y + 20.0, t.muted, &plate_label(&app.title()), 0.08);
    let frame = app.current.clone();
    let bg = frame.as_ref().map(|f| [f.background.r, f.background.g, f.background.b, 255]).unwrap_or(hex(0x101110));
    let outer = Rect::new(art.x - 19.0, art.y - 19.0, art.w + 38.0, art.h + 38.0);
    // Lámina en los colores del documento, filete de 1 px y marcas de registro en las esquinas.
    ui.dl.rect(outer, bg);
    ui.dl.rect_stroke(outer, 1.0, t.line);
    for (mx, my) in [(outer.x, outer.y), (outer.right(), outer.y), (outer.x, outer.bottom()), (outer.right(), outer.bottom())] {
        ui.dl.rect(Rect::new(mx - 5.5, my - 0.5, 11.0, 1.0), t.line);
        ui.dl.rect(Rect::new(mx - 0.5, my - 5.5, 1.0, 11.0), t.line);
    }
    let (ew, eh) = crate::export::export_size(&app.doc, app.settings.export_px);
    let under = outer.bottom() + 16.0;
    ui.text_v(FontId::Mono, FS_DATA, outer.x, under, t.muted, &format!("{} × {} celdas", app.doc.cols, app.doc.rows), 0.0);
    let es = format!("{ew} × {eh} px");
    let esw = ui.measure(FontId::Mono, FS_DATA, &es, 0.0);
    ui.text_v(FontId::Mono, FS_DATA, outer.right() - esw, under, t.muted, &es, 0.0);
    if let Some(f) = &frame {
        if let Some((img, opacity)) = &f.source {
            let id = app.source_image(renderer, img);
            let uv = cover_uv(img.width as f32, img.height as f32, aw / ah, app.doc.layers.iter().find_map(|l| match &l.kind {
                imago_doc::LayerKind::Ascii { settings } => Some(settings.y_align),
                _ => None,
            }).unwrap_or(0.3));
            ui.dl.image_uv(id, art, uv, [255, 255, 255, (opacity * 255.0) as u8]);
        }
        let clip = area.intersect(&art);
        let fonts = ui.fonts;
        let lh = fonts.line_height(FontId::Mono, fs);
        let base_off = (fs - lh) / 2.0 + fonts.ascent(FontId::Mono, fs);
        let c0 = (((clip.x - art.x) / cw).floor().max(0.0)) as u32;
        let c1 = (((clip.right() - art.x) / cw).ceil().max(0.0) as u32).min(f.grid.cols);
        let r0 = (((clip.y - art.y) / fs).floor().max(0.0)) as u32;
        let r1 = (((clip.bottom() - art.y) / fs).ceil().max(0.0) as u32).min(f.grid.rows);
        for row in r0..r1 {
            let base = art.y + row as f32 * fs + base_off;
            for col in c0..c1 {
                let cell = f.grid.get(col, row);
                if cell.ch != ' ' {
                    ui.dl.glyph(FontId::Mono, fs, cell.ch, art.x + col as f32 * cw, base, [cell.fg.r, cell.fg.g, cell.fg.b, 255]);
                }
            }
        }
    }
    if let Some((c, rr)) = app.hover_cell {
        if !matches!(app.tool, Tool::Select) {
            let n = if matches!(app.tool, Tool::Brush | Tool::Eraser | Tool::Paint) { app.brush_size.max(1) } else { 1 };
            let lo = (n as i32 - 1) / 2;
            let hx = art.x + (c as i32 - lo) as f32 * cw;
            let hy = art.y + (rr as i32 - lo) as f32 * fs;
            ui.dl.rect_stroke(Rect::new(hx, hy, cw * n as f32, fs * n as f32), 1.0, t.accent);
        }
    }
    if let Some(sel) = app.selection {
        let sr = Rect::new(art.x + sel.x as f32 * cw, art.y + sel.y as f32 * fs, sel.w as f32 * cw, sel.h as f32 * fs);
        ui.dl.rect(sr, [t.accent[0], t.accent[1], t.accent[2], 40]);
        // Borde punteado animado.
        let phase = (app.started.elapsed().as_millis() / 120 % 8) as f32;
        dashed(&mut ui.dl, sr, phase, t.accent);
    }
    if let (Tool::Text, Some((c, rr))) = (app.tool, app.text_at) {
        let blink = (app.started.elapsed().as_millis() / 500).is_multiple_of(2);
        if blink {
            ui.dl.rect(Rect::new(art.x + c as f32 * cw, art.y + (rr + 1) as f32 * fs - 2.0, cw, 2.0), t.accent);
        }
    }
    let cur = match (app.hover_cell, &frame) {
        (Some((c, rr)), Some(f)) => format!("celda {c},{rr} · «{}»", f.grid.get(c, rr).ch),
        _ => "celda —".to_string(),
    };
    ui.text_v(FontId::Mono, FS_DATA, area.x + 16.0, area.bottom() - 20.0, t.muted, &cur, 0.0);
    let zoom = format!("zoom {} %", (app.zoom * 100.0).round());
    let zw = ui.measure(FontId::Mono, FS_DATA, &zoom, 0.0);
    ui.text_v(FontId::Mono, FS_DATA, area.right() - 16.0 - zw, area.bottom() - 20.0, t.muted, &zoom, 0.0);
    // «Importar…» encima de todo, sobre la mesa, para que la lámina nunca lo tape.
    ui.dl.rect(br.pad(-6.0, 0.0, -6.0, 0.0), t.surf);
    ui.text_v(FontId::Ui, FS_UI, br.x, br.y + 11.0, t.text, label, 0.0);
    ui.dl.rect(Rect::new(br.x, br.bottom() - 3.0, iw, 1.0), if iresp.hovered { t.text } else { t.line });
    ui.dl.pop_clip();
}

/// Rectángulo con borde de trazos (selección).
fn dashed(dl: &mut imago_render::DrawList, r: Rect, phase: f32, c: imago_render::Color) {
    let (dash, gap) = (4.0, 4.0);
    let step = dash + gap;
    let mut edge = |x0: f32, y0: f32, len: f32, horiz: bool| {
        let mut s = -phase;
        while s < len {
            let a = s.max(0.0);
            let b = (s + dash).min(len);
            if b > a {
                let rr = if horiz { Rect::new(x0 + a, y0, b - a, 1.0) } else { Rect::new(x0, y0 + a, 1.0, b - a) };
                dl.rect(rr, c);
            }
            s += step;
        }
    };
    edge(r.x, r.y, r.w, true);
    edge(r.x, r.bottom() - 1.0, r.w, true);
    edge(r.x, r.y, r.h, false);
    edge(r.right() - 1.0, r.y, r.h, false);
}

/// Coordenadas de textura del recorte "cover" (igual que la conversión): centrado en X, `y_align` en Y.
fn cover_uv(iw: f32, ih: f32, aspect: f32, y_align: f32) -> [f32; 4] {
    if iw / ih > aspect {
        let cw = ih * aspect;
        let x0 = (iw - cw) / 2.0;
        [x0 / iw, 0.0, (x0 + cw) / iw, 1.0]
    } else {
        let ch = iw / aspect;
        let y0 = (ih - ch) * y_align.clamp(0.0, 1.0);
        [0.0, y0 / ih, 1.0, (y0 + ch) / ih]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plate_label_strips_extension() {
        assert_eq!(plate_label("cigarra.imago"), "LÁMINA 01 · cigarra");
        assert_eq!(plate_label("sin título"), "LÁMINA 01 · sin título");
    }

    #[test]
    fn import_click_wins_over_canvas() {
        let fonts = imago_render::Fonts::load();
        let mut st = imago_ui::UiState::default();
        let area = Rect::new(0.0, 0.0, 800.0, 600.0);
        let br = Rect::new(650.0, 8.0, 130.0, 24.0);
        let mut clicked = false;
        for inp in [
            imago_ui::Input { mouse: (700.0, 20.0), pressed: true, down: true, ..Default::default() },
            imago_ui::Input { mouse: (700.0, 20.0), released: true, ..Default::default() },
        ] {
            let mut ui = Ui::begin(&fonts, imago_ui::theme("especimen"), &inp, &mut st, (800.0, 600.0));
            let (imp, canvas) = pointer_targets(&mut ui, area, br);
            assert!(!canvas.pressed && !canvas.hovered, "el lienzo no recibe la pulsación sobre «Importar»");
            clicked |= imp.clicked;
            ui.end();
        }
        assert!(clicked);
    }
}
