use crate::fonts::{FontId, Fonts};
use crate::geom::{Color, Rect};

/// Imagen subida al renderer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ImageId(pub(crate) u32);

#[derive(Clone, Debug)]
pub(crate) enum Prim {
    Tri([[f32; 2]; 3], Color),
    Glyph { font: FontId, px: f32, ch: char, x: f32, baseline: f32, color: Color },
    Image { id: ImageId, rect: Rect, uv: [f32; 4], tint: Color },
}

/// Lista de primitivas de un cuadro, en píxeles lógicos. Se construye en CPU y la dibuja el `Renderer`.
#[derive(Clone, Debug)]
pub struct DrawList {
    pub(crate) prims: Vec<(Prim, u16)>,
    pub(crate) clips: Vec<Rect>,
    stack: Vec<u16>,
}

impl Default for DrawList {
    fn default() -> Self {
        DrawList { prims: Vec::new(), clips: vec![Rect::new(-1e6, -1e6, 2e6, 2e6)], stack: vec![0] }
    }
}

impl DrawList {
    fn clip(&self) -> u16 {
        *self.stack.last().unwrap_or(&0)
    }
    fn push(&mut self, p: Prim) {
        let c = self.clip();
        self.prims.push((p, c));
    }

    pub fn len(&self) -> usize {
        self.prims.len()
    }
    pub fn is_empty(&self) -> bool {
        self.prims.is_empty()
    }

    /// Limita lo que se dibuje a continuación a `r` (intersectado con el recorte actual).
    pub fn push_clip(&mut self, r: Rect) {
        let cur = self.clips[self.clip() as usize];
        self.clips.push(cur.intersect(&r));
        self.stack.push((self.clips.len() - 1) as u16);
    }
    pub fn pop_clip(&mut self) {
        if self.stack.len() > 1 {
            self.stack.pop();
        }
    }
    pub fn current_clip(&self) -> Rect {
        self.clips[self.clip() as usize]
    }

    pub fn tri(&mut self, a: [f32; 2], b: [f32; 2], c: [f32; 2], color: Color) {
        if color[3] > 0 {
            self.push(Prim::Tri([a, b, c], color));
        }
    }

    pub fn rect(&mut self, r: Rect, color: Color) {
        if r.w <= 0.0 || r.h <= 0.0 {
            return;
        }
        let (x0, y0, x1, y1) = (r.x, r.y, r.right(), r.bottom());
        self.tri([x0, y0], [x1, y0], [x1, y1], color);
        self.tri([x0, y0], [x1, y1], [x0, y1], color);
    }

    /// Borde interior de grosor `w`.
    pub fn rect_stroke(&mut self, r: Rect, w: f32, color: Color) {
        self.rect(Rect::new(r.x, r.y, r.w, w), color);
        self.rect(Rect::new(r.x, r.bottom() - w, r.w, w), color);
        self.rect(Rect::new(r.x, r.y + w, w, r.h - 2.0 * w), color);
        self.rect(Rect::new(r.right() - w, r.y + w, w, r.h - 2.0 * w), color);
    }

    /// Rectángulo con esquinas redondeadas (radio `rad`).
    pub fn round_rect(&mut self, r: Rect, rad: f32, color: Color) {
        let rad = rad.min(r.w / 2.0).min(r.h / 2.0);
        if rad < 0.5 {
            return self.rect(r, color);
        }
        let pts = round_rect_points(r, rad);
        self.polygon(&pts, color);
    }

    /// Borde de rectángulo redondeado de grosor `w`.
    pub fn round_rect_stroke(&mut self, r: Rect, rad: f32, w: f32, color: Color) {
        let rad = rad.min(r.w / 2.0).min(r.h / 2.0);
        if rad < 0.5 {
            return self.rect_stroke(r, w, color);
        }
        let h = w / 2.0;
        let pts = round_rect_points(Rect::new(r.x + h, r.y + h, r.w - w, r.h - w), (rad - h).max(0.0));
        self.polyline(&pts, w, color, true);
    }

