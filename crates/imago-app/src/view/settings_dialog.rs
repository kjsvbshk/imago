use super::wrap;
use crate::brand::contain;
use crate::state::App;
use imago_render::{hex, with_alpha, FontId, Rect};
use imago_ui::{
    style::{FS_DATA, FS_LABEL, FS_SECTION, FS_UI, SP},
    Ui, THEMES,
};

const TABS: [&str; 6] = ["Apariencia", "Lienzo", "Video", "Atajos de teclado", "Rendimiento · GPU", "Exportación"];
const SCALES: [f32; 4] = [0.9, 1.0, 1.1, 1.25];

pub fn draw(app: &mut App, ui: &mut Ui, full: Rect) {
    let t = ui.t;
    // Velo: bloquea el editor y cierra al hacer clic fuera del diálogo.
    ui.dl.rect(full, with_alpha([0, 0, 0, 255], 0.6));
    let d = full.centered(900.0, 640.0);
    let d = Rect::new(d.x.round(), d.y.round(), d.w, d.h);
    if ui.input.pressed && !d.contains(ui.input.mouse.0, ui.input.mouse.1) && !ui.state.any_popup() {
        app.settings_open = false;
        app.settings.save();
        return;
    }
    // Diálogo: título serif arriba, pestañas a la izquierda, «Cerrar» al pie.
    ui.dl.rect(d, t.panel);
    let (header, rest) = d.cut_top(56.0);
    let (mid, footer) = (Rect::new(rest.x, rest.y, rest.w, rest.h - 64.0), Rect::new(rest.x, rest.bottom() - 64.0, rest.w, 64.0));
    ui.dialog_title(header.x + 24.0, header.y + header.h / 2.0, "Ajustes");
    ui.dl.rect(Rect::new(d.x, header.bottom() - 1.0, d.w, 1.0), t.line);
    ui.dl.rect(Rect::new(d.x, footer.y, d.w, 1.0), t.line);
    let close = Rect::new(footer.right() - 32.0 - 104.0, footer.y + 14.0, 104.0, 36.0);
    if ui.button_primary("settings.close", close, "Cerrar").clicked {
        app.settings_open = false;
        app.settings.save();
    }
    let (nav, content) = mid.cut_left(210.0);
    ui.dl.push_clip(d.inset(1.0));
    ui.dl.rect(Rect::new(nav.right() - 1.0, nav.y, 1.0, nav.h), t.line);
    let mut y = nav.y + 18.0;
    for (i, tab) in TABS.iter().enumerate() {
        let row = Rect::new(nav.x, y, nav.w - 1.0, 33.0);
        let resp = ui.interact(&format!("tab.{i}"), row);
        let on = app.settings_tab == i;
        if on {
            ui.dl.rect(Rect::new(row.x, row.y, 2.0, row.h), t.accent);
        } else if resp.hovered {
            ui.dl.rect(row, t.sel);
        }
        ui.text_v(FontId::Ui, FS_UI, row.x + 24.0, row.y + 16.5, if on || resp.hovered { t.text } else { t.muted }, tab, 0.0);
        if resp.clicked {
            app.settings_tab = i;
        }
        y += 33.0;
    }
    // Firma de marca.
    let bx = nav.x + 24.0;
    let bw = nav.w - 48.0;
    let img_h = bw * 212.0 / 478.0;
    let block_h = img_h + 22.0 + 10.0 + 20.0 + 10.0 + 12.0 + 10.0 + 13.0;
    let mut by = nav.bottom() - 18.0 - block_h;
    let cbox = Rect::new(bx, by, bw, img_h + 22.0);
    ui.dl.rect(cbox, hex(0x101110));
    ui.dl.rect_stroke(cbox, 1.0, t.line);
    if let Some((id, w, h)) = app.cicada {
        ui.dl.image(id, contain(cbox.inset(11.0), w, h), [255, 255, 255, 255]);
    }
    by = cbox.bottom() + 10.0;
    ui.text_v(FontId::Mono, 16.0, bx, by + 10.0, t.text, "IMAGO", 0.3);
    by += 30.0;
    ui.text_v(FontId::Mono, 9.0, bx, by + 6.0, t.muted, "THE ART OF TRANSFORMATION.", 0.14);
    by += 22.0;
    ui.text_v(FontId::Mono, 10.0, bx, by + 6.5, t.muted, &format!("v{} · build 2026.12", env!("CARGO_PKG_VERSION").trim_end_matches(".0")), 0.0);

    // Contenido.
    let c = content.pad(32.0, 22.0, 32.0, 18.0);
    let title = if app.settings_tab == 0 { "Tema de la interfaz" } else { TABS[app.settings_tab] };
    ui.text_v(FontId::Serif, FS_SECTION, c.x, c.y + 10.0, t.text, title, 0.0);
    let body = Rect::new(c.x, c.y + 28.0, c.w, c.h - 28.0);
    match app.settings_tab {
        0 => appearance(app, ui, body),
        1 => canvas_tab(app, ui, body),
        2 => video_tab(app, ui, body),
        3 => shortcuts_tab(ui, body),
        4 => gpu_tab(app, ui, body),
        _ => export_tab(app, ui, body),
    }
    ui.dl.pop_clip();
    ui.dl.rect_stroke(d, 1.0, t.line);
}

