use imago_render::{hex, FontId, Fonts, Rect};
use imago_ui::*;

fn frame<R>(fonts: &Fonts, st: &mut UiState, input: &Input, f: impl FnOnce(&mut Ui) -> R) -> R {
    let mut ui = Ui::begin(fonts, theme("imago"), input, st, (1440.0, 900.0));
    let r = f(&mut ui);
    ui.end();
    r
}

fn at(x: f32, y: f32) -> Input {
    Input { mouse: (x, y), ..Input::default() }
}

#[test]
fn themes_match_mockup_tokens() {
    assert_eq!(THEMES.len(), 11);
    let ids: Vec<&str> = THEMES.iter().map(|t| t.id).collect();
    assert_eq!(ids, ["imago", "especimen", "grabado", "papel", "grafito", "fosforo", "ambar", "nord", "dracula", "solarized", "gruvbox"]);
    let t = theme("imago");
    assert_eq!((t.bg, t.panel, t.surf, t.line), (hex(0x101110), hex(0x161716), hex(0x0B0C0B), hex(0x2A2B29)));
    assert_eq!((t.text, t.muted, t.accent, t.ink, t.sel), (hex(0xF5F4ED), hex(0xA3A49B), hex(0xF5F4ED), hex(0x101110), hex(0x232422)));
    assert_eq!(theme("dracula").accent, hex(0xBD93F9));
    assert_eq!(theme("desconocido").id, "imago");
}

#[test]
fn button_clicks_only_on_release_inside() {
    let fonts = Fonts::load();
    let mut st = UiState::default();
    let r = Rect::new(10.0, 10.0, 100.0, 30.0);
    let press = Input { pressed: true, down: true, ..at(20.0, 20.0) };
    assert!(!frame(&fonts, &mut st, &press, |ui| ui.button("b", r, "OK").clicked));
    let release = Input { released: true, ..at(25.0, 20.0) };
    assert!(frame(&fonts, &mut st, &release, |ui| ui.button("b", r, "OK").clicked));
    // presionar dentro y soltar fuera no cuenta
    frame(&fonts, &mut st, &press, |ui| ui.button("b", r, "OK"));
    let away = Input { released: true, ..at(500.0, 500.0) };
    assert!(!frame(&fonts, &mut st, &away, |ui| ui.button("b", r, "OK").clicked));
}

#[test]
fn slider_drag_sets_and_clamps() {
    let fonts = Fonts::load();
    let mut st = UiState::default();
    let r = Rect::new(0.0, 0.0, 200.0, 20.0);
    let mut v = 0.3f32;
    let press = Input { pressed: true, down: true, ..at(100.0, 10.0) };
    assert!(frame(&fonts, &mut st, &press, |ui| ui.slider("s", r, &mut v, 0.0, 2.0, 0.05)));
    assert!((v - 1.0).abs() < 0.06);
    let drag = Input { down: true, ..at(900.0, 300.0) };
    frame(&fonts, &mut st, &drag, |ui| ui.slider("s", r, &mut v, 0.0, 2.0, 0.05));
    assert_eq!(v, 2.0);
    let drag = Input { down: true, ..at(-50.0, 300.0) };
    frame(&fonts, &mut st, &drag, |ui| ui.slider("s", r, &mut v, 0.0, 2.0, 0.05));
    assert_eq!(v, 0.0);
}

#[test]
fn dropdown_opens_selects_and_closes() {
    let fonts = Fonts::load();
    let mut st = UiState::default();
    let r = Rect::new(10.0, 10.0, 120.0, 26.0);
    let opts = ["Ninguno", "Floyd–Steinberg"];
    let click = |x, y| (Input { pressed: true, down: true, ..at(x, y) }, Input { released: true, ..at(x, y) });
    let (p, rl) = click(20.0, 20.0);
    frame(&fonts, &mut st, &p, |ui| ui.dropdown("d", r, &opts, 0));
    frame(&fonts, &mut st, &rl, |ui| ui.dropdown("d", r, &opts, 0));
    assert!(st.popup_open("d"));
    // la segunda opción está debajo del control
    let (p, rl) = click(20.0, 10.0 + 26.0 + 4.0 + 28.0 + 14.0);
    frame(&fonts, &mut st, &p, |ui| ui.dropdown("d", r, &opts, 0));
    let picked = frame(&fonts, &mut st, &rl, |ui| ui.dropdown("d", r, &opts, 0));
    assert_eq!(picked, Some(1));
    assert!(!st.popup_open("d"));
    // abrir y hacer clic afuera lo cierra sin elegir
    let (p, rl) = click(20.0, 20.0);
    frame(&fonts, &mut st, &p, |ui| ui.dropdown("d", r, &opts, 0));
    frame(&fonts, &mut st, &rl, |ui| ui.dropdown("d", r, &opts, 0));
    let (p, _) = click(800.0, 800.0);
    assert_eq!(frame(&fonts, &mut st, &p, |ui| ui.dropdown("d", r, &opts, 0)), None);
    assert!(!st.popup_open("d"));
}

