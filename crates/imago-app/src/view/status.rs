use super::border;
use crate::state::App;
use imago_render::{hex, FontId, Rect};
use imago_ui::{style::FS_DATA, Ui};

pub fn draw(app: &mut App, ui: &mut Ui, r: Rect) {
    let t = ui.t;
    border(&mut ui.dl, r, t.line, [false, true, false, false]);
    let cy = r.y + r.h / 2.0;
    let mut x = r.x + 16.0;
    let dot = if app.status_err { hex(0xE5484D) } else { t.accent };
    x += ui.text_v(FontId::Mono, FS_DATA, x, cy, dot, "● ", 0.0);
    let msg = app.hint.take().unwrap_or_else(|| app.status.clone());
    let right = format!("IMAGO {} · Rust", env!("CARGO_PKG_VERSION").trim_end_matches(".0"));
    let rw = ui.measure(FontId::Mono, FS_DATA, &right, 0.0);
    let info = [
        format!("render {:.1} ms", app.render_ms),
        format!("{}×{} · {} glifos", app.doc.cols, app.doc.rows, app.doc.cols * app.doc.rows),
        format!("tema: {}", ui.t.name),
    ];
    let info_w: f32 = info.iter().map(|s| ui.measure(FontId::Mono, FS_DATA, s, 0.0) + 22.0).sum();
    let max_msg = (r.right() - 16.0 - rw - 22.0 - info_w - x - 22.0).max(40.0);
    let mut shown = msg.clone();
    if ui.measure(FontId::Mono, FS_DATA, &shown, 0.0) > max_msg {
        while ui.measure(FontId::Mono, FS_DATA, &format!("{shown}…"), 0.0) > max_msg && shown.chars().count() > 1 {
            shown.pop();
        }
        shown.push('…');
    }
    x += ui.text_v(FontId::Mono, FS_DATA, x, cy, if app.status_err { t.text } else { t.muted }, &shown, 0.0) + 22.0;
    for s in &info {
        x += ui.text_v(FontId::Mono, FS_DATA, x, cy, t.muted, s, 0.0) + 22.0;
    }
    ui.text_v(FontId::Mono, FS_DATA, r.right() - 16.0 - rw, cy, t.muted, &right, 0.0);
}
