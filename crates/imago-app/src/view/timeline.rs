//! Línea de tiempo del editor de video: transporte, tira de miniaturas con recorte y claves por parámetro.
use super::border;
use crate::state::App;
use imago_doc::{composite, LayerTag, Param};
use imago_render::{with_alpha, FontId, Rect, Renderer};
use imago_ui::{Cursor, Icon, Ui};
use std::time::{Duration, Instant};

pub const HEAD_H: f32 = 36.0;
pub const STRIP_H: f32 = 56.0;
pub const TRACK_H: f32 = 36.0;
pub const MAX_TRACKS: usize = 3;
pub const HEIGHT: f32 = HEAD_H + STRIP_H + TRACK_H * MAX_TRACKS as f32;
/// Miniaturas como máximo en la tira.
pub const MAX_THUMBS: usize = 16;
const LABEL_W: f32 = 240.0;
/// Ritmos que ofrecen los botones − / + de la cabecera.
pub const FPS_STEPS: [u32; 11] = [6, 8, 10, 12, 15, 20, 24, 25, 30, 50, 60];

/// Siguiente (o anterior) ritmo de la lista a partir de `fps`.
pub fn fps_step(fps: u32, up: bool) -> u32 {
    if up {
        FPS_STEPS.iter().copied().find(|&f| f > fps).unwrap_or(60)
    } else {
        FPS_STEPS.iter().rev().copied().find(|&f| f < fps).unwrap_or(FPS_STEPS[0])
    }
}

/// Paso de la duración: medio segundo en clips cortos, uno en los largos.
pub fn seconds_step(secs: f32, up: bool) -> f32 {
    let step = if secs < 5.0 || (!up && secs <= 5.0) { 0.5 } else { 1.0 };
    let snapped = (secs / step).round() * step;
    if up { snapped + step } else { (snapped - step).max(step) }
}

/// Valor con botones − / + y rueda; devuelve el ancho usado y el sentido pedido (−1, 0, +1).
fn stepper(app: &mut App, ui: &mut Ui, id: &str, x: f32, cy: f32, value: &str, hint: &str) -> (f32, i32) {
    let t = ui.t;
    let vw = ui.measure(FontId::Mono, 11.0, value, 0.0).max(44.0);
    let minus = Rect::new(x, cy - 11.0, 22.0, 22.0);
    let field = Rect::new(minus.right(), cy - 11.0, vw + 12.0, 22.0);
    let plus = Rect::new(field.right(), cy - 11.0, 22.0, 22.0);
    let mut d = 0;
    if ui.button_styled(&format!("{id}.dn"), minus, "−", None, t.text, t.line, FontId::Mono, 11.0).clicked {
        d = -1;
    }
    if ui.button_styled(&format!("{id}.up"), plus, "+", None, t.text, t.line, FontId::Mono, 11.0).clicked {
        d = 1;
    }
    ui.dl.rect_stroke(field, 1.0, t.line);
    ui.text_in(field, FontId::Mono, 11.0, t.text, value, 0.5, 0.0);
    let all = Rect::new(minus.x, minus.y, plus.right() - minus.x, 22.0);
    if ui.hover(all) {
        app.hint = Some(format!("{hint} · − / + o rueda"));
        let w = ui.input.wheel;
        if w > 0.0 {
            d = 1;
        } else if w < 0.0 {
            d = -1;
        }
    }
    (all.w, d)
}

pub fn value_label(p: Param, v: f32) -> String {
    match p {
        Param::LightAngle => format!("{}°", v.rem_euclid(360.0).round()),
        Param::Seed => format!("0x{:04X}", v.max(0.0).round() as u32),
        Param::Grain => format!("{:.1}%", v * 100.0),
        _ => format!("{v:.2}"),
    }
}

/// Parámetros animables según las capas del documento (los primeros tres).
pub fn tracks(app: &App) -> Vec<Param> {
    let gen = app.doc.layer_id(LayerTag::Generative).is_some();
    let ascii = app.doc.layer_id(LayerTag::Ascii).is_some();
    let mut v = Vec::new();
    if gen {
        v.push(Param::LightAngle);
    }
    v.push(Param::Gamma);
    if ascii {
        v.push(Param::Contrast);
    }
    if gen {
        v.push(Param::Grain);
    }
    if ascii {
        v.push(Param::Saturation);
    }
    v.truncate(MAX_TRACKS);
    v
}