#[test]
fn open_popup_blocks_widgets_underneath() {
    let fonts = Fonts::load();
    let mut st = UiState::default();
    let dd = Rect::new(10.0, 10.0, 120.0, 26.0);
    let under = Rect::new(10.0, 40.0, 120.0, 30.0);
    let opts = ["a", "b", "c"];
    for inp in [Input { pressed: true, down: true, ..at(20.0, 20.0) }, Input { released: true, ..at(20.0, 20.0) }] {
        frame(&fonts, &mut st, &inp, |ui| ui.dropdown("d", dd, &opts, 0));
    }
    let p = Input { pressed: true, down: true, ..at(20.0, 50.0) };
    let rl = Input { released: true, ..at(20.0, 50.0) };
    frame(&fonts, &mut st, &p, |ui| {
        ui.button("u", under, "x");
        ui.dropdown("d", dd, &opts, 0)
    });
    let clicked = frame(&fonts, &mut st, &rl, |ui| {
        let c = ui.button("u", under, "x").clicked;
        ui.dropdown("d", dd, &opts, 0);
        c
    });
    assert!(!clicked);
}

#[test]
fn blocked_ui_ignores_input() {
    let fonts = Fonts::load();
    let mut st = UiState::default();
    let r = Rect::new(0.0, 0.0, 50.0, 50.0);
    let p = Input { pressed: true, down: true, ..at(10.0, 10.0) };
    let rl = Input { released: true, ..at(10.0, 10.0) };
    frame(&fonts, &mut st, &p, |ui| {
        ui.set_blocked(true);
        ui.button("b", r, "x")
    });
    let c = frame(&fonts, &mut st, &rl, |ui| {
        ui.set_blocked(true);
        ui.button("b", r, "x").clicked
    });
    assert!(!c);
}

#[test]
fn text_field_edits_when_focused() {
    let fonts = Fonts::load();
    let mut st = UiState::default();
    let r = Rect::new(0.0, 0.0, 200.0, 28.0);
    let mut s = String::from("ab");
    for inp in [Input { pressed: true, down: true, ..at(5.0, 5.0) }, Input { released: true, ..at(5.0, 5.0) }] {
        frame(&fonts, &mut st, &inp, |ui| ui.text_field("t", r, &mut s));
    }
    let typing = Input { text: "cñ".into(), ..at(5.0, 5.0) };
    assert!(frame(&fonts, &mut st, &typing, |ui| ui.text_field("t", r, &mut s)));
    assert_eq!(s, "abcñ");
    let bs = Input { keys: vec![Key::Backspace], ..at(5.0, 5.0) };
    frame(&fonts, &mut st, &bs, |ui| ui.text_field("t", r, &mut s));
    assert_eq!(s, "abc");
    let esc = Input { keys: vec![Key::Escape], text: "z".into(), ..at(5.0, 5.0) };
    frame(&fonts, &mut st, &esc, |ui| ui.text_field("t", r, &mut s));
    let more = Input { text: "q".into(), ..at(5.0, 5.0) };
    frame(&fonts, &mut st, &more, |ui| ui.text_field("t", r, &mut s));
    assert!(!s.ends_with('q'));
}

// ---------- 0.3: componentes con jerarquía ----------

