//! IMAGO gen: generadores procedurales de arte de caracteres.
use imago_core::{Cell, CellGrid, Ramp, Rgb};
use serde::{Deserialize, Serialize};

/// Parámetros del generador "planeta": esfera iluminada, anillo inclinado y grano.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PlanetParams {
    /// Ángulo de la luz en grados (0..360 da una vuelta completa).
    pub light_angle: f32,
    pub gamma: f32,
    /// Inclinación del anillo en radianes.
    pub tilt: f32,
    pub ring: bool,
    /// Proporción de celdas de fondo con grano (0..1).
    pub grain: f32,
    pub seed: u32,
}

impl Default for PlanetParams {
    fn default() -> Self {
        PlanetParams { light_angle: 0.0, gamma: 0.8, tilt: -0.32, ring: true, grain: 0.015, seed: 0 }
    }
}

/// Genera el planeta en una rejilla `cols × rows`. `cell_aspect` = ancho/alto de una celda.
pub fn planet(cols: u32, rows: u32, p: &PlanetParams, ramp: &Ramp, cell_aspect: f32) -> CellGrid {
    let (cols, rows) = (cols.max(1), rows.max(1));
    let a = p.light_angle.to_radians();
    let (mut lx, mut ly, mut lz) = (a.cos() * 0.85, -0.45f32, a.sin() * 0.85 + 0.55);
    let ln = (lx * lx + ly * ly + lz * lz).sqrt();
    lx /= ln;
    ly /= ln;
    lz /= ln;
    let radius = rows as f32 * 0.36;
    let n = ramp.len() - 1;
    let (ct, st) = (p.tilt.cos(), p.tilt.sin());
    let ink = Rgb::new(0xF5, 0xF4, 0xED);
    let mut grid = CellGrid::new(cols, rows, Cell { ch: ramp.get(0), fg: ink });
    for y in 0..rows {
        for x in 0..cols {
            let dx = (x as f32 - cols as f32 / 2.0) * cell_aspect / radius;
            let dy = (y as f32 - rows as f32 / 2.0) / radius;
            let d2 = dx * dx + dy * dy;
            let rx = dx * ct - dy * st;
            let ry = dx * st + dy * ct;
            let e = (rx * rx / 3.1 + ry * ry / 0.09 - 1.0).abs();
            let ring_front = ry > 0.0 || d2 > 1.0;
            let mut v = 0.0f32;
            if d2 < 1.0 {
                let z = (1.0 - d2).sqrt();
                let diff = (dx * lx + dy * ly + z * lz).max(0.0);
                let band = 0.06 * (dy * 14.0 + a * 2.0).sin();
                v = 0.05 + 0.95 * (diff + band).max(0.0).powf(p.gamma);
            }
            if p.ring && e < 0.16 && ring_front {
                v = v.max(0.55 + 0.4 * (rx * 4.0 + a).sin());
            }
            if v == 0.0 && p.grain > 0.0 {
                let s = p.seed as f32;
                let h = ((x as f32 + s * 131.0) * 12.9898 + (y as f32 + s * 71.0) * 78.233).sin() * 43758.547;
                if h - h.floor() > 1.0 - p.grain {
                    v = 0.25;
                }
            }
            let i = ((v.clamp(0.0, 1.0) * n as f32).round() as usize).min(n);
            grid.set(x, y, Cell { ch: ramp.get(i), fg: ink });
        }
    }
    grid
}

#[cfg(test)]
mod tests {
    use super::*;
    use imago_core::preset;

    fn ramp() -> Ramp {
        preset("clasico").unwrap()
    }
    fn idx(r: &Ramp, c: char) -> usize {
        r.chars().iter().position(|&x| x == c).unwrap()
    }

    #[test]
    fn planet_size() {
        let g = planet(120, 60, &PlanetParams::default(), &ramp(), 0.6);
        assert_eq!((g.cols, g.rows, g.cells.len()), (120, 60, 7200));
    }

    #[test]
    fn planet_center_denser_than_corner() {
        let r = ramp();
        let p = PlanetParams { grain: 0.0, ..Default::default() };
        let g = planet(120, 60, &p, &r, 0.6);
        assert!(idx(&r, g.get(60, 30).ch) > idx(&r, g.get(0, 0).ch));
        assert_eq!(g.get(0, 0).ch, ' ');
    }

    #[test]
    fn planet_without_ring_leaves_ring_cell_empty() {
        let r = ramp();
                let (cols, rows) = (120u32, 60u32);
        let radius = rows as f32 * 0.36;
        // Punto de la elipse del anillo con rx = 1.4 y ry > 0 (delante de la esfera).
        let (rx, t) = (1.4f32, -0.32f32);
        let ry = (0.09 * (1.0 - rx * rx / 3.1)).sqrt();
        let (tx, ty) = (rx * t.cos() + ry * t.sin(), -rx * t.sin() + ry * t.cos());
        let c = (cols as f32 / 2.0 + tx * radius / 0.6).round() as u32;
        let rw = (rows as f32 / 2.0 + ty * radius).round() as u32;
        let base = PlanetParams { grain: 0.0, ..Default::default() };
        let with = planet(cols, rows, &base, &r, 0.6);
        let without = planet(cols, rows, &PlanetParams { ring: false, ..base }, &r, 0.6);
        assert_ne!(with.get(c, rw).ch, ' ');
        assert_eq!(without.get(c, rw).ch, ' ');
    }

    #[test]
    fn planet_is_deterministic_per_seed() {
        let r = ramp();
        let p = PlanetParams { grain: 0.2, seed: 7, ..Default::default() };
        assert_eq!(planet(80, 40, &p, &r, 0.6), planet(80, 40, &p, &r, 0.6));
        let q = PlanetParams { seed: 8, ..p.clone() };
        assert_ne!(planet(80, 40, &p, &r, 0.6), planet(80, 40, &q, &r, 0.6));
    }
}
