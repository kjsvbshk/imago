use crate::icons::Icon;
use crate::input::{Input, Key};
use crate::style::{mix, FS_DATA, FS_DIALOG, FS_SECTION, FS_UI, R_CARD, R_CTRL, SP};
use crate::theme::Theme;
use imago_render::{with_alpha, Color, DrawList, FontId, Fonts, Rect};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

type Id = u64;

fn id_of(s: &str) -> Id {
    let mut h = DefaultHasher::new();
    s.hash(&mut h);
    h.finish()
}

/// Cursor del ratón que pide la interfaz.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Cursor {
    #[default]
    Default,
    Pointer,
    Text,
    Crosshair,
    Move,
    Grab,
    ResizeEw,
}

#[derive(Clone, Copy, Debug)]
struct Popup {
    id: Id,
    owner: Rect,
    rect: Rect,
    seen: bool,
}

/// Estado que persiste entre cuadros (qué control está activo, foco, menú abierto).
#[derive(Default)]
pub struct UiState {
    active: Option<Id>,
    focus: Option<Id>,
    popup: Option<Popup>,
    /// Valores animados: (valor, usado en este cuadro).
    tweens: std::collections::HashMap<Id, (f32, bool)>,
    moving: bool,
}

impl UiState {
    pub fn popup_open(&self, name: &str) -> bool {
        self.popup.is_some_and(|p| p.id == id_of(name))
    }
    pub fn any_popup(&self) -> bool {
        self.popup.is_some()
    }
    pub fn close_popups(&mut self) {
        self.popup = None;
    }
    /// Hay un campo de texto con foco (los atajos de una letra no deben dispararse).
    pub fn typing(&self) -> bool {
        self.focus.is_some()
    }
    /// Alguna animación sigue en marcha: hay que dibujar otro cuadro.
    pub fn animating(&self) -> bool {
        self.moving
    }
    /// Algún control está siendo arrastrado.
    pub fn dragging(&self) -> bool {
        self.active.is_some()
    }
}

/// Resultado de interactuar con un control.
#[derive(Clone, Copy, Debug, Default)]
pub struct Response {
    pub hovered: bool,
    pub pressed: bool,
    pub clicked: bool,
    pub dragging: bool,
    pub right_clicked: bool,
}

/// Un cuadro de interfaz: se crea con `begin`, se dibujan controles y se cierra con `end`.
pub struct Ui<'a> {
    pub dl: DrawList,
    pub overlay: DrawList,
    pub fonts: &'a Fonts,
    pub t: Theme,
    pub input: &'a Input,
    pub state: &'a mut UiState,
    pub size: (f32, f32),
    pub cursor: Cursor,
    blocked: bool,
    popup_block: bool,
    in_popup: bool,
}

const ITEM_H: f32 = 28.0;