/// Atlas de miniaturas (cuadros repartidos por todo el clip), regenerado como mucho cada 0,8 s.
fn thumbs(app: &mut App, renderer: &mut Renderer, n: usize) -> Option<(imago_render::ImageId, u32, u32, usize)> {
    let stale = app.thumb_at.is_none_or(|t| t.elapsed() > Duration::from_millis(800));
    let busy = app.playing && app.thumbs.is_some();
    if !stale || busy {
        return app.thumbs;
    }
    app.thumb_at = Some(Instant::now());
    let (cols, rows) = (app.doc.cols.max(1), app.doc.rows.max(1));
    let tw = cols.min(64);
    let th = (rows * tw / cols).max(1);
    let frames = app.doc.timeline.frames.max(1);
    let n = n.clamp(1, MAX_THUMBS).min(frames as usize);
    let mut rgba = vec![0u8; (tw * th) as usize * n * 4];
    let aw = tw as usize * n;
    for i in 0..n {
        let f = (i as u64 * frames as u64 / n as u64) as u32;
        let fr = composite(&app.doc, f, app.cell_aspect, &mut app.thumb_cache);
        let bg = fr.background;
        for y in 0..th {
            for x in 0..tw {
                let c = fr.grid.get(x * cols / tw, y * rows / th);
                let col = if c.ch == ' ' { bg } else { c.fg };
                let o = ((y as usize * aw) + i * tw as usize + x as usize) * 4;
                rgba[o..o + 4].copy_from_slice(&[col.r, col.g, col.b, 255]);
            }
        }
    }
    let id = match app.thumbs {
        Some((id, w, h, k)) if w == tw && h == th && k == n => {
            renderer.update_image(id, tw * n as u32, th, &rgba);
            id
        }
        _ => renderer.create_image(tw * n as u32, th, &rgba),
    };
    app.thumbs = Some((id, tw, th, n));
    app.thumbs
}

