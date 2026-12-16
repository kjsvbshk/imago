use super::border;
use super::color;
use crate::state::{App, ExportFmt, Tool};
use imago_doc::{Ease, LayerKind, LayerTag, Param};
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

fn rule(ui: &mut Ui, x: f32, y: &mut f32, w: f32) {
    *y += 14.0;
    ui.dl.rect(Rect::new(x, *y, w, 1.0), ui.t.line);
    *y += 16.0;
}

fn columns(app: &mut App, ui: &mut Ui, x: f32, y: &mut f32, w: f32) {
    let mut cols = app.doc.cols as f32;
    if slider_group(app, ui, x, *y, w, "Columnas", &app.doc.cols.to_string(), &mut cols, (40.0, 240.0, 2.0)) {
        app.set_cols(cols as u32);
    }
    *y += 52.0;
}

#[allow(clippy::too_many_arguments)]
fn slider_param(app: &mut App, ui: &mut Ui, x: f32, y: &mut f32, w: f32, p: Param, label: &str, range: (f32, f32, f32)) {
    let mut v = app.param_value(p);
    if p == Param::LightAngle {
        v = v.rem_euclid(360.0);
    }
    let shown = match p {
        Param::LightAngle => format!("{}°", v.round()),
        Param::Grain => format!("{:.1}%", v * 100.0),
        Param::Contrast => format!("{v:.1}"),
        Param::Seed => format!("{}", v.round()),
        _ => format!("{v:.2}"),
    };
    if slider_group(app, ui, x, *y, w, label, &shown, &mut v, range) {
        set_param(app, p, v);
    }
    *y += 52.0;
}

/// Tintas del lienzo: «original» usa el color de la fuente.
pub const INKS: [(&str, &str); 5] = [("original", "fuente"), ("espectro", "espectro"), ("fósforo", "fosforo"), ("ámbar", "ambar"), ("papel", "papel")];

fn inks(app: &mut App, ui: &mut Ui, x: f32, y: &mut f32, w: f32) {
    let t = ui.t;
    ui.text_v(FontId::Ui, 12.0, x, *y + 7.5, t.text, "Tinta del lienzo", 0.0);
    *y += 22.0;
    let bw = (w - 16.0) / 5.0;
    for (i, (label, id)) in INKS.iter().enumerate() {
        let br = Rect::new(x + i as f32 * (bw + 4.0), *y, bw, 40.0);
        let on = app.doc.ink == *id;
        let resp = ui.interact(&format!("ink.{id}"), br);
        ui.dl.round_rect(br, 4.0, if resp.hovered && !on { t.sel } else { t.surf });
        ui.dl.round_rect_stroke(br, 4.0, 1.0, if on { t.accent } else { t.line });
        let (sx, scy) = (br.x + br.w / 2.0, br.y + 13.0);
        match *id {
            "fuente" => {
                // Cuatro cuartos de colores: el color propio de la imagen.
                ui.dl.circle(sx, scy, 5.0, hex(0xF5F4ED));
                ui.dl.polygon(&[[sx, scy], [sx, scy - 5.0], [sx + 5.0, scy]], hex(0xFF5E3A));
                ui.dl.polygon(&[[sx, scy], [sx + 5.0, scy], [sx, scy + 5.0]], hex(0x4A9DFF));
                ui.dl.polygon(&[[sx, scy], [sx, scy + 5.0], [sx - 5.0, scy]], hex(0xB7F774));
            }
            "espectro" => {
                ui.dl.circle(sx, scy, 5.0, hex(0xB7F774));
                ui.dl.polygon(&[[sx, scy - 5.0], [sx - 3.5, scy - 3.5], [sx - 5.0, scy], [sx - 3.5, scy + 3.5], [sx, scy + 5.0]], hex(0xFF5E3A));
                ui.dl.polygon(&[[sx, scy - 5.0], [sx + 3.5, scy - 3.5], [sx + 5.0, scy], [sx + 3.5, scy + 3.5], [sx, scy + 5.0]], hex(0x7A5CFF));
            }
            "fosforo" => ui.dl.circle(sx, scy, 5.0, hex(0xB7F774)),
            "ambar" => ui.dl.circle(sx, scy, 5.0, hex(0xFFB000)),
            _ => ui.dl.circle(sx, scy, 5.0, hex(0xF5F4ED)),
        }
        ui.text_in(Rect::new(br.x, br.y + 22.0, br.w, 14.0), FontId::Ui, 10.0, if on { t.text } else { t.muted }, label, 0.5, 0.0);
        if resp.hovered {
            app.hint = Some(if *id == "fuente" { "Tinta original: cada carácter con el color de la imagen".into() } else { format!("Tinta {label}") });
        }
        if resp.clicked {
            let id = id.to_string();
            app.change(|a| a.doc.ink = id);
        }
    }
    *y += 40.0;
}

