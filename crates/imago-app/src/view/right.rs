use super::border;
use crate::state::{App, ExportFmt, Mode};
use imago_doc::{Ease, LayerKind, Param};
use imago_render::{hex, FontId, Rect};
use imago_ui::Ui;

pub const EXPORT_PX: [u32; 6] = [10, 12, 14, 16, 20, 24];

/// Cambia un parámetro: si está animado escribe una clave en el fotograma actual (auto-clave); si no, el valor base.
pub fn set_param(app: &mut App, p: Param, v: f32) {
    if let Some(track) = app.doc.timeline.track(p) {
        let ease = track.keys.iter().find(|k| k.frame <= app.frame).or(track.keys.first()).map(|k| k.ease).unwrap_or(Ease::Smooth);
        let f = app.frame;
        app.doc.timeline.set_key(p, f, v, ease);
    } else {
        for l in &mut app.doc.layers {
            match (&mut l.kind, p) {
                (LayerKind::Ascii { settings }, Param::Gamma) => settings.gamma = v,
                (LayerKind::Ascii { settings }, Param::Contrast) => settings.contrast = v,
                (LayerKind::Ascii { settings }, Param::Saturation) => settings.saturation = v,
                (LayerKind::Generative { planet }, Param::Gamma) => planet.gamma = v,
                (LayerKind::Generative { planet }, Param::LightAngle) => planet.light_angle = v,
                (LayerKind::Generative { planet }, Param::Grain) => planet.grain = v,
                (LayerKind::Generative { planet }, Param::Seed) => planet.seed = v.max(0.0) as u32,
                _ => {}
            }
        }
    }
    app.edited = true;
}

#[allow(clippy::too_many_arguments)]
fn slider_group(app: &mut App, ui: &mut Ui, x: f32, y: f32, w: f32, label: &str, value: &str, v: &mut f32, range: (f32, f32, f32)) -> bool {
    let t = ui.t;
    ui.text_v(FontId::Ui, 12.0, x, y + 7.5, t.text, label, 0.0);
    let vw = ui.measure(FontId::Mono, 12.0, value, 0.0);
    ui.text_v(FontId::Mono, 12.0, x + w - vw, y + 7.5, t.accent, value, 0.0);
    let sr = Rect::new(x - 8.0, y + 23.0, w + 16.0, 16.0);
    let changed = ui.slider(&format!("sl.{label}"), sr, v, range.0, range.1, range.2);
    if ui.hover(sr) {
        app.hint = Some(format!("{label}: arrastra o usa la rueda"));
    }
    changed
}

