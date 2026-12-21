//! Menú radial de caracteres: mantén C sobre el lienzo, apunta a un carácter y suelta.
use crate::state::{App, Tool};
use imago_render::{with_alpha, FontId, Rect};
use imago_ui::{
    style::{mix, R_CTRL},
    Key, Ui,
};
use std::f32::consts::{FRAC_PI_2, TAU};

const INNER: usize = 12;
const R1: f32 = 74.0;
const R2: f32 = 122.0;

/// Caracteres que ofrece el menú: el charset sin el espacio (que no deja tinta).
pub fn items(ramp: &str) -> Vec<char> {
    ramp.chars().filter(|c| *c != ' ').collect()
}

/// (ángulo, radio) de cada carácter: hasta 12 en un anillo; el resto en un anillo exterior. Empieza arriba, en sentido horario.
pub fn slots(n: usize) -> Vec<(f32, f32)> {
    let ring = |k: usize, of: usize, r: f32| (-FRAC_PI_2 + TAU * k as f32 / of as f32, r);
    if n <= INNER {
        return (0..n).map(|i| ring(i, n, R1)).collect();
    }
    let outer = n - INNER;
    (0..INNER).map(|i| ring(i, INNER, R1)).chain((0..outer).map(|i| ring(i, outer, R2))).collect()
}

/// Carácter bajo el puntero: el del anillo a esa distancia más cercano en ángulo; nada cerca del centro.
pub fn pick(center: (f32, f32), mouse: (f32, f32), n: usize) -> Option<usize> {
    let (dx, dy) = (mouse.0 - center.0, mouse.1 - center.1);
    let d = (dx * dx + dy * dy).sqrt();
    if n == 0 || d < 26.0 {
        return None;
    }
    let a = dy.atan2(dx);
    let range = if n <= INNER || d < (R1 + R2) / 2.0 { 0..n.min(INNER) } else { INNER..n };
    let s = slots(n);
    range.min_by(|&i, &j| {
        let diff = |k: usize| {
            let x = (a - s[k].0).rem_euclid(TAU);
            x.min(TAU - x)
        };
        diff(i).total_cmp(&diff(j))
    })
}

/// Abre, dibuja y resuelve el menú. Se abre con C sobre `canvas`; soltar C (o un clic) elige; Esc cancela.
pub fn update(app: &mut App, ui: &mut Ui, canvas: Rect) {
    let i = ui.input;
    let c = Key::Char('c');
    let Some(center) = app.radial else {
        let writing = app.tool == Tool::Text && app.text_at.is_some();
        if i.key(c) && !i.mods.ctrl && !i.mods.alt && !ui.state.typing() && !writing && canvas.contains(i.mouse.0, i.mouse.1) {
            // Centrado en el puntero, pero sin salirse del lienzo.
            let m = R2 + 30.0;
            let x = i.mouse.0.clamp(canvas.x + m, (canvas.right() - m).max(canvas.x + m));
            let y = i.mouse.1.clamp(canvas.y + m, (canvas.bottom() - m).max(canvas.y + m));
            app.radial = Some((x, y));
            app.hint = Some("apunta a un carácter y suelta C · Esc cancela".into());
        }
        return;
    };
    let chars = items(&app.doc.ramp);
    let hovered = pick(center, i.mouse, chars.len());
    if i.key(Key::Escape) {
        app.radial = None;
        return;
    }
    if i.key_up(c) || !i.held(c) || i.pressed {
        if let Some(k) = hovered {
            let ch = chars[k];
            app.brush.ch = ch;
            if !matches!(app.tool, Tool::Brush | Tool::Fill) {
                app.tool = Tool::Brush;
            }
            app.ok(format!("pincel: «{ch}»"));
        }
        app.radial = None;
        return;
    }
    draw(app, ui, center, &chars, hovered);
}

fn draw(app: &App, ui: &mut Ui, center: (f32, f32), chars: &[char], hovered: Option<usize>) {
    let t = ui.t;
    let a = ui.anim_from("radial.open", 0.0, 1.0);
    let scale = 0.75 + 0.25 * a;
    let mark = ui.overlay.mark();
    let (cx, cy) = center;
    let outer = if chars.len() > INNER { R2 } else { R1 };
    // Disco de fondo suave y anillo.
    ui.overlay.circle(cx, cy + 6.0, (outer + 30.0) * scale, [0, 0, 0, 40]);
    ui.overlay.circle(cx, cy, (outer + 26.0) * scale, with_alpha(t.panel, 0.94));
    ui.overlay.circle(cx, cy, 24.0 * scale, t.sel);
    for (k, ((ang, r), ch)) in slots(chars.len()).iter().zip(chars).enumerate() {
        let (x, y) = (cx + ang.cos() * r * scale, cy + ang.sin() * r * scale);
        let on = *ch == app.brush.ch;
        let hov = hovered == Some(k);
        let size = if hov { 36.0 } else { 30.0 };
        let cell = Rect::new(x - size / 2.0, y - size / 2.0, size, size);
        let fill = if hov { mix(t.sel, t.accent, 0.35) } else if on { mix(t.sel, t.accent, 0.18) } else { t.sel };
        ui.overlay.round_rect(cell, R_CTRL + 2.0, fill);
        if on || hov {
            ui.overlay.round_rect_stroke(cell, R_CTRL + 2.0, 1.0, t.accent);
        }
        let s = ch.to_string();
        let px = if hov { 19.0 } else { 16.0 };
        let w = ui.measure(FontId::Mono, px, &s, 0.0);
        let col = if hov || on { t.accent } else { t.text };
        draw_text(ui, x - w / 2.0, y, px, col, &s);
    }
    // Centro: el carácter que quedará en el pincel.
    let show = hovered.map(|k| chars[k]).unwrap_or(app.brush.ch).to_string();
    let w = ui.measure(FontId::Mono, 18.0, &show, 0.0);
    let col = if hovered.is_some() { t.text } else { t.muted };
    draw_text(ui, cx - w / 2.0, cy, 18.0, col, &show);
    ui.overlay.fade_since(mark, a);
}

