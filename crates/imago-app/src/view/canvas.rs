use super::border;
use crate::state::{App, Tool};
use imago_doc::DocKind;
use imago_render::{hex, FontId, Rect, Renderer};
use imago_ui::{Cursor, Icon, Ui};

pub fn draw(app: &mut App, ui: &mut Ui, r: Rect, renderer: &mut Renderer) {
    let t = ui.t;
    ui.dl.rect(r, t.surf);
    let (bar, area) = r.cut_top(36.0);
    ui.dl.rect(bar, t.bg);
    border(&mut ui.dl, bar, t.line, [false, false, false, true]);

    // Tipo de editor e importación.
    let (icon, kind) = match app.doc.kind {
        DocKind::Image => (Icon::Image, "Editor de imagen"),
        DocKind::Video => (Icon::Video, "Editor de video"),
    };
    Icon::draw(icon, &mut ui.dl, Rect::new(bar.x + 10.0, bar.y, 24.0, bar.h), 16.0, t.text);
    let kx = bar.x + 38.0 + ui.text_v(FontId::UiMedium, 12.0, bar.x + 38.0, bar.y + 18.0, t.text, kind, 0.0);
    let label = if app.doc.kind == DocKind::Video { "Importar video o GIF…" } else { "Importar imagen…" };
    let w = ui.measure(FontId::UiMedium, 12.0, label, 0.0) + 24.0;
    let br = Rect::new(kx + 14.0, bar.y + 5.0, w, 26.0);
    if ui.button_styled("canvas.import", br, label, None, t.text, t.line, FontId::UiMedium, 12.0).clicked {
        app.dlg_import();
    }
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

    let info = format!("{}×{} celdas · zoom {}%", app.doc.cols, app.doc.rows, (app.zoom * 100.0).round());
    let iw = ui.measure(FontId::Mono, 11.0, &info, 0.0);
    ui.text_v(FontId::Mono, 11.0, bar.right() - 14.0 - iw, bar.y + 18.0, t.muted, &info, 0.0);

    // Interacción.
    let resp = ui.interact("canvas", area);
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
    let label = {
        let (w, h) = crate::export::export_size(&app.doc, app.settings.export_px);
        format!("LIENZO / {w} × {h}")
    };
    ui.text_v(FontId::Mono, 10.0, area.x + 16.0, area.y + 14.0 + 6.0, t.muted, &label, 0.14);
    let frame = app.current.clone();
    let bg = frame.as_ref().map(|f| [f.background.r, f.background.g, f.background.b, 255]).unwrap_or(hex(0x101110));
    let outer = Rect::new(art.x - 19.0, art.y - 19.0, art.w + 38.0, art.h + 38.0);
    ui.dl.rect(outer, bg);
    ui.dl.rect_stroke(outer, 1.0, t.line);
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
        (Some((c, rr)), Some(f)) => format!("cursor {c:03}:{rr:03} · «{}»", f.grid.get(c, rr).ch),
        _ => "cursor —:— · «»".to_string(),
    };
    let cwid = ui.measure(FontId::Mono, 10.0, &cur, 0.0);
    ui.text_v(FontId::Mono, 10.0, area.right() - 16.0 - cwid, area.bottom() - 14.0 - 6.0, t.muted, &cur, 0.0);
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