pub fn draw(app: &mut App, ui: &mut Ui, r: Rect, renderer: &mut Renderer) {
    let t = ui.t;
    ui.dl.rect(r, t.panel);
    border(&mut ui.dl, r, t.line, [false, true, false, false]);
    app.zones.push(("timeline", r));
    let (head, rest) = r.cut_top(HEAD_H);
    let (strip, rows) = rest.cut_top(STRIP_H);
    border(&mut ui.dl, head, t.line, [false, false, false, true]);
    border(&mut ui.dl, strip, t.line, [false, false, false, true]);
    let frames = app.doc.timeline.frames.max(1);
    let (s, e) = app.doc.timeline.range();
    let cy = head.y + 18.0;

    // Transporte.
    let play = Rect::new(head.x + 16.0, cy - 14.0, 28.0, 28.0);
    let resp = ui.interact("play", play);
    if resp.hovered || app.playing {
        ui.dl.rect(play, t.sel);
    }
    ui.dl.rect_stroke(play, 1.0, t.line);
    (if app.playing { Icon::Pause } else { Icon::Play }).draw(&mut ui.dl, play, 12.0, t.text);
    if resp.clicked {
        app.playing = !app.playing;
    }
    if resp.hovered {
        app.hint = Some(if app.playing { "Pausar · Espacio" } else { "Reproducir en bucle el recorte · Espacio" }.into());
    }
    let mut x = play.right() + 10.0;
    x += ui.text_v(FontId::Mono, 11.0, x, cy, t.text, &format!("{:03}", app.frame), 0.0);
    x += ui.text_v(FontId::Mono, 11.0, x, cy, t.muted, &format!(" / {frames}"), 0.0) + 14.0;
    // Ritmo y duración, siempre a mano.
    let fps = app.doc.timeline.fps;
    let (w, d) = stepper(app, ui, "tl.fps", x, cy, &format!("{fps} fps"), "Cuadros por segundo (la duración se conserva)");
    if d != 0 {
        app.set_fps(fps_step(fps, d > 0));
    }
    x += w + 10.0;
    let secs = app.seconds();
    let (w, d) = stepper(app, ui, "tl.dur", x, cy, &format!("{secs:.1} s"), "Duración del video");
    if d != 0 {
        app.set_seconds(seconds_step(secs, d > 0));
    }
    x += w + 10.0;
    x += ui.text_v(FontId::Mono, 11.0, x, cy, t.muted, "bucle", 0.0);
    let trim = format!("recorte {s:03}–{:03} · {} cuadros", e - 1, e - s);
    let tw = ui.measure(FontId::Mono, 11.0, &trim, 0.0);
    ui.text_v(FontId::Mono, 11.0, head.right() - 16.0 - tw, cy, t.muted, &trim, 0.0);

    // Carril común de tiempo.
    let lane_x = r.x + LABEL_W;
    let lane_w = (r.w - LABEL_W - 20.0).max(10.0);
    let fx = |f: f32| lane_x + f / frames as f32 * lane_w;
    let at_mouse = |mx: f32| (((mx - lane_x) / lane_w * frames as f32).floor() as i64).clamp(0, frames as i64 - 1);

    // Regla en la cabecera (entre el transporte y el recorte).
    let step = (frames / 8).max(1);
    let mut f = 0;
    while f < frames {
        let tx = fx(f as f32).round();
        if tx > x + 90.0 && tx < head.right() - tw - 40.0 {
            ui.dl.rect(Rect::new(tx, head.y + 24.0, 1.0, 12.0), t.line);
            ui.text_v(FontId::Mono, 10.0, tx + 4.0, head.y + 30.0, t.muted, &format!("{f:03}"), 0.0);
        }
        f += step;
    }

    // Tira de miniaturas.
    ui.text_v(FontId::Ui, 11.0, strip.x + 16.0, strip.y + 20.0, t.muted, "Clip", 0.0);
    ui.text_v(FontId::Ui, 10.0, strip.x + 16.0, strip.y + 38.0, t.muted, "arrastra ▕ ▏ para recortar", 0.0);
    let lane = Rect::new(lane_x, strip.y + 6.0, lane_w, strip.h - 12.0);
    ui.dl.rect(lane, t.surf);
    let want = ((lane_w / 64.0).floor() as usize).clamp(1, MAX_THUMBS);
    if let Some((id, w, h, n)) = thumbs(app, renderer, want) {
        let cell_w = lane.w / n as f32;
        for i in 0..n {
            let u0 = i as f32 / n as f32;
            let u1 = (i + 1) as f32 / n as f32;
            // Mantiene la proporción dentro de cada hueco.
            let ar = w as f32 / h as f32;
            let slot = Rect::new(lane.x + i as f32 * cell_w, lane.y, cell_w, lane.h);
            let (dw, dh) = if slot.w / slot.h > ar { (slot.h * ar, slot.h) } else { (slot.w, slot.w / ar) };
            let dst = Rect::new(slot.x + (slot.w - dw) / 2.0, slot.y + (slot.h - dh) / 2.0, dw, dh);
            ui.dl.image_uv(id, dst, [u0, 0.0, u1, 1.0], [255, 255, 255, 255]);
        }
    }
    // Fuera del recorte: velo.
    let (sx, ex) = (fx(s as f32), fx(e as f32));
    let veil = with_alpha(t.panel, 0.7);
    ui.dl.rect(Rect::new(lane.x, lane.y, sx - lane.x, lane.h), veil);
    ui.dl.rect(Rect::new(ex, lane.y, lane.right() - ex, lane.h), veil);
    ui.dl.rect_stroke(Rect::new(sx, lane.y, ex - sx, lane.h), 1.0, t.text);
    // Asas de entrada y salida.
    let hin = Rect::new(sx - 5.0, lane.y, 10.0, lane.h);
    let hout = Rect::new(ex - 5.0, lane.y, 10.0, lane.h);
    for (hr, start) in [(hin, true), (hout, false)] {
        let id = if start { "trim.in" } else { "trim.out" };
        let resp = ui.interact(id, hr);
        ui.dl.rect(Rect::new(hr.x + 3.0, hr.y, 4.0, hr.h), t.text);
        if resp.hovered || resp.dragging {
            ui.cursor = Cursor::ResizeEw;
            app.hint = Some(if start { "Entrada del recorte · Shift+I" } else { "Salida del recorte · Shift+O" }.into());
        }
        if resp.dragging || resp.pressed {
            let f = ((ui.input.mouse.0 - lane_x) / lane_w * frames as f32).round().clamp(0.0, frames as f32) as u32;
            // Durante el arrastre se edita sin historial; al soltar se guarda un paso (gesto).
            app.edited = true;
            if start {
                app.doc.timeline.start = f.min(e.saturating_sub(1));
            } else {
                let v = f.max(s + 1);
                app.doc.timeline.end = if v >= frames { 0 } else { v };
            }
            let (rs, re) = app.doc.timeline.range();
            app.frame = app.frame.clamp(rs, re - 1);
        }
    }
    let scrub = ui.interact("scrub", Rect::new(lane.x, lane.y, lane.w, lane.h));
    if (scrub.pressed || scrub.dragging) && !ui.hover(hin) && !ui.hover(hout) {
        app.playing = false;
        app.set_frame(at_mouse(ui.input.mouse.0));
        ui.cursor = Cursor::ResizeEw;
    }

    // Pistas de parámetros.
    for (i, p) in tracks(app).iter().enumerate() {
        let row = Rect::new(r.x, rows.y + i as f32 * TRACK_H, r.w, TRACK_H);
        if row.bottom() > r.bottom() + 0.5 {
            break;
        }
        border(&mut ui.dl, row, t.line, [false, false, false, true]);
        let rcy = row.y + TRACK_H / 2.0;
        ui.text_v(FontId::Ui, 11.0, row.x + 16.0, rcy, t.muted, p.label(), 0.0);
        let v = value_label(*p, app.param_value(*p));
        let vw = ui.measure(FontId::Mono, 11.0, &v, 0.0);
        ui.text_v(FontId::Mono, 11.0, row.x + LABEL_W - 16.0 - vw, rcy, t.muted, &v, 0.0);
        let tl = Rect::new(lane_x, row.y, lane_w, row.h);
        ui.dl.rect(Rect::new(tl.x, rcy, tl.w, 1.0), t.line);
        let keys: Vec<u32> = app.doc.timeline.track(*p).map(|t| t.keys.iter().map(|k| k.frame).collect()).unwrap_or_default();
        for k in &keys {
            let kx = fx(*k as f32 + 0.5).min(tl.right() - 6.0);
            let d = 4.5;
            ui.dl.polygon(&[[kx, rcy - d], [kx + d, rcy], [kx, rcy + d], [kx - d, rcy]], t.accent);
        }
        let resp = ui.interact(&format!("track.{i}"), tl);
        let mx = ui.input.mouse.0;
        let near = keys.iter().copied().find(|k| (fx(*k as f32 + 0.5) - mx).abs() < 7.0);
        let at = at_mouse(mx) as u32;
        if resp.hovered {
            app.hint = Some(format!("{}: clic añade una clave en ese cuadro · clic derecho la quita", p.label()));
        }
        if resp.right_clicked {
            if let Some(k) = near {
                app.remove_key(*p, k);
            }
        } else if resp.clicked {
            app.playing = false;
            match near {
                Some(k) => app.set_frame(k as i64),
                None => {
                    app.set_frame(at as i64);
                    app.add_key(*p, at);
                }
            }
        }
    }

    // Cabezal.
    let hx = fx(app.frame as f32 + 0.5).round();
    ui.dl.rect(Rect::new(hx, strip.y, 1.0, r.bottom() - strip.y), t.text);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fps_steps_walk_the_list() {
        assert_eq!(fps_step(24, true), 25);
        assert_eq!(fps_step(24, false), 20);
        assert_eq!(fps_step(23, true), 24);
        assert_eq!(fps_step(60, true), 60);
        assert_eq!(fps_step(6, false), 6);
        assert_eq!(fps_step(1, true), 6);
    }

    #[test]
    fn seconds_steps_are_half_then_whole() {
        assert_eq!(seconds_step(2.0, true), 2.5);
        assert_eq!(seconds_step(0.5, false), 0.5);
        assert_eq!(seconds_step(5.0, true), 6.0);
        assert_eq!(seconds_step(5.0, false), 4.5);
        assert_eq!(seconds_step(12.0, false), 11.0);
        assert_eq!(seconds_step(6.83, true), 8.0);
    }
}