/// Texto centrado verticalmente en la capa superpuesta.
fn draw_text(ui: &mut Ui, x: f32, cy: f32, px: f32, color: imago_render::Color, s: &str) {
    let fonts = ui.fonts;
    let baseline = (cy + fonts.cap_height(FontId::Mono, px) / 2.0).round();
    let top = baseline - fonts.ascent(FontId::Mono, px);
    ui.overlay.text(fonts, FontId::Mono, px, x, top, color, s);
}

#[cfg(test)]
mod tests {
    use super::*;
    use imago_render::{Fonts, Rect};
    use imago_ui::{Input, Key, UiState};

    #[test]
    fn one_ring_up_to_twelve_two_rings_beyond() {
        assert!(slots(8).iter().all(|s| s.1 == slots(8)[0].1), "un solo anillo");
        let s = slots(26);
        assert_eq!(s.len(), 26);
        assert_eq!(s.iter().filter(|x| x.1 == s[0].1).count(), 12, "anillo interior de 12");
        assert!(s[12].1 > s[0].1, "el resto va en un anillo exterior");
    }

    #[test]
    fn pick_follows_the_pointer_direction() {
        let c = (500.0, 400.0);
        let s = slots(8);
        for (i, (a, r)) in s.iter().enumerate() {
            let m = (c.0 + a.cos() * r, c.1 + a.sin() * r);
            assert_eq!(pick(c, m, 8), Some(i));
        }
        assert_eq!(pick(c, (c.0 + 5.0, c.1), 8), None, "en el centro no elige nada");
    }

    #[test]
    fn hold_c_point_and_release_picks_the_character() {
        let fonts = Fonts::load();
        let mut app = crate::state::tests_support::app();
        app.doc.ramp = " .:-=+*xoa0#%@".into();
        let canvas = Rect::new(300.0, 40.0, 800.0, 700.0);
        let mut st = UiState::default();
        let mut run = |app: &mut crate::state::App, inp: Input| {
            let mut ui = imago_ui::Ui::begin(&fonts, imago_ui::theme("especimen"), &inp, &mut st, (1440.0, 900.0));
            update(app, &mut ui, canvas);
            ui.end();
        };
        let c = (600.0, 400.0);
        run(&mut app, Input { mouse: c, keys: vec![Key::Char('c')], held: vec![Key::Char('c')], dt: 0.016, ..Default::default() });
        assert!(app.radial.is_some(), "C sobre el lienzo abre el menú");
        let items = items(&app.doc.ramp);
        let target = items.iter().position(|ch| *ch == 'x').unwrap();
        let (a, r) = slots(items.len())[target];
        let m = (c.0 + a.cos() * r, c.1 + a.sin() * r);
        run(&mut app, Input { mouse: m, held: vec![Key::Char('c')], dt: 0.016, ..Default::default() });
        run(&mut app, Input { mouse: m, keys_up: vec![Key::Char('c')], dt: 0.016, ..Default::default() });
        assert!(app.radial.is_none(), "soltar C cierra el menú");
        assert_eq!(app.brush.ch, 'x');
    }

    #[test]
    fn escape_cancels_and_c_outside_the_canvas_does_nothing() {
        let fonts = Fonts::load();
        let mut app = crate::state::tests_support::app();
        let before = app.brush.ch;
        let canvas = Rect::new(300.0, 40.0, 800.0, 700.0);
        let mut st = UiState::default();
        let mut run = |app: &mut crate::state::App, inp: Input| {
            let mut ui = imago_ui::Ui::begin(&fonts, imago_ui::theme("especimen"), &inp, &mut st, (1440.0, 900.0));
            update(app, &mut ui, canvas);
            ui.end();
        };
        run(&mut app, Input { mouse: (100.0, 400.0), keys: vec![Key::Char('c')], held: vec![Key::Char('c')], ..Default::default() });
        assert!(app.radial.is_none(), "fuera del lienzo no se abre");
        run(&mut app, Input { mouse: (600.0, 400.0), keys: vec![Key::Char('c')], held: vec![Key::Char('c')], ..Default::default() });
        run(&mut app, Input { mouse: (700.0, 400.0), keys: vec![Key::Escape], held: vec![Key::Char('c')], ..Default::default() });
        assert!(app.radial.is_none());
        assert_eq!(app.brush.ch, before, "Esc no cambia el pincel");
    }
}