/// Etiqueta de campo: Inter 11 atenuado, en tipo oración («RUTA DE FFMPEG» → «Ruta de ffmpeg»).
fn label_row(ui: &mut Ui, x: f32, y: f32, s: &str) {
    let lower = s.to_lowercase();
    let mut cs = lower.chars();
    let text: String = cs.next().map(|c| c.to_uppercase().chain(cs).collect()).unwrap_or_default();
    let muted = ui.t.muted;
    ui.text_v(FontId::Ui, FS_LABEL, x, y + 6.0, muted, &text, 0.0);
}

fn appearance(app: &mut App, ui: &mut Ui, b: Rect) {
    let t = ui.t;
    ui.text_v(FontId::Ui, FS_LABEL, b.x, b.y + 6.0, t.muted, "El lienzo conserva sus propios colores.", 0.0);
    // Lista de temas: nombre, descripción y cinco muestras; se desplaza con la rueda si no cabe.
    let fonts_h = 18.0 + 32.0 + SP[4];
    let list = Rect::new(b.x - 12.0, b.y + 12.0 + SP[2], b.w + 12.0, b.h - 12.0 - SP[2] - fonts_h - SP[3]);
    let row_h = 46.0;
    let max_scroll = (THEMES.len() as f32 * row_h - list.h).max(0.0);
    if ui.hover(list) && ui.input.wheel != 0.0 {
        app.theme_scroll -= ui.input.wheel * row_h;
    }
    app.theme_scroll = app.theme_scroll.clamp(0.0, max_scroll);
    ui.dl.push_clip(list);
    for (i, th) in THEMES.iter().enumerate() {
        let r = Rect::new(list.x, list.y + i as f32 * row_h - app.theme_scroll, list.w, row_h - 2.0);
        if r.bottom() < list.y || r.y > list.bottom() {
            continue;
        }
        let on = th.id == t.id;
        let resp = ui.interact(&format!("theme.{}", th.id), r);
        if on || resp.hovered {
            ui.dl.rect(r, t.sel);
        }
        if on {
            ui.dl.rect(Rect::new(r.x, r.y, 2.0, r.h), t.accent);
        }
        let cy = r.y + r.h / 2.0;
        ui.text_v(FontId::UiMedium, FS_UI, r.x + 12.0, cy - 7.0, t.text, th.name, 0.0);
        ui.text_v(FontId::Ui, FS_LABEL, r.x + 12.0, cy + 9.0, t.muted, th.desc, 0.0);
        for (k, c) in [th.bg, th.panel, th.text, th.accent, th.special].iter().enumerate() {
            let sw = Rect::new(r.right() - 12.0 - (5 - k) as f32 * 16.0, cy - 7.0, 14.0, 14.0);
            ui.dl.rect(sw, *c);
            ui.dl.rect_stroke(sw, 1.0, with_alpha(t.line, 1.0));
        }
        if resp.clicked {
            app.settings.theme = th.id.to_string();
            app.settings.save();
        }
    }
    ui.dl.pop_clip();
    let y = b.bottom() - fonts_h;
    let colw = (b.w - 20.0) / 3.0;
    let fields: [(&str, Vec<String>, usize, FontId); 3] = [
        ("FUENTE DE INTERFAZ", vec!["Inter".into()], 0, FontId::Ui),
        ("FUENTE ARTÍSTICA", vec!["JetBrains Mono".into()], 0, FontId::Mono),
        (
            "ESCALA",
            SCALES.iter().map(|s| format!("{} %", (s * 100.0).round())).collect(),
            SCALES.iter().position(|s| (s - app.settings.ui_scale).abs() < 0.01).unwrap_or(1),
            FontId::Ui,
        ),
    ];
    for (i, (label, opts, sel, font)) in fields.iter().enumerate() {
        let x = b.x + i as f32 * (colw + 10.0);
        label_row(ui, x, y, label);
        let refs: Vec<&str> = opts.iter().map(|s| s.as_str()).collect();
        if let Some(k) = ui.dropdown_styled(&format!("ap.{i}"), Rect::new(x, y + 18.0, colw, 32.0), &refs, *sel, *font, FS_DATA + 1.0) {
            if i == 2 {
                app.settings.ui_scale = SCALES[k];
                app.settings.save();
            }
        }
    }
}