impl<'a> Ui<'a> {
    pub fn begin(fonts: &'a Fonts, t: Theme, input: &'a Input, state: &'a mut UiState, size: (f32, f32)) -> Ui<'a> {
        let (mx, my) = input.mouse;
        let popup_block = state.popup.is_some_and(|p| p.rect.contains(mx, my));
        if let Some(p) = &mut state.popup {
            p.seen = false;
        }
        state.moving = false;
        state.tweens.values_mut().for_each(|t| t.1 = false);
        Ui {
            dl: DrawList::default(),
            overlay: DrawList::default(),
            fonts,
            t,
            input,
            state,
            size,
            cursor: Cursor::Default,
            blocked: false,
            popup_block,
            in_popup: false,
        }
    }

    /// Termina el cuadro: cierra menús por clic afuera y devuelve la lista de dibujo final.
    pub fn end(mut self) -> (DrawList, Cursor) {
        let (mx, my) = self.input.mouse;
        if let Some(p) = self.state.popup {
            let outside = !p.rect.contains(mx, my) && !p.owner.contains(mx, my);
            if !p.seen || (self.input.pressed && outside) || self.input.key(Key::Escape) {
                self.state.popup = None;
            }
        }
        if self.input.released || !self.input.down {
            self.state.active = None;
        }
        self.state.tweens.retain(|_, t| t.1);
        let overlay = std::mem::take(&mut self.overlay);
        self.dl.append(overlay);
        (self.dl, self.cursor)
    }

    /// Valor que se desliza suavemente hacia `target` (≈0,2 s). La primera vez vale `target`.
    pub fn anim(&mut self, id: &str, target: f32) -> f32 {
        self.anim_from(id, target, target)
    }

    /// Como [`Ui::anim`], pero la primera vez (o tras un cuadro sin usarse) parte de `from`:
    /// así un diálogo que se abre entra con un fundido.
    pub fn anim_from(&mut self, id: &str, from: f32, target: f32) -> f32 {
        let dt = self.input.dt;
        let k = if dt >= 1.0 { 1.0 } else { 1.0 - (-dt.clamp(0.0, 0.1) / 0.07).exp() };
        let e = self.state.tweens.entry(id_of(id)).or_insert((from, true));
        let mut v = e.0 + (target - e.0) * k;
        if (target - v).abs() <= 1e-3 * target.abs().max(1.0) {
            v = target;
        }
        *e = (v, true);
        if v != target {
            self.state.moving = true;
        }
        v
    }

    /// Bloquea (o libera) la entrada de los controles que se dibujen a continuación (p. ej. bajo un diálogo).
    pub fn set_blocked(&mut self, b: bool) {
        self.blocked = b;
    }

    pub fn mouse(&self) -> (f32, f32) {
        self.input.mouse
    }

    /// ¿El ratón está sobre `r` y nada lo tapa?
    pub fn hover(&self, r: Rect) -> bool {
        let (mx, my) = self.input.mouse;
        if self.blocked || (self.popup_block && !self.in_popup) {
            return false;
        }
        let clip = if self.in_popup { self.overlay.current_clip() } else { self.dl.current_clip() };
        r.contains(mx, my) && clip.contains(mx, my)
    }

    pub fn interact(&mut self, id: &str, r: Rect) -> Response {
        self.interact_id(id_of(id), r)
    }

    fn interact_id(&mut self, hid: Id, r: Rect) -> Response {
        let hovered = self.hover(r);
        let mut resp = Response { hovered, ..Default::default() };
        if hovered && self.input.pressed {
            self.state.active = Some(hid);
            resp.pressed = true;
            if self.state.focus != Some(hid) {
                self.state.focus = None;
            }
        }
        let active = self.state.active == Some(hid);
        resp.clicked = active && self.input.released && hovered;
        resp.dragging = active && self.input.down;
        resp.right_clicked = hovered && self.input.right_pressed;
        if hovered {
            self.cursor = Cursor::Pointer;
        }
        resp
    }

    // ---------- texto ----------

    /// Texto con su centro vertical en `cy` (centra por la altura de mayúsculas, como un `align-items: center`).
    #[allow(clippy::too_many_arguments)]
    pub fn text_v(&mut self, font: FontId, px: f32, x: f32, cy: f32, color: Color, s: &str, tracking: f32) -> f32 {
        let baseline = (cy + self.fonts.cap_height(font, px) / 2.0).round();
        let top = baseline - self.fonts.ascent(font, px);
        let dl = if self.in_popup { &mut self.overlay } else { &mut self.dl };
        dl.text_spaced(self.fonts, font, px, x, top, color, s, tracking)
    }

    pub fn measure(&self, font: FontId, px: f32, s: &str, tracking: f32) -> f32 {
        self.fonts.measure(font, px, s, tracking)
    }

    /// Texto alineado dentro de `r`: `align` 0 = izquierda, 0.5 = centro, 1 = derecha.
    #[allow(clippy::too_many_arguments)]
    pub fn text_in(&mut self, r: Rect, font: FontId, px: f32, color: Color, s: &str, align: f32, tracking: f32) {
        let w = self.measure(font, px, s, tracking);
        let x = r.x + (r.w - w) * align;
        self.text_v(font, px, x.round(), r.y + r.h / 2.0, color, s, tracking);
    }

    /// Etiqueta de sección del mockup: JetBrains Mono 10 px, espaciado 0.16 em, color atenuado.
    pub fn section(&mut self, x: f32, cy: f32, s: &str) {
        let c = self.t.muted;
        self.text_v(FontId::Mono, 10.0, x, cy, c, s, 0.16);
    }

    /// Título de sección 0.3: número en mono atenuado y título en serif («01 Capas»). Devuelve el ancho total.
    pub fn heading(&mut self, x: f32, cy: f32, num: &str, title: &str) -> f32 {
        let (muted, text) = (self.t.muted, self.t.text);
        let w = self.text_v(FontId::Mono, FS_DATA, x, cy, muted, num, 0.0) + SP[1];
        w + self.text_v(FontId::Serif, FS_SECTION, x + w, cy, text, title, 0.0)
    }

    /// Título de diálogo 0.3 (serif 20). Devuelve el ancho.
    pub fn dialog_title(&mut self, x: f32, cy: f32, title: &str) -> f32 {
        let text = self.t.text;
        self.text_v(FontId::Serif, FS_DIALOG, x, cy, text, title, 0.0)
    }

    /// Acción primaria (RENDERIZAR, Cerrar): relleno `special`, texto `special_ink` en mono espaciado.
    pub fn button_primary(&mut self, id: &str, r: Rect, label: &str) -> Response {
        let resp = self.interact(id, r);
        let (sp, ink) = (self.t.special, self.t.special_ink);
        let dl = self.layer();
        dl.round_rect(r, R_CTRL, sp);
        if resp.hovered {
            dl.round_rect(r, R_CTRL, with_alpha(ink, 0.12));
        }
        self.text_in(r, FontId::MonoBold, 12.0, ink, label, 0.5, 0.12);
        resp
    }

    /// Acción terciaria: solo texto, sin relleno ni borde (Saltar, Anterior).
    pub fn button_tertiary(&mut self, id: &str, r: Rect, label: &str) -> Response {
        let resp = self.interact(id, r);
        let c = if resp.hovered { self.t.text } else { self.t.muted };
        self.text_in(r, FontId::Ui, FS_UI, c, label, 0.5, 0.0);
        resp
    }

    fn layer(&mut self) -> &mut DrawList {
        if self.in_popup {
            &mut self.overlay
        } else {
            &mut self.dl
        }
    }

    // ---------- controles ----------

    /// Botón con borde de 1 px y texto centrado (Inter 12).
    pub fn button(&mut self, id: &str, r: Rect, label: &str) -> Response {
        let (line, text) = (self.t.line, self.t.text);
        self.button_styled(id, r, label, None, text, line, FontId::Ui, 12.0)
    }

    /// Botón con colores y fuente explícitos; `bg = None` es transparente.
    #[allow(clippy::too_many_arguments)]
    pub fn button_styled(&mut self, id: &str, r: Rect, label: &str, bg: Option<Color>, fg: Color, border: Color, font: FontId, px: f32) -> Response {
        let resp = self.interact(id, r);
        let (sel, line, text) = (self.t.sel, self.t.line, self.t.text);
        let dl = self.layer();
        // Sin bordes de línea: un borde `line` pide un control relleno; otro color (acento) marca el activo.
        let filled = border == line;
        match bg {
            Some(c) => dl.round_rect(r, R_CTRL, c),
            None if filled || resp.hovered => dl.round_rect(r, R_CTRL, sel),
            None => {}
        }
        if resp.hovered && (bg.is_some() || filled) {
            dl.round_rect(r, R_CTRL, with_alpha(text, 0.06));
        }
        if !filled && border[3] > 0 {
            dl.round_rect_stroke(r, R_CTRL, 1.0, border);
        }
        self.text_in(r, font, px, fg, label, 0.5, 0.0);
        resp
    }

    /// Botón cuadrado con ícono; `on` (herramienta activa) lo marca con fondo `sel` e ícono en el acento.
    pub fn icon_button(&mut self, id: &str, r: Rect, icon: Icon, size: f32, on: bool, border: bool) -> Response {
        let resp = self.interact(id, r);
        let (accent, text, sel, line) = (self.t.accent, self.t.text, self.t.sel, self.t.line);
        let _ = line;
        let dl = self.layer();
        if on || resp.hovered || border {
            dl.round_rect(r, R_CTRL, sel);
        }
        if border && resp.hovered {
            dl.round_rect(r, R_CTRL, with_alpha(text, 0.06));
        }
        icon.draw(dl, r, size, if on { accent } else { text });
        resp
    }

    /// Slider horizontal como el `input[type=range]` del mockup. Devuelve `true` si cambió.
    #[allow(clippy::too_many_arguments)]
    pub fn slider(&mut self, id: &str, r: Rect, v: &mut f32, min: f32, max: f32, step: f32) -> bool {
        let resp = self.interact(id, r);
        let old = *v;
        if resp.dragging || resp.pressed {
            let t = ((self.input.mouse.0 - r.x - 8.0) / (r.w - 16.0)).clamp(0.0, 1.0);
            let mut nv = min + t * (max - min);
            if step > 0.0 {
                nv = (nv / step).round() * step;
            }
            *v = nv.clamp(min, max);
        }
        if resp.hovered && !resp.dragging && self.input.wheel != 0.0 && step > 0.0 {
            *v = (*v + step * self.input.wheel.signum()).clamp(min, max);
        }
        let t = if max > min { ((*v - min) / (max - min)).clamp(0.0, 1.0) } else { 0.0 };
        // Pista de 2 px en `line`, tramo lleno en `text` y pulgar cuadrado de 10 px (radio 2).
        let (text, line) = (self.t.text, self.t.line);
        let cy = r.y + r.h / 2.0;
        let x0 = r.x + 8.0;
        let x1 = r.right() - 8.0;
        let tx = x0 + (x1 - x0) * t;
        let dl = self.layer();
        dl.round_rect(Rect::new(x0, cy - 1.5, x1 - x0, 3.0), 1.5, line);
        dl.round_rect(Rect::new(x0, cy - 1.5, tx - x0, 3.0), 1.5, text);
        dl.circle(tx, cy, if resp.hovered || resp.dragging { 7.0 } else { 6.0 }, text);
        if resp.hovered || resp.dragging {
            self.cursor = Cursor::Pointer;
        }
        *v != old
    }

    /// Lista desplegable con texto Mono 11 y caret, como "Floyd–Steinberg ▾".
    pub fn dropdown(&mut self, id: &str, r: Rect, options: &[&str], selected: usize) -> Option<usize> {
        self.dropdown_styled(id, r, options, selected, FontId::Mono, 11.0)
    }

    pub fn dropdown_styled(&mut self, id: &str, r: Rect, options: &[&str], selected: usize, font: FontId, px: f32) -> Option<usize> {
        let hid = id_of(id);
        let resp = self.interact_id(hid, r);
        let (line, text, sel) = (self.t.line, self.t.text, self.t.sel);
        let _ = line;
        let dl = self.layer();
        dl.round_rect(r, R_CTRL, sel);
        if resp.hovered {
            dl.round_rect(r, R_CTRL, with_alpha(text, 0.06));
        }
        let label = options.get(selected).copied().unwrap_or("");
        let lw = self.measure(font, px, label, 0.0);
        let inner = r.pad(8.0, 0.0, 8.0, 0.0);
        self.text_v(font, px, inner.x, r.y + r.h / 2.0, text, label, 0.0);
        let cx = (inner.x + lw + 4.0).min(r.right() - 16.0);
        Icon::Caret.draw(self.layer(), Rect::new(cx, r.y, 12.0, r.h), 12.0, text);
        let items: Vec<(&str, &str)> = options.iter().map(|o| (*o, "")).collect();
        let width = r.w.max(options.iter().map(|o| self.measure(font, px, o, 0.0)).fold(0.0, f32::max) + 32.0);
        self.popup_toggle(hid, r, resp.clicked, items.len(), width);
        self.popup_list(hid, &items, Some(selected), font, px)
    }

    /// Menú de la barra de título: etiqueta y lista de (acción, atajo).
    pub fn menu(&mut self, id: &str, r: Rect, label: &str, items: &[(&str, &str)]) -> Option<usize> {
        let hid = id_of(id);
        let resp = self.interact_id(hid, r);
        let open = self.state.popup.is_some_and(|p| p.id == hid);
        let color = if open || resp.hovered { self.t.text } else { self.t.muted };
        self.text_in(r, FontId::Ui, 12.0, color, label, 0.5, 0.0);
        // Con otro menú abierto, pasar el ratón por encima cambia de menú.
        let switch = resp.hovered && self.state.popup.is_some_and(|p| p.id != hid && p.owner.y == r.y);
        let width = items.iter().map(|(a, b)| self.measure(FontId::Ui, 12.0, a, 0.0) + self.measure(FontId::Mono, 11.0, b, 0.0)).fold(0.0, f32::max) + 56.0;
        self.popup_toggle(hid, r, resp.clicked || switch && !open, items.len(), width.max(200.0));
        self.popup_list(hid, items, None, FontId::Ui, 12.0)
    }

    fn popup_toggle(&mut self, hid: Id, owner: Rect, clicked: bool, n: usize, width: f32) {
        if !clicked {
            return;
        }
        if self.state.popup.is_some_and(|p| p.id == hid) {
            self.state.popup = None;
            return;
        }
        let h = n as f32 * ITEM_H;
        let mut y = owner.bottom() + 4.0;
        if y + h > self.size.1 - 4.0 {
            y = (owner.y - 4.0 - h).max(4.0);
        }
        let x = owner.x.min(self.size.0 - width - 4.0).max(4.0);
        self.state.popup = Some(Popup { id: hid, owner, rect: Rect::new(x, y, width, h), seen: true });
        self.state.active = None;
    }

    fn popup_list(&mut self, hid: Id, items: &[(&str, &str)], selected: Option<usize>, font: FontId, px: f32) -> Option<usize> {
        let p = self.state.popup.filter(|p| p.id == hid)?;
        if let Some(pp) = &mut self.state.popup {
            pp.seen = true;
        }
        self.in_popup = true;
        let (panel, sel, text, muted, accent) = (self.t.panel, self.t.sel, self.t.text, self.t.muted, self.t.accent);
        // Lista elevada: sombra suave, esquinas redondeadas, sin borde; entra con un fundido.
        let fade = self.anim_from(&format!("popup.{hid}"), 0.0, 1.0);
        let mark = self.overlay.mark();
        for (i, a) in [(10.0, 0.10), (5.0, 0.14), (2.0, 0.18)] {
            self.overlay.round_rect(Rect::new(p.rect.x - i * 0.3, p.rect.y + i * 0.6, p.rect.w + i * 0.6, p.rect.h + i * 0.4), R_CARD + i * 0.5, [0, 0, 0, (a * 255.0) as u8]);
        }
        self.overlay.round_rect(p.rect.pad(0.0, -4.0, 0.0, -4.0), R_CARD, mix(panel, text, 0.05));
        let mut picked = None;
        let popup_press = hid ^ 0x9E37_79B9_7F4A_7C15;
        for (i, (label, hint)) in items.iter().enumerate() {
            let r = Rect::new(p.rect.x + 1.0, p.rect.y + i as f32 * ITEM_H, p.rect.w - 2.0, ITEM_H);
            let hov = self.hover(r);
            if hov {
                self.overlay.round_rect(r.pad(4.0, 0.0, 4.0, 0.0), R_CTRL, sel);
                self.cursor = Cursor::Pointer;
                if self.input.pressed {
                    self.state.active = Some(popup_press);
                }
                if self.input.released && self.state.active == Some(popup_press) {
                    picked = Some(i);
                }
            }
            let c = if selected == Some(i) { accent } else { text };
            self.text_v(font, px, r.x + 12.0, r.y + r.h / 2.0, c, label, 0.0);
            if !hint.is_empty() {
                let w = self.measure(FontId::Mono, 10.0, hint, 0.0);
                self.text_v(FontId::Mono, 10.0, r.right() - 12.0 - w, r.y + r.h / 2.0, muted, hint, 0.0);
            }
        }
        self.in_popup = false;
        self.overlay.fade_since(mark, fade);
        self.overlay.shift_since(mark, 0.0, (1.0 - fade) * -6.0);
        if picked.is_some() {
            self.state.popup = None;
            self.state.active = None;
        }
        picked
    }

    /// Campo de texto de una línea. Devuelve `true` si el texto cambió.
    pub fn text_field(&mut self, id: &str, r: Rect, s: &mut String) -> bool {
        let hid = id_of(id);
        let resp = self.interact_id(hid, r);
        if resp.clicked {
            self.state.focus = Some(hid);
        }
        if self.input.pressed && !resp.hovered && self.state.focus == Some(hid) {
            self.state.focus = None;
        }
        let focused = self.state.focus == Some(hid);
        let mut changed = false;
        if focused {
            if self.input.key(Key::Escape) || self.input.key(Key::Enter) {
                self.state.focus = None;
            } else {
                for ch in self.input.text.chars().filter(|c| !c.is_control()) {
                    s.push(ch);
                    changed = true;
                }
                if self.input.key(Key::Backspace) && s.pop().is_some() {
                    changed = true;
                }
            }
        }
        if resp.hovered {
            self.cursor = Cursor::Text;
        }
        let (line, accent, text, surf) = (self.t.line, self.t.accent, self.t.text, self.t.surf);
        let _ = (line, surf);
        let sel = self.t.sel;
        self.dl.round_rect(r, R_CTRL, sel);
        if focused {
            self.dl.round_rect_stroke(r, R_CTRL, 1.5, accent);
        }
        self.dl.push_clip(r.inset(2.0));
        let w = self.measure(FontId::Mono, 11.0, s, 0.0);
        let x = if w > r.w - 20.0 { r.right() - 10.0 - w } else { r.x + 10.0 };
        self.text_v(FontId::Mono, 11.0, x, r.y + r.h / 2.0, text, s, 0.0);
        if focused {
            self.dl.rect(Rect::new(x + w + 1.0, r.y + 7.0, 1.0, r.h - 14.0), accent);
        }
        self.dl.pop_clip();
        changed
    }
}