    /// Segmento de grosor `w`.
    pub fn line(&mut self, a: [f32; 2], b: [f32; 2], w: f32, color: Color) {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let len = (dx * dx + dy * dy).sqrt();
        if len <= 0.0 {
            return;
        }
        let (nx, ny) = (-dy / len * w / 2.0, dx / len * w / 2.0);
        let p0 = [a[0] + nx, a[1] + ny];
        let p1 = [b[0] + nx, b[1] + ny];
        let p2 = [b[0] - nx, b[1] - ny];
        let p3 = [a[0] - nx, a[1] - ny];
        self.tri(p0, p1, p2, color);
        self.tri(p0, p2, p3, color);
    }

    /// Polilínea con uniones redondeadas aproximadas.
    pub fn polyline(&mut self, pts: &[[f32; 2]], w: f32, color: Color, closed: bool) {
        let n = pts.len();
        if n < 2 {
            return;
        }
        let segs = if closed { n } else { n - 1 };
        for i in 0..segs {
            self.line(pts[i], pts[(i + 1) % n], w, color);
        }
        let joints: Vec<usize> = if closed { (0..n).collect() } else { (1..n - 1).collect() };
        for i in joints {
            self.circle(pts[i][0], pts[i][1], w / 2.0, color);
        }
    }

    /// Polígono convexo relleno (abanico).
    pub fn polygon(&mut self, pts: &[[f32; 2]], color: Color) {
        for i in 1..pts.len().saturating_sub(1) {
            self.tri(pts[0], pts[i], pts[i + 1], color);
        }
    }

    pub fn circle(&mut self, cx: f32, cy: f32, r: f32, color: Color) {
        let n = ((r * 2.5) as usize).clamp(8, 48);
        let pts: Vec<[f32; 2]> = (0..n)
            .map(|i| {
                let a = i as f32 / n as f32 * std::f32::consts::TAU;
                [cx + r * a.cos(), cy + r * a.sin()]
            })
            .collect();
        self.polygon(&pts, color);
    }

    pub fn circle_stroke(&mut self, cx: f32, cy: f32, r: f32, w: f32, color: Color) {
        let n = ((r * 2.5) as usize).clamp(12, 64);
        let pts: Vec<[f32; 2]> = (0..n)
            .map(|i| {
                let a = i as f32 / n as f32 * std::f32::consts::TAU;
                [cx + r * a.cos(), cy + r * a.sin()]
            })
            .collect();
        for i in 0..n {
            self.line(pts[i], pts[(i + 1) % n], w, color);
        }
    }

    /// Un glifo con su línea base en `baseline`.
    pub fn glyph(&mut self, font: FontId, px: f32, ch: char, x: f32, baseline: f32, color: Color) {
        if ch != ' ' && color[3] > 0 {
            self.push(Prim::Glyph { font, px, ch, x, baseline, color });
        }
    }

    /// Texto desde la esquina superior izquierda `(x, y)`; devuelve el ancho.
    #[allow(clippy::too_many_arguments)]
    pub fn text(&mut self, fonts: &Fonts, font: FontId, px: f32, x: f32, y: f32, color: Color, s: &str) -> f32 {
        self.text_spaced(fonts, font, px, x, y, color, s, 0.0)
    }

    /// Texto con espaciado entre letras en em.
    #[allow(clippy::too_many_arguments)]
    pub fn text_spaced(&mut self, fonts: &Fonts, font: FontId, px: f32, x: f32, y: f32, color: Color, s: &str, tracking: f32) -> f32 {
        let baseline = y + fonts.ascent(font, px);
        let mut cx = x;
        for ch in s.chars() {
            self.glyph(font, px, ch, cx, baseline, color);
            cx += fonts.metrics(font, ch, px).advance_width + tracking * px;
        }
        cx - x
    }

    /// Diagnóstico para pruebas: ¿algún triángulo o glifo usa este color?
    #[doc(hidden)]
    pub fn uses_color(&self, c: Color) -> bool {
        self.prims.iter().any(|(p, _)| match p {
            Prim::Tri(_, col) | Prim::Glyph { color: col, .. } => *col == c,
            Prim::Image { .. } => false,
        })
    }