/// Fila de opciones: devuelve la elegida si se pulsó.
fn choice_row<T: Copy + PartialEq>(ui: &mut Ui, id: &str, b: Rect, y: f32, opts: &[(String, T)], current: T) -> Option<T> {
    let t = ui.t;
    let n = opts.len() as f32;
    let bw = (b.w - (n - 1.0) * 8.0) / n;
    let mut picked = None;
    for (i, (label, v)) in opts.iter().enumerate() {
        let r = Rect::new(b.x + i as f32 * (bw + 8.0), y + 18.0, bw, 32.0);
        let on = *v == current;
        if ui.button_styled(&format!("{id}.{i}"), r, label, None, if on { t.accent } else { t.text }, if on { t.accent } else { t.line }, FontId::Mono, 11.0).clicked {
            picked = Some(*v);
        }
    }
    picked
}

fn video_tab(app: &mut App, ui: &mut Ui, b: Rect) {
    let t = ui.t;
    let mut y = b.y;
    let video = app.doc.kind == imago_doc::DocKind::Video;
    if video {
        label_row(ui, b.x, y, "ESTE VIDEO · CUADROS POR SEGUNDO (LA DURACIÓN SE CONSERVA)");
        let opts: Vec<(String, u32)> = [8u32, 12, 15, 24, 30, 60].iter().map(|f| (format!("{f} fps"), *f)).collect();
        if let Some(f) = choice_row(ui, "vfps", b, y, &opts, app.doc.timeline.fps) {
            app.set_fps(f);
        }
        y += 70.0;
        label_row(ui, b.x, y, &format!("ESTE VIDEO · DURACIÓN (AHORA {:.1} S · {} CUADROS)", app.seconds(), app.doc.timeline.frames));
        let cur = app.seconds();
        let opts: Vec<(String, f32)> = [2.0f32, 5.0, 10.0, 15.0, 30.0, 60.0].iter().map(|s| (format!("{s} s"), *s)).collect();
        let cur = opts.iter().map(|o| o.1).find(|s| (s - cur).abs() < 0.05).unwrap_or(-1.0);
        if let Some(s) = choice_row(ui, "vdur", b, y, &opts, cur) {
            app.set_seconds(s);
        }
        y += 70.0;
    } else {
        ui.text_v(FontId::Ui, 12.0, b.x, y + 8.0, t.muted, "Este documento es una imagen: crea un video en Archivo › Nuevo para animar.", 0.0);
        y += 34.0;
    }
    label_row(ui, b.x, y, "AL IMPORTAR · CUADROS POR SEGUNDO MÁXIMOS");
    let opts: Vec<(String, u32)> = [12u32, 15, 24, 30, 60].iter().map(|f| (format!("{f} fps"), *f)).collect();
    if let Some(f) = choice_row(ui, "ifps", b, y, &opts, app.settings.import_fps) {
        app.settings.import_fps = f;
        app.settings.save();
    }
    y += 70.0;
    label_row(ui, b.x, y, "AL IMPORTAR · DURACIÓN MÁXIMA");
    let opts: Vec<(String, u32)> = [10u32, 15, 30, 45, 60].iter().map(|s| (format!("{s} s"), *s)).collect();
    if let Some(s) = choice_row(ui, "isec", b, y, &opts, app.settings.import_seconds) {
        app.settings.import_seconds = s;
        app.settings.save();
    }
    y += 62.0;
    let frames = crate::state::media_frames(&app.settings);
    // Cuadro de 360 px de lado mayor en 16:9 ≈ 0,22 MB.
    let mb = frames as f32 * 0.22;
    ui.text_v(FontId::Ui, 12.0, b.x, y, t.muted, &format!("Hasta {frames} cuadros por video (≈ {mb:.0} MB de memoria)."), 0.0);
    ui.text_v(FontId::Ui, 12.0, b.x, y + 18.0, t.muted, "Los videos más rápidos se aligeran; los más largos se cortan y se avisa.", 0.0);
}