fn ascii_extras(app: &mut App, ui: &mut Ui, x: f32, y: &mut f32, w: f32) {
    let t = ui.t;
    let dither = app.doc.layers.iter().any(|l| matches!(&l.kind, LayerKind::Ascii { settings } if settings.dither));
    let opts = ["Ninguno", "Floyd–Steinberg"];
    ui.text_v(FontId::Ui, 12.0, x, *y + 13.0, t.text, "Dithering", 0.0);
    let dw = ui.measure(FontId::Mono, 11.0, opts[dither as usize], 0.0) + 36.0;
    if let Some(i) = ui.dropdown("dither", Rect::new(x + w - dw, *y, dw, 26.0), &opts, dither as usize) {
        app.change(|a| {
            for l in &mut a.doc.layers {
                if let LayerKind::Ascii { settings } = &mut l.kind {
                    settings.dither = i == 1;
                }
            }
        });
    }
    *y += 36.0;
}

fn font_row(app: &mut App, ui: &mut Ui, x: f32, y: &mut f32, w: f32) {
    let t = ui.t;
    let labels: Vec<String> = EXPORT_PX.iter().map(|p| format!("JetBrains Mono {p}")).collect();
    let refs: Vec<&str> = labels.iter().map(|s| s.as_str()).collect();
    let cur = EXPORT_PX.iter().position(|p| *p == app.settings.export_px).unwrap_or(1);
    ui.text_v(FontId::Ui, 12.0, x, *y + 13.0, t.text, "Fuente al exportar", 0.0);
    let fw = ui.measure(FontId::Mono, 11.0, refs[cur], 0.0) + 36.0;
    if let Some(i) = ui.dropdown("font", Rect::new(x + w - fw, *y, fw, 26.0), &refs, cur) {
        app.settings.export_px = EXPORT_PX[i];
        app.settings.save();
    }
    *y += 36.0;
}

fn note(ui: &mut Ui, x: f32, y: &mut f32, w: f32, text: &str) {
    let lines = super::wrap(ui.fonts, FontId::Ui, 11.0, text, w);
    for l in lines {
        ui.text_v(FontId::Ui, 11.0, x, *y + 7.0, ui.t.muted, &l, 0.0);
        *y += 16.0;
    }
    *y += 6.0;
}

