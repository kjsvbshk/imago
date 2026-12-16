use super::wrap;
use crate::brand::contain;
use crate::state::App;
use imago_render::{hex, with_alpha, FontId, Rect};
use imago_ui::{Icon, Ui, THEMES};

const TABS: [&str; 5] = ["Apariencia", "Lienzo", "Atajos de teclado", "Rendimiento · GPU", "Exportación"];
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
    ui.dl.round_rect(Rect::new(d.x, d.y + 24.0, d.w, d.h), 10.0, with_alpha([0, 0, 0, 255], 0.35));
    ui.dl.round_rect(d, 6.0, t.panel);
    let (nav, content) = d.cut_left(210.0);
    ui.dl.push_clip(d.inset(1.0));
    ui.dl.rect(nav, t.bg);
    ui.dl.rect(Rect::new(nav.right() - 1.0, nav.y, 1.0, nav.h), t.line);
    ui.section(nav.x + 18.0, nav.y + 18.0 + 6.0, "AJUSTES");
    let mut y = nav.y + 18.0 + 12.0 + 14.0;
    for (i, tab) in TABS.iter().enumerate() {
        let row = Rect::new(nav.x, y, nav.w - 1.0, 33.0);
        let resp = ui.interact(&format!("tab.{i}"), row);
        let on = app.settings_tab == i;
        if on {
            ui.dl.rect(row, t.sel);
            ui.dl.rect(Rect::new(row.x, row.y, 2.0, row.h), t.accent);
        } else if resp.hovered {
            ui.dl.rect(row, t.sel);
        }
        ui.text_v(if on { FontId::UiMedium } else { FontId::Ui }, 12.0, row.x + 18.0, row.y + 16.5, if on { t.text } else { t.muted }, tab, 0.0);
        if resp.clicked {
            app.settings_tab = i;
        }
        y += 33.0;
    }
    // Firma de marca.
    let bx = nav.x + 18.0;
    let bw = nav.w - 36.0;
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
    let c = content.pad(26.0, 22.0, 26.0, 22.0);
    ui.text_v(FontId::UiSemi, 18.0, c.x, c.y + 16.0, t.text, TABS[app.settings_tab], 0.0);
    let close = Rect::new(c.right() - 32.0, c.y, 32.0, 32.0);
    if ui.icon_button("settings.close", close, Icon::Close, 14.0, false, true).clicked {
        app.settings_open = false;
        app.settings.save();
    }
    let body = Rect::new(c.x, c.y + 32.0 + 18.0, c.w, c.h - 50.0);
    match app.settings_tab {
        0 => appearance(app, ui, body),
        1 => canvas_tab(app, ui, body),
        2 => shortcuts_tab(ui, body),
        3 => gpu_tab(app, ui, body),
        _ => export_tab(app, ui, body),
    }
    ui.dl.pop_clip();
    ui.dl.round_rect_stroke(d, 6.0, 1.0, t.line);
}

fn label_row(ui: &mut Ui, x: f32, y: f32, s: &str) {
    ui.section(x, y + 6.0, s);
}