fn canvas_tab(app: &mut App, ui: &mut Ui, b: Rect) {
    let t = ui.t;
    let mut y = b.y;
    label_row(ui, b.x, y, "PROPORCIÓN DEL LIENZO");
    let aspects = [("1:1", 1.0f32), ("4:5", 0.8), ("6:5", 1.2), ("16:9", 16.0 / 9.0), ("9:16", 9.0 / 16.0)];
    let bw = (b.w - 4.0 * 8.0) / 5.0;
    for (i, (label, a)) in aspects.iter().enumerate() {
        let r = Rect::new(b.x + i as f32 * (bw + 8.0), y + 18.0, bw, 32.0);
        let on = (app.doc.aspect - a).abs() < 0.01;
        if ui.button_styled(&format!("asp.{i}"), r, label, None, if on { t.accent } else { t.text }, if on { t.accent } else { t.line }, FontId::Mono, 11.0).clicked {
            let a = *a;
            app.change(|ap| {
                ap.doc.aspect = a;
                let cols = ap.doc.cols;
                ap.doc.set_cols(cols, ap.cell_aspect);
            });
        }
    }
    y += 70.0;
    label_row(ui, b.x, y, "RAMPA PROPIA (DE MENOS A MÁS TINTA; SE CALIBRA AL APLICAR)");
    let field = Rect::new(b.x, y + 18.0, b.w - 120.0, 32.0);
    let mut s = std::mem::take(&mut app.custom_ramp);
    ui.text_field("ramp.custom", field, &mut s);
    app.custom_ramp = s;
    if ui.button("ramp.apply", Rect::new(field.right() + 10.0, field.y, 110.0, 32.0), "Aplicar").clicked {
        match app.apply_custom_ramp() {
            Ok(()) => app.ok("rampa aplicada"),
            Err(e) => app.err(e),
        }
    }
    y += 70.0;
    label_row(ui, b.x, y, "COLUMNAS POR DEFECTO EN DOCUMENTOS NUEVOS");
    let mut c = app.settings.default_cols as f32;
    let sr = Rect::new(b.x - 8.0, y + 22.0, b.w * 0.6, 16.0);
    if ui.slider("defcols", sr, &mut c, 40.0, 240.0, 2.0) {
        app.settings.default_cols = c as u32;
    }
    ui.text_v(FontId::Mono, 12.0, sr.right() + 12.0, sr.y + 8.0, t.accent, &format!("{}", app.settings.default_cols), 0.0);
}

