//! Tintas del lienzo: cómo se colorean los caracteres.
use crate::{CellGrid, Rgb};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ink {
    Fuente,
    Espectro,
    Fosforo,
    Ambar,
    Papel,
}

/// Paradas del degradado "espectro" (135°, esquina superior izquierda → inferior derecha).
pub const SPECTRUM: [(f32, Rgb); 5] = [
    (0.0, Rgb::new(0xFF, 0x5E, 0x3A)),
    (0.25, Rgb::new(0xFF, 0xB2, 0x38)),
    (0.5, Rgb::new(0xB7, 0xF7, 0x74)),
    (0.75, Rgb::new(0x3A, 0xD6, 0xE0)),
    (1.0, Rgb::new(0x7A, 0x5C, 0xFF)),
];

impl Ink {
    pub fn parse(s: &str) -> Option<Ink> {
        Some(match s {
            "fuente" => Ink::Fuente,
            "espectro" => Ink::Espectro,
            "fosforo" | "fósforo" => Ink::Fosforo,
            "ambar" | "ámbar" => Ink::Ambar,
            "papel" => Ink::Papel,
            _ => return None,
        })
    }
}

/// Color del degradado "espectro" en `t` (0..1).
pub fn spectrum_at(t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    for w in SPECTRUM.windows(2) {
        let ((t0, a), (t1, b)) = (w[0], w[1]);
        if t <= t1 {
            let f = (t - t0) / (t1 - t0);
            let mix = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * f).round() as u8;
            return Rgb::new(mix(a.r, b.r), mix(a.g, b.g), mix(a.b, b.b));
        }
    }
    SPECTRUM[4].1
}

pub fn apply_ink(grid: &mut CellGrid, ink: Ink) {
    let solid = match ink {
        Ink::Fuente => return,
        Ink::Fosforo => Some(Rgb::new(0xB7, 0xF7, 0x74)),
        Ink::Ambar => Some(Rgb::new(0xFF, 0xB0, 0x00)),
        Ink::Papel => Some(Rgb::new(0xF5, 0xF4, 0xED)),
        Ink::Espectro => None,
    };
    let (cols, rows) = (grid.cols, grid.rows);
    let den = |n: u32| (n.max(2) - 1) as f32;
    for r in 0..rows {
        for c in 0..cols {
            let mut cell = grid.get(c, r);
            cell.fg = solid.unwrap_or_else(|| spectrum_at((c as f32 / den(cols) + r as f32 / den(rows)) / 2.0));
            grid.set(c, r, cell);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Cell, CellGrid, Rgb};

    fn grid() -> CellGrid {
        CellGrid::new(10, 10, Cell { ch: '#', fg: Rgb::new(1, 2, 3) })
    }

    fn near(a: Rgb, b: Rgb) -> bool {
        [(a.r, b.r), (a.g, b.g), (a.b, b.b)].iter().all(|(x, y)| (*x as i32 - *y as i32).abs() <= 2)
    }

    #[test]
    fn ink_espectro_corners() {
        let mut g = grid();
        apply_ink(&mut g, Ink::Espectro);
        assert!(near(g.get(0, 0).fg, Rgb::from_hex("#FF5E3A").unwrap()), "{:?}", g.get(0, 0).fg);
        assert!(near(g.get(9, 9).fg, Rgb::from_hex("#7A5CFF").unwrap()), "{:?}", g.get(9, 9).fg);
    }

    #[test]
    fn ink_solid() {
        let mut g = grid();
        apply_ink(&mut g, Ink::Fosforo);
        assert!(g.cells.iter().all(|c| c.fg == Rgb::from_hex("#B7F774").unwrap()));
    }

    #[test]
    fn ink_fuente_keeps_colors() {
        let mut g = grid();
        apply_ink(&mut g, Ink::Fuente);
        assert!(g.cells.iter().all(|c| c.fg == Rgb::new(1, 2, 3)));
    }

    #[test]
    fn ink_parse() {
        assert_eq!(Ink::parse("ambar"), Some(Ink::Ambar));
        assert_eq!(Ink::parse("ámbar"), Some(Ink::Ambar));
        assert_eq!(Ink::parse("x"), None);
    }
}
