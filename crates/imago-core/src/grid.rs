use crate::Rgb;

/// Una celda del lienzo: un carácter y su color.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub ch: char,
    pub fg: Rgb,
}

/// Rejilla de celdas, fila mayor (`r * cols + c`).
#[derive(Clone, Debug, PartialEq)]
pub struct CellGrid {
    pub cols: u32,
    pub rows: u32,
    pub cells: Vec<Cell>,
}

impl CellGrid {
    pub fn new(cols: u32, rows: u32, fill: Cell) -> Self {
        CellGrid { cols, rows, cells: vec![fill; (cols * rows) as usize] }
    }
    pub fn get(&self, c: u32, r: u32) -> Cell {
        self.cells[(r * self.cols + c) as usize]
    }
    pub fn set(&mut self, c: u32, r: u32, cell: Cell) {
        self.cells[(r * self.cols + c) as usize] = cell;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_index_is_row_major() {
        let blank = Cell { ch: ' ', fg: Rgb { r: 0, g: 0, b: 0 } };
        let mut g = CellGrid::new(3, 2, blank);
        g.set(2, 1, Cell { ch: '@', fg: Rgb { r: 1, g: 2, b: 3 } });
        assert_eq!(g.cells[5].ch, '@');
        assert_eq!(g.get(2, 1).fg, Rgb { r: 1, g: 2, b: 3 });
    }
}