fn shortcuts_tab(ui: &mut Ui, b: Rect) {
    // La misma tabla que el panel de atajos (? · F1), en dos columnas compactas.
    let t = ui.t;
    let rows: Vec<&super::shortcuts::Row> = super::shortcuts::SHORTCUTS.iter().collect();
    let half = rows.len().div_ceil(2);
    let colw = (b.w - 24.0) / 2.0;
    ui.dl.push_clip(b);
    for (i, r) in rows.iter().enumerate() {
        let x = b.x + if i < half { 0.0 } else { colw + 24.0 };
        let y = b.y + (i % half) as f32 * 22.0;
        ui.dl.rect(Rect::new(x, y + 21.0, colw, 1.0), t.line);
        ui.dl.push_clip(Rect::new(x, y, colw - 112.0, 22.0));
        ui.text_v(FontId::Ui, 11.0, x, y + 11.0, if r.video { t.muted } else { t.text }, r.desc, 0.0);
        ui.dl.pop_clip();
        let kw = ui.measure(FontId::Mono, 10.0, r.keys, 0.0);
        ui.text_v(FontId::Mono, 10.0, x + colw - kw, y + 11.0, t.muted, r.keys, 0.0);
    }
    ui.dl.pop_clip();
}

fn gpu_tab(app: &mut App, ui: &mut Ui, b: Rect) {
    let t = ui.t;
    let rows = [
        ("Adaptador", if app.adapter.is_empty() { "—".to_string() } else { app.adapter.clone() }),
        ("API", "wgpu · DirectX 12 / Vulkan".to_string()),
        ("Antialias de formas", "MSAA 4×".to_string()),
        ("Composición del fotograma", format!("{:.2} ms", app.render_ms)),
        ("Celdas en el lienzo", format!("{} × {} = {}", app.doc.cols, app.doc.rows, app.doc.cols * app.doc.rows)),
    ];
    for (i, (a, v)) in rows.iter().enumerate() {
        let y = b.y + i as f32 * 34.0;
        ui.dl.rect(Rect::new(b.x, y + 33.0, b.w, 1.0), t.line);
        ui.text_v(FontId::Ui, 12.0, b.x, y + 17.0, t.text, a, 0.0);
        let vw = ui.measure(FontId::Mono, 11.0, v, 0.0);
        ui.text_v(FontId::Mono, 11.0, b.right() - vw, y + 17.0, t.muted, v, 0.0);
    }
}

fn export_tab(app: &mut App, ui: &mut Ui, b: Rect) {
    let t = ui.t;
    label_row(ui, b.x, b.y, "RUTA DE FFMPEG (VACÍO = BUSCAR EN EL PATH)");
    let field = Rect::new(b.x, b.y + 18.0, b.w, 32.0);
    let mut s = std::mem::take(&mut app.settings.ffmpeg_path);
    if ui.text_field("ffmpeg", field, &mut s) {
        app.settings.save();
    }
    app.settings.ffmpeg_path = s;
    let found = app.settings.ffmpeg();
    let msg = match &found {
        Some(p) => format!("● ffmpeg encontrado: {}", p.display()),
        None => "○ ffmpeg no encontrado — MP4 e importar video no estarán disponibles; la secuencia PNG siempre funciona.".to_string(),
    };
    for (i, l) in wrap(ui.fonts, FontId::Mono, 11.0, &msg, b.w).iter().enumerate() {
        ui.text_v(FontId::Mono, 11.0, b.x, field.bottom() + 16.0 + i as f32 * 16.0, if found.is_some() { t.accent } else { t.muted }, l, 0.0);
    }
    let y = field.bottom() + 70.0;
    label_row(ui, b.x, y, "TAMAÑO DE FUENTE DE EXPORTACIÓN");
    let opts: Vec<String> = super::right::EXPORT_PX.iter().map(|p| format!("{p} px")).collect();
    let refs: Vec<&str> = opts.iter().map(|s| s.as_str()).collect();
    let cur = super::right::EXPORT_PX.iter().position(|p| *p == app.settings.export_px).unwrap_or(1);
    if let Some(i) = ui.dropdown_styled("exp.px", Rect::new(b.x, y + 18.0, 200.0, 32.0), &refs, cur, FontId::Mono, 12.0) {
        app.settings.export_px = super::right::EXPORT_PX[i];
        app.settings.save();
    }
    let (w, h) = crate::export::export_size(&app.doc, app.settings.export_px);
    ui.text_v(FontId::Mono, 11.0, b.x + 216.0, y + 34.0, t.muted, &format!("→ {w} × {h} px por fotograma"), 0.0);
}
