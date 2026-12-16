//! Tutorial guiado: resalta una zona de la interfaz por paso y explica qué hace.
use super::wrap;
use crate::state::App;
use imago_doc::DocKind;
use imago_render::{with_alpha, FontId, Rect};
use imago_ui::{Key, Ui};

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
    let hl = hl.inset(-4.0).intersect(&full);
    // Velo alrededor de la zona.
    let veil = with_alpha([0, 0, 0, 255], 0.62);
    ui.dl.rect(Rect::new(full.x, full.y, full.w, hl.y - full.y), veil);
    ui.dl.rect(Rect::new(full.x, hl.bottom(), full.w, full.bottom() - hl.bottom()), veil);
    ui.dl.rect(Rect::new(full.x, hl.y, hl.x - full.x, hl.h), veil);
    ui.dl.rect(Rect::new(hl.right(), hl.y, full.right() - hl.right(), hl.h), veil);
    ui.dl.rect_stroke(hl, 2.0, t.accent);

    // Tarjeta junto a la zona.
    let (title, body) = step_text(app, step);
    let cw = 340.0;
    let lines = wrap(ui.fonts, FontId::Ui, 12.0, body, cw - 40.0);
    let ch = 20.0 + 22.0 + 12.0 + lines.len() as f32 * 18.0 + 20.0 + 32.0 + 20.0;
    let mut cx = hl.right() + 16.0;
    if cx + cw > full.right() - 12.0 {
        cx = hl.x - 16.0 - cw;
    }
    let mut cy = hl.y;
    if cx < full.x + 12.0 {
        cx = (hl.x + hl.w / 2.0 - cw / 2.0).clamp(full.x + 12.0, full.right() - cw - 12.0);
        cy = if hl.bottom() + 16.0 + ch < full.bottom() { hl.bottom() + 16.0 } else { hl.y - 16.0 - ch };
    }
    let cy = cy.clamp(full.y + 12.0, full.bottom() - ch - 12.0);
    let card = Rect::new(cx.round(), cy.round(), cw, ch);
    ui.dl.round_rect(Rect::new(card.x, card.y + 14.0, card.w, card.h), 8.0, with_alpha([0, 0, 0, 255], 0.35));
    ui.dl.round_rect(card, 6.0, t.panel);
    ui.dl.round_rect_stroke(card, 6.0, 1.0, t.accent);
    let x = card.x + 20.0;
    let mut y = card.y + 20.0;
    let n = format!("{} / {}", step + 1, STEPS.len());
    ui.text_v(FontId::UiSemi, 14.0, x, y + 9.0, t.text, title, 0.0);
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
    let go = ui.button_styled("tut.next", next, if last { "Empezar →" } else { "Siguiente →" }, Some(t.accent), t.ink, t.accent, FontId::UiMedium, 12.0).clicked;
    let back = step > 0 && ui.button_styled("tut.back", Rect::new(next.x - 8.0 - 80.0, y, 80.0, 32.0), "← Atrás", None, t.text, t.line, FontId::UiMedium, 12.0).clicked;
    let quit = !last && ui.button_styled("tut.skip", skip, "Saltar", None, t.muted, t.line, FontId::UiMedium, 12.0).clicked;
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