fn appearance(app: &mut App, ui: &mut Ui, b: Rect) {
    let t = ui.t;
    label_row(ui, b.x, b.y, "TEMA DE LA INTERFAZ");
    let note = "El lienzo conserva sus propios colores.";
    let nw = ui.measure(FontId::Ui, 11.0, note, 0.0);
    ui.text_v(FontId::Ui, 11.0, b.right() - nw, b.y + 6.0, t.muted, note, 0.0);
    let gy = b.y + 12.0 + 12.0;
    let cw = (b.w - 20.0) / 3.0;
    let ch = 108.0;
    for (i, th) in THEMES.iter().enumerate() {
        let r = Rect::new(b.x + (i % 3) as f32 * (cw + 10.0), gy + (i / 3) as f32 * (ch + 10.0), cw, ch);
        let on = th.id == t.id;
        let resp = ui.interact(&format!("theme.{}", th.id), r);
        ui.dl.round_rect(r, 5.0, if resp.hovered && !on { t.sel } else { t.bg });
        ui.dl.round_rect_stroke(r, 5.0, 1.0, if on { t.accent } else { t.line });
        let p = Rect::new(r.x + 8.0, r.y + 8.0, r.w - 16.0, 50.0);
        ui.dl.round_rect(p, 3.0, th.bg);
        let (side, main) = p.cut_left(p.w * 0.34);
        ui.dl.rect(side.inset(1.0), th.panel);
        for (k, frac) in [0.8f32, 0.6, 0.7].iter().enumerate() {
            let c = if k == 0 { th.text } else { th.muted };
            ui.dl.rect(Rect::new(side.x + 6.0, side.y + 7.0 + k as f32 * 7.0, (side.w - 12.0) * frac, 3.0), c);
        }
        ui.dl.text(ui.fonts, FontId::Mono, 9.0, main.x + 7.0, main.y + 6.0, th.text, ".:-=+*#@");
        ui.dl.round_rect(Rect::new(main.x + 7.0, main.bottom() - 15.0, 22.0, 8.0), 2.0, th.accent);
        ui.dl.rect(Rect::new(main.x + 33.0, main.bottom() - 12.0, main.w - 40.0, 2.0), th.line);
        ui.dl.round_rect_stroke(p, 3.0, 1.0, th.line);
        ui.text_v(FontId::UiSemi, 12.0, r.x + 8.0, p.bottom() + 6.0 + 7.5, t.text, th.name, 0.0);
        if on {
            let a = "● activo";
            let aw = ui.measure(FontId::Mono, 10.0, a, 0.0);
            ui.text_v(FontId::Mono, 10.0, r.right() - 8.0 - aw, p.bottom() + 6.0 + 7.5, t.accent, a, 0.0);
        }
        ui.text_v(FontId::Ui, 11.0, r.x + 8.0, p.bottom() + 6.0 + 15.0 + 6.0 + 7.0, t.muted, th.desc, 0.0);
        if resp.clicked {
            app.settings.theme = th.id.to_string();
            app.settings.save();
        }
    }
    let y = gy + 3.0 * ch + 20.0 + 20.0;
    ui.dl.rect(Rect::new(b.x, y, b.w, 1.0), t.line);
    let y = y + 17.0;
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
        if let Some(k) = ui.dropdown_styled(&format!("ap.{i}"), Rect::new(x, y + 18.0, colw, 32.0), &refs, *sel, *font, 12.0) {
            if i == 2 {
                app.settings.ui_scale = SCALES[k];
                app.settings.save();
            }
        }
    }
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
    label_row(ui, b.x, y, "DURACIÓN DE LA ANIMACIÓN");
    let durs = [48u32, 72, 120, 240];
    for (i, n) in durs.iter().enumerate() {
        let r = Rect::new(b.x + i as f32 * (bw + 8.0), y + 18.0, bw, 32.0);
        let on = app.doc.timeline.frames == *n;
        if ui.button_styled(&format!("dur.{i}"), r, &format!("{n} f"), None, if on { t.accent } else { t.text }, if on { t.accent } else { t.line }, FontId::Mono, 11.0).clicked {
            let n = *n;
            app.change(|a| a.doc.timeline.frames = n);
            app.set_frame(app.frame as i64);
        }
    }
    let fpss = [12u32, 24, 30];
    y += 70.0;
    label_row(ui, b.x, y, "FOTOGRAMAS POR SEGUNDO");
    for (i, f) in fpss.iter().enumerate() {
        let r = Rect::new(b.x + i as f32 * (bw + 8.0), y + 18.0, bw, 32.0);
        let on = app.doc.timeline.fps == *f;
        if ui.button_styled(&format!("fps.{i}"), r, &format!("{f} fps"), None, if on { t.accent } else { t.text }, if on { t.accent } else { t.line }, FontId::Mono, 11.0).clicked {
            let f = *f;
            app.change(|a| a.doc.timeline.fps = f);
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
    let t = ui.t;
    let rows = [
        ("Seleccionar / mover lienzo", "V"),
        ("Pincel de caracteres", "B"),
        ("Borrador", "E"),
        ("Relleno", "G"),
        ("Texto", "T"),
        ("Cuentagotas", "I"),
        ("Reproducir / pausar", "Espacio"),
        ("Fotograma anterior / siguiente", "← / →"),
        ("Inicio / fin", "Inicio / Fin"),
        ("Restablecer zoom", "0"),
        ("Deshacer / rehacer", "Ctrl+Z / Ctrl+Shift+Z"),
        ("Nuevo · Abrir · Guardar", "Ctrl+N · Ctrl+O · Ctrl+S"),
        ("Importar imagen", "Ctrl+I"),
        ("Exportar en el formato elegido", "Ctrl+E"),
        ("Ajustes", "Ctrl+,"),
        ("Zoom del lienzo", "Rueda"),
        ("Mover el lienzo", "Botón central"),
    ];
    for (i, (a, k)) in rows.iter().enumerate() {
        let y = b.y + i as f32 * 28.0;
        ui.dl.rect(Rect::new(b.x, y + 27.0, b.w, 1.0), t.line);
        ui.text_v(FontId::Ui, 12.0, b.x, y + 14.0, t.text, a, 0.0);
        let kw = ui.measure(FontId::Mono, 11.0, k, 0.0);
        ui.text_v(FontId::Mono, 11.0, b.right() - kw, y + 14.0, t.muted, k, 0.0);
    }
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