pub fn draw(app: &mut App, ui: &mut Ui, r: Rect) {
    let t = ui.t;
    ui.dl.rect(r, t.panel);
    border(&mut ui.dl, r, t.line, [true, false, false, false]);
    let x = r.x + 18.0;
    let w = r.w - 36.0;
    ui.section(x, r.y + 20.0, "03 — PARÁMETROS");
    let mut y = r.y + 38.0;

    // Columnas.
    let mut cols = app.doc.cols as f32;
    if slider_group(app, ui, x, y, w, "Columnas", &app.doc.cols.to_string(), &mut cols, (40.0, 240.0, 2.0)) {
        app.set_cols(cols as u32);
    }
    y += 55.0;
    let gen = app.mode == Mode::Gen;
    let mut g = app.param_value(Param::Gamma);
    if slider_group(app, ui, x, y, w, "Gamma", &format!("{g:.2}"), &mut g, (0.4, 2.0, 0.05)) {
        set_param(app, Param::Gamma, g);
    }
    y += 55.0;
    if gen {
        let mut a = app.param_value(Param::LightAngle).rem_euclid(360.0);
        if slider_group(app, ui, x, y, w, "Luz · ángulo", &format!("{}°", a.round()), &mut a, (0.0, 360.0, 1.0)) {
            set_param(app, Param::LightAngle, a);
        }
        y += 55.0;
        let mut gr = app.param_value(Param::Grain);
        if slider_group(app, ui, x, y, w, "Grano", &format!("{:.1}%", gr * 100.0), &mut gr, (0.0, 0.2, 0.005)) {
            set_param(app, Param::Grain, gr);
        }
    } else {
        let mut c = app.param_value(Param::Contrast);
        if slider_group(app, ui, x, y, w, "Contraste local · CLAHE", &format!("{c:.1}"), &mut c, (0.0, 5.0, 0.1)) {
            set_param(app, Param::Contrast, c);
        }
        y += 55.0;
        let mut s = app.param_value(Param::Saturation);
        if slider_group(app, ui, x, y, w, "Saturación", &format!("{s:.2}"), &mut s, (0.0, 2.0, 0.05)) {
            set_param(app, Param::Saturation, s);
        }
    }
    y += 39.0 + 18.0;
    ui.dl.rect(Rect::new(x, y, w, 1.0), t.line);
    y += 19.0;

    // Dithering y fuente.
    let dither = app.doc.layers.iter().any(|l| matches!(&l.kind, LayerKind::Ascii { settings } if settings.dither));
    let opts = ["Ninguno", "Floyd–Steinberg"];
    ui.text_v(FontId::Ui, 12.0, x, y + 13.0, t.text, "Dithering", 0.0);
    let dw = ui.measure(FontId::Mono, 11.0, opts[dither as usize], 0.0) + 36.0;
    if let Some(i) = ui.dropdown("dither", Rect::new(x + w - dw, y, dw, 26.0), &opts, dither as usize) {
        app.change(|a| {
            for l in &mut a.doc.layers {
                if let LayerKind::Ascii { settings } = &mut l.kind {
                    settings.dither = i == 1;
                }
            }
        });
    }
    y += 36.0;
    let labels: Vec<String> = EXPORT_PX.iter().map(|p| format!("JetBrains Mono {p}")).collect();
    let refs: Vec<&str> = labels.iter().map(|s| s.as_str()).collect();
    let cur = EXPORT_PX.iter().position(|p| *p == app.settings.export_px).unwrap_or(1);
    ui.text_v(FontId::Ui, 12.0, x, y + 13.0, t.text, "Fuente", 0.0);
    let fw = ui.measure(FontId::Mono, 11.0, refs[cur], 0.0) + 36.0;
    if let Some(i) = ui.dropdown("font", Rect::new(x + w - fw, y, fw, 26.0), &refs, cur) {
        app.settings.export_px = EXPORT_PX[i];
        app.settings.save();
    }
    y += 36.0;
    ui.text_v(FontId::Ui, 12.0, x, y + 7.5, t.text, "Tinta del lienzo", 0.0);
    y += 25.0;
    let inks = [("espectro", "espectro"), ("fósforo", "fosforo"), ("ámbar", "ambar"), ("papel", "papel")];
    let bw = (w - 12.0) / 4.0;
    for (i, (label, id)) in inks.iter().enumerate() {
        let br = Rect::new(x + i as f32 * (bw + 4.0), y, bw, 30.0);
        let on = app.doc.ink == *id;
        let resp = ui.interact(&format!("ink.{id}"), br);
        ui.dl.round_rect(br, 4.0, if resp.hovered && !on { t.sel } else { t.surf });
        ui.dl.round_rect_stroke(br, 4.0, 1.0, if on { t.accent } else { t.line });
        let lw = ui.measure(FontId::Ui, 10.0, label, 0.0);
        let sx = br.x + (br.w - lw - 12.0) / 2.0;
        let scy = br.y + br.h / 2.0;
        match *id {
            "espectro" => {
                ui.dl.circle(sx + 4.0, scy, 4.0, hex(0xB7F774));
                ui.dl.polygon(&[[sx + 4.0, scy - 4.0], [sx + 1.2, scy - 2.8], [sx, scy], [sx + 1.2, scy + 2.8], [sx + 4.0, scy + 4.0]], hex(0xFF5E3A));
                ui.dl.polygon(&[[sx + 4.0, scy - 4.0], [sx + 6.8, scy - 2.8], [sx + 8.0, scy], [sx + 6.8, scy + 2.8], [sx + 4.0, scy + 4.0]], hex(0x7A5CFF));
            }
            "fosforo" => ui.dl.circle(sx + 4.0, scy, 4.0, hex(0xB7F774)),
            "ambar" => ui.dl.circle(sx + 4.0, scy, 4.0, hex(0xFFB000)),
            _ => ui.dl.circle(sx + 4.0, scy, 4.0, hex(0xF5F4ED)),
        }
        ui.text_v(FontId::Ui, 10.0, sx + 12.0, scy, if on { t.text } else { t.muted }, label, 0.0);
        if resp.clicked {
            let id = id.to_string();
            app.change(|a| a.doc.ink = id);
        }
    }
    y += 30.0 + 18.0;
    ui.dl.rect(Rect::new(x, y, w, 1.0), t.line);
    y += 19.0;
    ui.section(x, y + 6.0, "04 — EXPORTAR");
    y += 22.0;
    let fmts = [(ExportFmt::Png, "PNG"), (ExportFmt::Txt, "TXT"), (ExportFmt::Ansi, "ANSI"), (ExportFmt::Mp4, "MP4")];
    let ew = (w - 18.0) / 4.0;
    for (i, (f, label)) in fmts.iter().enumerate() {
        let br = Rect::new(x + i as f32 * (ew + 6.0), y, ew, 26.0);
        let on = app.export_fmt == *f;
        let c = if on { t.accent } else { t.text };
        if ui.button_styled(&format!("fmt.{label}"), br, label, None, c, if on { t.accent } else { t.line }, FontId::Mono, 11.0).clicked {
            app.export_fmt = *f;
        }
    }
    let btn = Rect::new(x, r.bottom() - 18.0 - 44.0, w, 44.0);
    let resp = ui.interact("render", btn);
    ui.dl.round_rect(btn, 4.0, t.accent);
    if resp.hovered {
        ui.dl.round_rect(btn, 4.0, [t.ink[0], t.ink[1], t.ink[2], 30]);
    }
    ui.text_in(btn, FontId::MonoBold, 12.0, t.ink, "RENDERIZAR →", 0.5, 0.12);
    if resp.clicked {
        app.export(app.export_fmt);
    }
}