/// Dibuja un cuadro con el tema Espécimen y devuelve la lista de dibujo y el resultado.
fn especimen<R>(fonts: &Fonts, input: &Input, f: impl FnOnce(&mut Ui) -> R) -> (imago_render::DrawList, R) {
    let mut st = UiState::default();
    let mut ui = Ui::begin(fonts, theme("especimen"), input, &mut st, (1440.0, 900.0));
    let r = f(&mut ui);
    let (dl, _) = ui.end();
    (dl, r)
}

#[test]
fn heading_uses_serif_and_mono() {
    let fonts = Fonts::load();
    let (dl, w) = especimen(&fonts, &at(-10.0, -10.0), |ui| ui.heading(16.0, 20.0, "01", "Capas"));
    assert!(dl.uses_font(FontId::Serif) && dl.uses_font(FontId::Mono));
    let want = fonts.measure(FontId::Mono, 11.0, "01", 0.0) + 8.0 + fonts.measure(FontId::Serif, 15.0, "Capas", 0.0);
    assert!((w - want).abs() < 0.5, "{w} vs {want}");
}

#[test]
fn dialog_title_uses_serif_20() {
    let fonts = Fonts::load();
    let (dl, w) = especimen(&fonts, &at(-10.0, -10.0), |ui| ui.dialog_title(16.0, 20.0, "Ajustes"));
    assert!(dl.uses_font(FontId::Serif));
    assert!((w - fonts.measure(FontId::Serif, 20.0, "Ajustes", 0.0)).abs() < 0.5);
}

#[test]
fn primary_button_paints_special() {
    let fonts = Fonts::load();
    let t = theme("especimen");
    let (dl, _) = especimen(&fonts, &at(-10.0, -10.0), |ui| ui.button_primary("r", Rect::new(0.0, 0.0, 200.0, 40.0), "RENDERIZAR →"));
    assert!(dl.uses_color(t.special) && dl.uses_color(t.special_ink));
    assert!(!dl.uses_color(t.accent));
}

#[test]
fn primary_button_clicks() {
    let fonts = Fonts::load();
    let mut st = UiState::default();
    let r = Rect::new(0.0, 0.0, 200.0, 40.0);
    frame(&fonts, &mut st, &Input { pressed: true, down: true, ..at(20.0, 20.0) }, |ui| ui.button_primary("r", r, "OK"));
    assert!(frame(&fonts, &mut st, &Input { released: true, ..at(20.0, 20.0) }, |ui| ui.button_primary("r", r, "OK").clicked));
}

#[test]
fn tertiary_button_has_no_fill() {
    let fonts = Fonts::load();
    let t = theme("especimen");
    let (dl, _) = especimen(&fonts, &at(-10.0, -10.0), |ui| ui.button_tertiary("s", Rect::new(0.0, 0.0, 80.0, 28.0), "Saltar"));
    assert!(dl.uses_color(t.muted));
    assert!(!dl.uses_color(t.sel) && !dl.uses_color(t.line));
    let (dl, _) = especimen(&fonts, &at(10.0, 10.0), |ui| ui.button_tertiary("s", Rect::new(0.0, 0.0, 80.0, 28.0), "Saltar"));
    assert!(dl.uses_color(t.text) && !dl.uses_color(t.sel));
}

#[test]
fn active_icon_button_uses_sel_and_accent() {
    let fonts = Fonts::load();
    let t = theme("especimen");
    let (dl, _) = especimen(&fonts, &at(-10.0, -10.0), |ui| ui.icon_button("i", Rect::new(0.0, 0.0, 40.0, 40.0), Icon::Select, 18.0, true, false));
    assert!(dl.uses_color(t.sel) && dl.uses_color(t.accent));
    assert!(!dl.uses_color(t.ink));
}

#[test]
fn slider_uses_text_not_accent() {
    let fonts = Fonts::load();
    let t = theme("especimen");
    let mut v = 0.5;
    let (dl, _) = especimen(&fonts, &at(-10.0, -10.0), |ui| ui.slider("s", Rect::new(0.0, 0.0, 200.0, 20.0), &mut v, 0.0, 1.0, 0.1));
    assert!(dl.uses_color(t.text) && dl.uses_color(t.line));
    assert!(!dl.uses_color(t.accent));
}

fn tick(dt: f32) -> Input {
    Input { dt, ..Input::default() }
}

