use super::border;
use crate::state::App;
use imago_doc::Param;
use imago_render::{FontId, Rect};
use imago_ui::{Cursor, Icon, Ui};

pub const TRACKS: [Param; 3] = [Param::LightAngle, Param::Gamma, Param::Seed];

pub fn value_label(p: Param, v: f32) -> String {
    match p {
        Param::LightAngle => format!("{}°", v.rem_euclid(360.0).round()),
        Param::Seed => format!("0x{:04X}", v.max(0.0).round() as u32),
        Param::Grain => format!("{:.1}%", v * 100.0),
        _ => format!("{v:.2}"),
    }
}

pub fn draw(app: &mut App, ui: &mut Ui, r: Rect) {
    let t = ui.t;
    ui.dl.rect(r, t.panel);
    border(&mut ui.dl, r, t.line, [false, true, false, false]);
    let (head, rows) = r.cut_top(36.0);
    border(&mut ui.dl, head, t.line, [false, false, false, true]);
    let frames = app.doc.timeline.frames.max(1);
    let cy = head.y + 18.0;

    // Transporte.
    let play = Rect::new(head.x + 16.0, cy - 14.0, 28.0, 28.0);
    let resp = ui.interact("play", play);
    ui.dl.round_rect(play, 4.0, t.accent);
    (if app.playing { Icon::Pause } else { Icon::Play }).draw(&mut ui.dl, play, 12.0, t.ink);
    if resp.clicked {
        app.playing = !app.playing;
    }
    if resp.hovered {
        app.hint = Some(if app.playing { "Pausar · Espacio" } else { "Reproducir · Espacio" }.into());
    }
    let mut x = play.right() + 10.0;
    x += ui.text_v(FontId::Mono, 12.0, x, cy, t.accent, &format!("{:03}", app.frame), 0.0);
    x += ui.text_v(FontId::Mono, 12.0, x, cy, t.text, &format!(" / {frames}"), 0.0);
    ui.text_v(FontId::Mono, 11.0, x + 10.0, cy, t.muted, &format!("{} fps · bucle", app.doc.timeline.fps), 0.0);

    // Regla.
    let lane = Rect::new(r.x + 296.0, head.y, (r.w - 296.0 - 24.0).max(10.0), head.h);
    let fx = |f: f32| lane.x + f / frames as f32 * lane.w;
    let step = (frames / 10).max(1);
    let mut f = 0;
    while f < frames {
        let tx = fx(f as f32).round();
        ui.dl.rect(Rect::new(tx, head.y + 12.0, 1.0, 24.0), t.line);
        ui.text_v(FontId::Mono, 10.0, tx + 5.0, head.y + 12.0 + 6.0, t.muted, &format!("{f:03}"), 0.0);
        f += step;
    }
    let scrub = ui.interact("scrub", lane);
    if scrub.pressed || scrub.dragging {
        let f = ((ui.input.mouse.0 - lane.x) / lane.w * frames as f32).round() as i64;
        app.playing = false;
        app.set_frame(f.clamp(0, frames as i64 - 1));
        ui.cursor = Cursor::ResizeEw;
    }

    // Pistas.
    for (i, p) in TRACKS.iter().enumerate() {
        let row = Rect::new(r.x, rows.y + i as f32 * 46.0, r.w, 46.0);
        if row.bottom() > r.bottom() + 0.5 {
            break;
        }
        border(&mut ui.dl, row, t.line, [false, false, false, true]);
        let rcy = row.y + 23.0;
        ui.text_v(FontId::Ui, 12.0, row.x + 16.0, rcy, t.text, p.label(), 0.0);
        let v = value_label(*p, app.param_value(*p));
        let vw = ui.measure(FontId::Mono, 11.0, &v, 0.0);
        ui.text_v(FontId::Mono, 11.0, row.x + 296.0 - 16.0 - vw, rcy, t.muted, &v, 0.0);
        let tl = Rect::new(lane.x, row.y, lane.w, row.h);
        ui.dl.rect(Rect::new(tl.x, row.y + 22.0, tl.w, 1.0), t.line);
        let keys: Vec<u32> = app.doc.timeline.track(*p).map(|t| t.keys.iter().map(|k| k.frame).collect()).unwrap_or_default();
        for k in &keys {
            let kx = fx(*k as f32);
            let ky = row.y + 22.0;
            let d = 6.4;
            ui.dl.polygon(&[[kx, ky - d], [kx + d, ky], [kx, ky + d], [kx - d, ky]], t.accent);
        }
        let resp = ui.interact(&format!("track.{i}"), tl);
        let mx = ui.input.mouse.0;
        let near = keys.iter().copied().find(|k| (fx(*k as f32) - mx).abs() < 7.0);
        let at = (((mx - tl.x) / tl.w * frames as f32).round() as i64).clamp(0, frames as i64 - 1) as u32;
        if resp.hovered {
            app.hint = Some(format!("{}: clic añade clave · clic derecho la quita", p.label()));
        }
        if resp.right_clicked {
            if let Some(k) = near {
                app.remove_key(*p, k);
            }
        } else if resp.clicked {
            match near {
                Some(k) => {
                    app.playing = false;
                    app.set_frame(k as i64);
                }
                None => {
                    app.playing = false;
                    app.set_frame(at as i64);
                    app.add_key(*p, at);
                }
            }
        }
    }

    // Cabezal.
    let hx = fx(app.frame as f32).round();
    ui.dl.rect(Rect::new(hx, head.y, 1.0, (rows.y + 3.0 * 46.0).min(r.bottom()) - head.y), t.accent);
}
