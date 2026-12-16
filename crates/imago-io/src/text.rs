use imago_core::{CellGrid, Rgb};

/// Texto plano: filas unidas por `\n`, sin recortar espacios.
pub fn to_txt(grid: &CellGrid) -> String {
    (0..grid.rows)
        .map(|r| (0..grid.cols).map(|c| grid.get(c, r).ch).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

/// Texto con color de terminal de 24 bits; la secuencia de color solo se emite cuando cambia.
pub fn to_ansi(grid: &CellGrid) -> String {
    let mut out = String::new();
    for r in 0..grid.rows {
        if r > 0 {
            out.push('\n');
        }
        let mut current: Option<Rgb> = None;
        for c in 0..grid.cols {
            let cell = grid.get(c, r);
            if current != Some(cell.fg) {
                out.push_str(&format!("\x1b[38;2;{};{};{}m", cell.fg.r, cell.fg.g, cell.fg.b));
                current = Some(cell.fg);
            }
            out.push(cell.ch);
        }
        out.push_str("\x1b[0m");
    }
    out
}