pub fn draw(app: &mut App, ui: &mut Ui, r: Rect) {
    let t = ui.t;
    ui.dl.rect(r, t.panel);
    border(&mut ui.dl, r, t.line, [true, false, false, false]);
    let x = r.x + 18.0;
    let w = r.w - 36.0;
    let layer = app.doc.layer(app.active).map(|l| (l.kind.tag(), l.name.clone()));
    let (tag, name) = layer.unwrap_or((LayerTag::Background, "Fondo".into()));
    ui.dl.push_clip(Rect::new(r.x, r.y, r.w, 40.0));
    let short = name.split(" · ").next().unwrap_or(&name).to_uppercase();
    ui.section(x, r.y + 20.0, &format!("03 — PARÁMETROS · {short}"));
    ui.dl.pop_clip();
    let mut y = r.y + 36.0;
    let export_top = r.bottom() - 18.0 - 44.0 - 60.0;
    ui.dl.push_clip(Rect::new(r.x, y, r.w, export_top - y - 8.0));
    let top = y;

    match tag {
        LayerTag::Background => {
            note(ui, x, &mut y, w, "Color que se ve detrás de todo y en las celdas vacías al exportar.");
            let mut c = app.doc.layers.iter().find_map(|l| if let LayerKind::Background { color } = l.kind { Some(color) } else { None }).unwrap_or([16, 17, 16]);
            let mut buf = std::mem::take(&mut app.hex_buf);
            let (changed, h) = color::picker(ui, "bg", x, y, w, &mut c, &mut buf);
            app.hex_buf = buf;
            if changed {
                app.change(|a| {
                    for l in &mut a.doc.layers {
                        if let LayerKind::Background { color } = &mut l.kind {
                            *color = c;
                        }
                    }
                });
            }
            y += h;
        }
        LayerTag::Source => {
            note(ui, x, &mut y, w, "La imagen o el video original. Muéstrala con el ojo para usarla como guía al dibujar; su opacidad se cambia con la rueda en Capas.");
            columns(app, ui, x, &mut y, w);
        }
        LayerTag::Ascii => {
            if app.doc.media.frames.is_empty() {
                note(ui, x, &mut y, w, "Aún no hay fuente: usa «Importar…» arriba del lienzo (Ctrl+I).");
            }
            columns(app, ui, x, &mut y, w);
            slider_param(app, ui, x, &mut y, w, Param::Gamma, "Gamma", (0.4, 2.0, 0.05));
            slider_param(app, ui, x, &mut y, w, Param::Contrast, "Contraste local · CLAHE", (0.0, 5.0, 0.1));
            slider_param(app, ui, x, &mut y, w, Param::Saturation, "Saturación", (0.0, 2.0, 0.05));
            ascii_extras(app, ui, x, &mut y, w);
            inks(app, ui, x, &mut y, w);
        }
        LayerTag::Generative => {
            columns(app, ui, x, &mut y, w);
            slider_param(app, ui, x, &mut y, w, Param::Gamma, "Gamma", (0.4, 2.0, 0.05));
            slider_param(app, ui, x, &mut y, w, Param::LightAngle, "Luz · ángulo", (0.0, 360.0, 1.0));
            slider_param(app, ui, x, &mut y, w, Param::Grain, "Grano", (0.0, 0.2, 0.005));
            inks(app, ui, x, &mut y, w);
        }
        LayerTag::Drawing => {
            note(ui, x, &mut y, w, "Pincel (B): elige el carácter en Charset y el color aquí. Tamaño con [ y ].");
            let mut c = app.brush.fg;
            let mut buf = std::mem::take(&mut app.hex_buf);
            let (changed, h) = color::picker(ui, "brush", x, y, w, &mut c, &mut buf);
            app.hex_buf = buf;
            if changed {
                app.brush.fg = c;
                if !matches!(app.tool, Tool::Brush | Tool::Fill | Tool::Text) {
                    app.tool = Tool::Brush;
                }
            }
            y += h;
            rule(ui, x, &mut y, w);
            inks(app, ui, x, &mut y, w);
        }
        LayerTag::Paint => {
            note(ui, x, &mut y, w, "Pintar color (P) tiñe los caracteres que ya existen. Relleno (G) pinta un área del mismo color de una vez.");
            let mut c = app.paint_color;
            let mut buf = std::mem::take(&mut app.hex_buf);
            let (changed, h) = color::picker(ui, "paint", x, y, w, &mut c, &mut buf);
            app.hex_buf = buf;
            if changed {
                app.paint_color = c;
                if !matches!(app.tool, Tool::Paint | Tool::Fill) {
                    app.tool = Tool::Paint;
                }
            }
            y += h;
        }
    }
    if matches!(tag, LayerTag::Ascii | LayerTag::Generative | LayerTag::Drawing) {
        rule(ui, x, &mut y, w);
        font_row(app, ui, x, &mut y, w);
    }
    ui.dl.pop_clip();
    app.zones.push(("params", Rect::new(r.x, top, r.w, (y - top).max(40.0))));

    // Exportar (siempre al pie).
    let mut y = export_top;
    ui.dl.rect(Rect::new(x, y - 8.0, w, 1.0), t.line);
    ui.section(x, y + 10.0, "04 — EXPORTAR");
    y += 24.0;
    let fmts = ExportFmt::for_kind(app.doc.kind);
    if !fmts.iter().any(|f| f.0 == app.export_fmt) {
        app.export_fmt = fmts[0].0;
    }
    let n = fmts.len() as f32;
    let ew = (w - 6.0 * (n - 1.0)) / n;
    for (i, (f, label)) in fmts.iter().enumerate() {
        let br = Rect::new(x + i as f32 * (ew + 6.0), y, ew, 26.0);
        let on = app.export_fmt == *f;
        let c = if on { t.accent } else { t.text };
        if ui.button_styled(&format!("fmt.{label}"), br, label, None, c, if on { t.accent } else { t.line }, FontId::Mono, 11.0).clicked {
            app.export_fmt = *f;
        }
        if ui.hover(br) {
            app.hint = Some(
                match f {
                    ExportFmt::Mp4 => "Video MP4 del recorte (H.264, sin ffmpeg)",
                    ExportFmt::Seq => "Secuencia PNG del recorte, un archivo por cuadro",
                    ExportFmt::Png => "Imagen PNG del cuadro actual",
                    ExportFmt::Txt => "Texto plano",
                    ExportFmt::Ansi => "Texto con color ANSI para la terminal",
                }
                .into(),
            );
        }
    }
    let btn = Rect::new(x, r.bottom() - 18.0 - 44.0, w, 44.0);
    app.zones.push(("export", Rect::new(r.x, export_top - 10.0, r.w, r.bottom() - export_top + 10.0)));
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
