//! Tutorial guiado: resalta una zona de la interfaz por paso y explica qué hace.
use super::wrap;
use crate::state::App;
use imago_doc::DocKind;
use imago_render::{with_alpha, FontId, Rect};
use imago_ui::{
    style::{R_CARD, R_CTRL},
    Key, Ui,
};

/// (zona, título, texto). La zona «timeline» se cambia por «charset» en el editor de imagen.
pub const STEPS: [(&str, &str, &str); 7] = [
    ("import", "1 · Trae una fuente", "Importa una foto (o un video / GIF en el editor de video). IMAGO la convierte en caracteres. También puedes empezar a dibujar sobre el lienzo en blanco."),
    ("layers", "2 · Capas", "Cada fila dice qué hace. Clic: la editas (el panel derecho muestra sus parámetros). El ojo la muestra u oculta; la rueda sobre la fila cambia su opacidad."),
    ("add", "3 · Añadir y quitar capas", "+ añade Dibujo a mano, Pintura de color o Generativo (planeta). La papelera elimina la capa activa; Ctrl+Z la recupera."),
    ("tools", "4 · Herramientas", "Pincel de caracteres, borrador, pintar color, relleno, texto, cuentagotas y selección (para copiar, cortar y mover). [ y ] cambian el tamaño del pincel."),
    ("params", "5 · Parámetros de la capa", "Columnas, gamma, contraste… y la tinta del lienzo: «original» conserva el color de la imagen; las demás la tiñen."),
    ("timeline", "6 · Línea de tiempo", "Miniaturas del clip: arrastra las asas para recortar. Clic en una pista pone una clave del parámetro en ese cuadro; Espacio reproduce en bucle."),
    ("export", "7 · Exportar", "Elige el formato y pulsa RENDERIZAR. Pulsa ? (o F1) cuando quieras ver todos los atajos. El tutorial vuelve desde Ayuda → Tutorial."),
];

fn step_zone(app: &App, i: usize) -> &'static str {
    match STEPS[i].0 {
        "timeline" if app.doc.kind == DocKind::Image => "charset",
        z => z,
    }
}

fn step_text(app: &App, i: usize) -> (&'static str, &'static str) {
    if STEPS[i].0 == "timeline" && app.doc.kind == DocKind::Image {
        return ("6 · Charset", "Los caracteres ordenados de menos a más tinta. Clic en uno para usarlo en el pincel; los presets cambian el estilo de toda la conversión.");
    }
    (STEPS[i].1, STEPS[i].2)
}

pub fn finish(app: &mut App) {
    app.tutorial = None;
    if !app.settings.tutorial_done {
        app.settings.tutorial_done = true;
        app.settings.save();
    }
}

pub fn draw(app: &mut App, ui: &mut Ui, full: Rect) {
    let Some(step) = app.tutorial else { return };
    if step >= STEPS.len() {
        finish(app);
        return;
    }
    let t = ui.t;
    let zone = step_zone(app, step);
    let hl = app.zones.iter().find(|(n, _)| *n == zone).map(|z| z.1).unwrap_or(full.centered(0.0, 0.0));
    let target = hl.inset(-4.0).intersect(&full);
    // El resaltado se desliza de una zona a la siguiente en vez de saltar.
    let hl = Rect::new(ui.anim("tut.hx", target.x), ui.anim("tut.hy", target.y), ui.anim("tut.hw", target.w), ui.anim("tut.hh", target.h));
    let fade_in = ui.anim_from("tut.veil", 0.0, 1.0);
    // Velo alrededor de la zona.
    let veil = with_alpha([0, 0, 0, 255], 0.62 * fade_in);
    ui.dl.rect(Rect::new(full.x, full.y, full.w, hl.y - full.y), veil);
    ui.dl.rect(Rect::new(full.x, hl.bottom(), full.w, full.bottom() - hl.bottom()), veil);
    ui.dl.rect(Rect::new(full.x, hl.y, hl.x - full.x, hl.h), veil);
    ui.dl.rect(Rect::new(hl.right(), hl.y, full.right() - hl.right(), hl.h), veil);
    ui.dl.round_rect_stroke(hl, R_CTRL + 2.0, 2.0, with_alpha(t.accent, fade_in));

    // Tarjeta junto a la zona.
    let (title, body) = step_text(app, step);
    let cw = 340.0;
    let lines = wrap(ui.fonts, FontId::Ui, 12.0, body, cw - 40.0);
    let ch = 20.0 + 22.0 + 12.0 + lines.len() as f32 * 18.0 + 20.0 + 32.0 + 20.0;
    let tl = target;
    let mut cx = tl.right() + 16.0;
    if cx + cw > full.right() - 12.0 {
        cx = tl.x - 16.0 - cw;
    }
    let mut cy = tl.y;
    if cx < full.x + 12.0 {
        cx = (tl.x + tl.w / 2.0 - cw / 2.0).clamp(full.x + 12.0, full.right() - cw - 12.0);
        cy = if tl.bottom() + 16.0 + ch < full.bottom() { tl.bottom() + 16.0 } else { tl.y - 16.0 - ch };
    }
    let cy = cy.clamp(full.y + 12.0, full.bottom() - ch - 12.0);
    // La tarjeta viaja junto al resaltado; su texto entra con un fundido en cada paso.
    let card = Rect::new(ui.anim("tut.cx", cx).round(), ui.anim("tut.cy", cy).round(), cw, ui.anim("tut.ch", ch).round());
    let card_mark = ui.dl.mark();
    super::soft_shadow(&mut ui.dl, card, R_CARD + 2.0);
    ui.dl.round_rect(card, R_CARD + 2.0, t.panel);
    let text_in = ui.anim_from(&format!("tut.step.{step}"), 0.0, 1.0);
    let text_mark = ui.dl.mark();
    let x = card.x + 20.0;
    let mut y = card.y + 20.0;
    let n = format!("{} / {}", step + 1, STEPS.len());
    ui.text_v(FontId::Serif, 15.0, x, y + 9.0, t.text, title, 0.0);
    let nw = ui.measure(FontId::Mono, 10.0, &n, 0.0);
    ui.text_v(FontId::Mono, 10.0, card.right() - 20.0 - nw, y + 9.0, t.muted, &n, 0.0);
    y += 22.0 + 12.0;
    for l in &lines {
        ui.text_v(FontId::Ui, 12.0, x, y + 8.0, t.muted, l, 0.0);
        y += 18.0;
    }
    y += 20.0;
    let last = step + 1 == STEPS.len();
    let next = Rect::new(card.right() - 20.0 - 130.0, y, 130.0, 32.0);
    let skip = Rect::new(x, y, 72.0, 32.0);
    let go = ui.button_primary("tut.next", next, if last { "Empezar →" } else { "Siguiente →" }).clicked;
    let back = step > 0 && ui.button_tertiary("tut.back", Rect::new(next.x - 8.0 - 80.0, y, 80.0, 32.0), "← Atrás").clicked;
    let quit = !last && ui.button_tertiary("tut.skip", skip, "Saltar").clicked;
    ui.dl.fade_since(text_mark, text_in);
    ui.dl.shift_since(text_mark, (1.0 - text_in) * 10.0, 0.0);
    ui.dl.fade_since(card_mark, fade_in);
    if go || ui.input.key(Key::Enter) || ui.input.key(Key::Right) {
        if last {
            finish(app);
        } else {
            app.tutorial = Some(step + 1);
        }
    } else if back || (ui.input.key(Key::Left) && step > 0) {
        app.tutorial = Some(step - 1);
    } else if quit || ui.input.key(Key::Escape) {
        finish(app);
    }
}