#[test]
fn anim_starts_at_from_and_eases_to_target() {
    let fonts = Fonts::load();
    let mut st = UiState::default();
    let first = frame(&fonts, &mut st, &tick(0.016), |ui| ui.anim_from("dlg", 0.0, 1.0));
    assert!(first > 0.0 && first < 0.5, "primer cuadro cerca del inicio: {first}");
    assert!(st.animating(), "pide más cuadros mientras se mueve");
    let mut v = first;
    for _ in 0..40 {
        let nv = frame(&fonts, &mut st, &tick(0.016), |ui| ui.anim_from("dlg", 0.0, 1.0));
        assert!(nv >= v, "avanza sin retroceder");
        v = nv;
    }
    assert_eq!(v, 1.0, "llega al destino en ~0,6 s");
    frame(&fonts, &mut st, &tick(0.016), |ui| ui.anim_from("dlg", 0.0, 1.0));
    assert!(!st.animating(), "quieto ya no pide cuadros");
}

#[test]
fn anim_restarts_after_a_frame_without_use() {
    let fonts = Fonts::load();
    let mut st = UiState::default();
    for _ in 0..60 {
        frame(&fonts, &mut st, &tick(0.016), |ui| ui.anim_from("dlg", 0.0, 1.0));
    }
    frame(&fonts, &mut st, &tick(0.016), |_| ());
    let again = frame(&fonts, &mut st, &tick(0.016), |ui| ui.anim_from("dlg", 0.0, 1.0));
    assert!(again < 0.5, "al reabrir, el diálogo vuelve a entrar: {again}");
}

#[test]
fn anim_follows_a_moving_target() {
    let fonts = Fonts::load();
    let mut st = UiState::default();
    frame(&fonts, &mut st, &tick(0.016), |ui| ui.anim("x", 100.0));
    let v = frame(&fonts, &mut st, &tick(0.016), |ui| ui.anim("x", 200.0));
    assert!(v > 100.0 && v < 200.0, "se desliza hacia el nuevo destino: {v}");
}

#[test]
fn secondary_button_is_filled_without_line() {
    let fonts = Fonts::load();
    let t = theme("especimen");
    let (dl, _) = especimen(&fonts, &at(-10.0, -10.0), |ui| ui.button("b", Rect::new(0.0, 0.0, 100.0, 32.0), "Cancelar"));
    assert!(dl.uses_color(t.sel), "relleno suave");
    assert!(!dl.uses_color(t.line), "sin borde de línea");
}

#[test]
fn dropdown_and_its_popup_have_no_line() {
    let fonts = Fonts::load();
    let t = theme("especimen");
    let mut st = UiState::default();
    let r = Rect::new(10.0, 10.0, 160.0, 28.0);
    let opts = ["Ninguno", "Floyd–Steinberg"];
    let i = |ui: &mut Ui| {
        ui.dropdown("d", r, &opts, 0);
    };
    let press = Input { pressed: true, down: true, ..at(20.0, 20.0) };
    let mut ui = Ui::begin(&fonts, t, &press, &mut st, (1440.0, 900.0));
    i(&mut ui);
    ui.end();
    let release = Input { released: true, dt: 0.5, ..at(20.0, 20.0) };
    let mut ui = Ui::begin(&fonts, t, &release, &mut st, (1440.0, 900.0));
    i(&mut ui);
    let (dl, _) = ui.end();
    assert!(st.popup_open("d"));
    assert!(dl.uses_color(t.sel));
    assert!(!dl.uses_color(t.line), "ni el control ni la lista dibujan bordes");
}

#[test]
fn text_field_shows_accent_only_when_focused() {
    let fonts = Fonts::load();
    let t = theme("especimen");
    let mut s = String::from("abc");
    let (dl, _) = especimen(&fonts, &at(-10.0, -10.0), |ui| ui.text_field("f", Rect::new(0.0, 0.0, 160.0, 30.0), &mut s));
    assert!(!dl.uses_color(t.line) && !dl.uses_color(t.accent));
}

#[test]
fn anim_completes_after_a_long_pause() {
    let fonts = Fonts::load();
    let mut st = UiState::default();
    let v = frame(&fonts, &mut st, &tick(1.0), |ui| ui.anim_from("dlg", 0.0, 1.0));
    assert_eq!(v, 1.0, "tras una pausa larga (o en una captura) ya está en su sitio");
}