    /// Diagnóstico para pruebas: ¿algún glifo pide esta fuente?
    #[doc(hidden)]
    pub fn uses_font(&self, f: FontId) -> bool {
        self.prims.iter().any(|(p, _)| matches!(p, Prim::Glyph { font, .. } if *font == f))
    }

    /// Posición actual de la lista, para atenuar o desplazar lo que se dibuje después.
    pub fn mark(&self) -> usize {
        self.prims.len()
    }

    /// Multiplica por `a` la opacidad de todo lo dibujado desde `mark` (fundidos).
    pub fn fade_since(&mut self, mark: usize, a: f32) {
        let a = a.clamp(0.0, 1.0);
        let f = |c: &mut Color| c[3] = (c[3] as f32 * a).round() as u8;
        for (p, _) in self.prims.iter_mut().skip(mark) {
            match p {
                Prim::Tri(_, c) => f(c),
                Prim::Glyph { color, .. } => f(color),
                Prim::Image { tint, .. } => f(tint),
            }
        }
    }

    /// Desplaza todo lo dibujado desde `mark` (deslizamientos).
    pub fn shift_since(&mut self, mark: usize, dx: f32, dy: f32) {
        for (p, _) in self.prims.iter_mut().skip(mark) {
            match p {
                Prim::Tri(v, _) => v.iter_mut().for_each(|q| *q = [q[0] + dx, q[1] + dy]),
                Prim::Glyph { x, baseline, .. } => {
                    *x += dx;
                    *baseline += dy;
                }
                Prim::Image { rect, .. } => *rect = Rect::new(rect.x + dx, rect.y + dy, rect.w, rect.h),
            }
        }
    }

    /// Caja que cubre los triángulos e imágenes dibujados desde `mark`.
    pub fn bounds_since(&self, mark: usize) -> Option<Rect> {
        let mut b: Option<(f32, f32, f32, f32)> = None;
        let mut add = |x: f32, y: f32| {
            b = Some(match b {
                None => (x, y, x, y),
                Some((x0, y0, x1, y1)) => (x0.min(x), y0.min(y), x1.max(x), y1.max(y)),
            })
        };
        for (p, _) in self.prims.iter().skip(mark) {
            match p {
                Prim::Tri(v, _) => v.iter().for_each(|q| add(q[0], q[1])),
                Prim::Image { rect, .. } => {
                    add(rect.x, rect.y);
                    add(rect.right(), rect.bottom());
                }
                Prim::Glyph { .. } => {}
            }
        }
        b.map(|(x0, y0, x1, y1)| Rect::new(x0, y0, x1 - x0, y1 - y0))
    }

    /// Añade al final las primitivas de otra lista (p. ej. menús desplegables encima de todo).
    pub fn append(&mut self, other: DrawList) {
        let base = self.clips.len() as u16;
        self.clips.extend(other.clips);
        self.prims.extend(other.prims.into_iter().map(|(p, c)| (p, c + base)));
    }

    pub fn image(&mut self, id: ImageId, rect: Rect, tint: Color) {
        self.image_uv(id, rect, [0.0, 0.0, 1.0, 1.0], tint);
    }

    pub fn image_uv(&mut self, id: ImageId, rect: Rect, uv: [f32; 4], tint: Color) {
        self.push(Prim::Image { id, rect, uv, tint });
    }
}

fn round_rect_points(r: Rect, rad: f32) -> Vec<[f32; 2]> {
    let mut pts = Vec::with_capacity(28);
    let corners = [
        (r.right() - rad, r.y + rad, -90.0f32),
        (r.right() - rad, r.bottom() - rad, 0.0),
        (r.x + rad, r.bottom() - rad, 90.0),
        (r.x + rad, r.y + rad, 180.0),
    ];
    for (cx, cy, start) in corners {
        for i in 0..=6 {
            let a = (start + i as f32 * 15.0).to_radians();
            pts.push([cx + rad * a.cos(), cy + rad * a.sin()]);
        }
    }
    pts
}
