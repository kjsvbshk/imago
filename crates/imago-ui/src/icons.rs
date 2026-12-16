use imago_render::{Color, DrawList, Rect};

/// Íconos vectoriales del mockup (trazos en una caja de 24×24).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Select,
    Eraser,
    Fill,
    Text,
    Picker,
    Generator,
    Gear,
    Close,
    Minimize,
    Maximize,
    Play,
    Pause,
    Caret,
    Plus,
    Trash,
}

impl Icon {
    /// Dibuja el ícono centrado en `r` con tamaño `size` y trazo de 1.8/24.
    pub fn draw(self, dl: &mut DrawList, r: Rect, size: f32, color: Color) {
        let b = r.centered(size, size);
        let s = size / 24.0;
        let p = |x: f32, y: f32| [b.x + x * s, b.y + y * s];
        let w = (1.8 * s).max(1.0);
        match self {
            Icon::Select => dl.polyline(&[p(5.0, 3.0), p(19.0, 11.0), p(13.0, 13.0), p(11.0, 19.0)], w, color, true),
            Icon::Eraser => {
                dl.polyline(&[p(16.0, 3.0), p(21.0, 8.0), p(10.0, 19.0), p(5.0, 19.0), p(3.0, 17.0)], w, color, true);
                dl.line(p(9.0, 21.0), p(21.0, 21.0), w, color);
            }
            Icon::Fill => {
                dl.polyline(&[p(4.0, 12.0), p(12.0, 4.0), p(20.0, 12.0), p(12.0, 20.0)], w, color, true);
                dl.polyline(&[p(20.0, 16.0), p(20.2, 17.6), p(20.7, 18.9), p(21.0, 20.0)], w, color, false);
            }
            Icon::Text => {
                dl.line(p(5.0, 5.0), p(19.0, 5.0), w, color);
                dl.line(p(12.0, 5.0), p(12.0, 19.0), w, color);
            }
            Icon::Picker => {
                dl.line(p(14.0, 4.0), p(20.0, 10.0), w, color);
                dl.polyline(&[p(17.0, 7.0), p(7.0, 17.0), p(4.0, 20.0)], w, color, false);
                dl.line(p(8.0, 12.0), p(12.0, 16.0), w, color);
            }
            Icon::Generator => {
                let c = p(12.0, 12.0);
                dl.circle_stroke(c[0], c[1], 3.0 * s, w, color);
                for (a, bb) in [
                    ((12.0, 2.0), (12.0, 6.0)),
                    ((12.0, 18.0), (12.0, 22.0)),
                    ((2.0, 12.0), (6.0, 12.0)),
                    ((18.0, 12.0), (22.0, 12.0)),
                    ((5.0, 5.0), (8.0, 8.0)),
                    ((16.0, 16.0), (19.0, 19.0)),
                    ((19.0, 5.0), (16.0, 8.0)),
                    ((8.0, 16.0), (5.0, 19.0)),
                ] {
                    dl.line(p(a.0, a.1), p(bb.0, bb.1), w, color);
                }
            }
            Icon::Gear => {
                let c = p(12.0, 12.0);
                dl.circle_stroke(c[0], c[1], 3.0 * s, w, color);
                let n = 64;
                let pts: Vec<[f32; 2]> = (0..n)
                    .map(|i| {
                        let a = i as f32 / n as f32 * std::f32::consts::TAU;
                        let tooth = ((a * 8.0 / std::f32::consts::TAU * 2.0).floor() as i32) % 2 == 0;
                        let rad = if tooth { 9.3 } else { 7.2 } * s;
                        [c[0] + rad * a.cos(), c[1] + rad * a.sin()]
                    })
                    .collect();
                dl.polyline(&pts, w, color, true);
            }
            Icon::Close => {
                dl.line(p(6.0, 6.0), p(18.0, 18.0), w, color);
                dl.line(p(18.0, 6.0), p(6.0, 18.0), w, color);
            }
            Icon::Minimize => dl.line(p(5.0, 12.0), p(19.0, 12.0), w, color),
            Icon::Maximize => dl.polyline(&[p(6.0, 6.0), p(18.0, 6.0), p(18.0, 18.0), p(6.0, 18.0)], w, color, true),
            Icon::Play => dl.polygon(&[p(7.0, 5.0), p(19.0, 12.0), p(7.0, 19.0)], color),
            Icon::Pause => {
                dl.rect(Rect::new(b.x + 6.0 * s, b.y + 5.0 * s, 4.0 * s, 14.0 * s), color);
                dl.rect(Rect::new(b.x + 14.0 * s, b.y + 5.0 * s, 4.0 * s, 14.0 * s), color);
            }
            Icon::Caret => dl.polygon(&[p(6.0, 9.0), p(18.0, 9.0), p(12.0, 16.0)], color),
            Icon::Plus => {
                dl.line(p(12.0, 5.0), p(12.0, 19.0), w, color);
                dl.line(p(5.0, 12.0), p(19.0, 12.0), w, color);
            }
            Icon::Trash => {
                dl.line(p(4.0, 6.0), p(20.0, 6.0), w, color);
                dl.polyline(&[p(6.0, 6.0), p(7.0, 20.0), p(17.0, 20.0), p(18.0, 6.0)], w, color, false);
                dl.polyline(&[p(9.0, 6.0), p(9.0, 3.0), p(15.0, 3.0), p(15.0, 6.0)], w, color, false);
            }
        }
    }
}
