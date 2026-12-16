use crate::document::{Document, DrawCell, LayerKind};
use imago_core::CellGrid;

/// Cambio de color de una celda de pintura: (índice, antes, después).
pub type ColorChange = (usize, Option<[u8; 3]>, Option<[u8; 3]>);

/// Cambio deshacible del documento.
#[derive(Clone, Debug)]
pub enum Command {
    /// Celdas de una capa de dibujo: (índice, antes, después).
    SetCells { layer: u64, changes: Vec<(usize, Option<DrawCell>, Option<DrawCell>)> },
    /// Colores de una capa de pintura: (índice, antes, después).
    SetColors { layer: u64, changes: Vec<ColorChange> },
    /// Instantánea completa para cambios de parámetros, capas o línea de tiempo.
    Replace { before: Box<Document>, after: Box<Document> },
}

impl Command {
    /// Costo aproximado en celdas de dibujo que guarda este comando.
    pub fn cells(&self) -> usize {
        fn doc_cells(d: &Document) -> usize {
            d.layers
                .iter()
                .map(|l| match &l.kind {
                    LayerKind::Drawing { cells, .. } => cells.len(),
                    _ => 0,
                })
                .sum::<usize>()
                + 64
        }
        match self {
            Command::SetCells { changes, .. } => changes.len() * 2,
            Command::SetColors { changes, .. } => changes.len() * 2,
            Command::Replace { before, after } => doc_cells(before) + doc_cells(after),
        }
    }

    pub fn is_empty(&self) -> bool {
        match self {
            Command::SetCells { changes, .. } => changes.is_empty(),
            Command::SetColors { changes, .. } => changes.is_empty(),
            Command::Replace { .. } => false,
        }
    }

    /// Une otro trazo de la misma capa a este (un trazo de pincel = un solo deshacer).
    pub fn merge(&mut self, other: Command) -> Result<(), Command> {
        match (self, other) {
            (Command::SetCells { layer, changes }, Command::SetCells { layer: l2, changes: c2 }) if *layer == l2 => {
                changes.extend(c2);
                Ok(())
            }
            (Command::SetColors { layer, changes }, Command::SetColors { layer: l2, changes: c2 }) if *layer == l2 => {
                changes.extend(c2);
                Ok(())
            }
            (_, other) => Err(other),
        }
    }

    fn apply(&self, doc: &mut Document, forward: bool) {
        match self {
            Command::SetCells { layer, changes } => {
                if let Some(LayerKind::Drawing { cells, .. }) = doc.layer_mut(*layer).map(|l| &mut l.kind) {
                    if forward {
                        for (i, _, after) in changes {
                            if let Some(c) = cells.get_mut(*i) {
                                *c = *after;
                            }
                        }
                    } else {
                        for (i, before, _) in changes.iter().rev() {
                            if let Some(c) = cells.get_mut(*i) {
                                *c = *before;
                            }
                        }
                    }
                }
            }
            Command::SetColors { layer, changes } => {
                if let Some(LayerKind::Paint { cells, .. }) = doc.layer_mut(*layer).map(|l| &mut l.kind) {
                    if forward {
                        for (i, _, after) in changes {
                            if let Some(c) = cells.get_mut(*i) {
                                *c = *after;
                            }
                        }
                    } else {
                        for (i, before, _) in changes.iter().rev() {
                            if let Some(c) = cells.get_mut(*i) {
                                *c = *before;
                            }
                        }
                    }
                }
            }
            Command::Replace { before, after } => {
                *doc = if forward { (**after).clone() } else { (**before).clone() };
            }
        }
    }
}

/// Pila de deshacer/rehacer (máximo 200 pasos y `MAX_CELLS` celdas).
#[derive(Default)]
pub struct History {
    undo: Vec<Command>,
    redo: Vec<Command>,
}

impl History {
    const LIMIT: usize = 200;
    /// Tope de celdas guardadas entre deshacer y rehacer (≈ 16 M celdas ≈ 128 MB).
    pub const MAX_CELLS: usize = 16_000_000;

    /// Celdas guardadas en total.
    pub fn cells(&self) -> usize {
        self.undo.iter().chain(&self.redo).map(Command::cells).sum()
    }

    /// Registra un comando ya aplicado al documento.
    pub fn push(&mut self, cmd: Command) {
        if cmd.is_empty() {
            return;
        }
        self.redo.clear();
        self.undo.push(cmd);
        if self.undo.len() > Self::LIMIT {
            self.undo.remove(0);
        }
        // Descarta los pasos más antiguos hasta entrar en el presupuesto (conserva siempre el último).
        let mut total = self.cells();
        while total > Self::MAX_CELLS && self.undo.len() > 1 {
            total -= self.undo.remove(0).cells();
        }
    }
    pub fn undo(&mut self, doc: &mut Document) -> bool {
        let Some(c) = self.undo.pop() else { return false };
        c.apply(doc, false);
        self.redo.push(c);
        true
    }
    pub fn redo(&mut self, doc: &mut Document) -> bool {
        let Some(c) = self.redo.pop() else { return false };
        c.apply(doc, true);
        self.undo.push(c);
        true
    }
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
    pub fn clear(&mut self) {
        self.undo.clear();
        self.redo.clear();
    }
}

/// Pinta (o borra con `None`) celdas de una capa de dibujo. Ignora coordenadas fuera del lienzo.
pub fn paint_cells(doc: &mut Document, layer: u64, at: &[(u32, u32)], value: Option<DrawCell>) -> Command {
    let mut changes = Vec::new();
    if let Some(LayerKind::Drawing { cols, rows, cells }) = doc.layer_mut(layer).map(|l| &mut l.kind) {
        for &(x, y) in at {
            if x >= *cols || y >= *rows {
                continue;
            }
            let i = (y * *cols + x) as usize;
            if cells[i] != value {
                changes.push((i, cells[i], value));
                cells[i] = value;
            }
        }
    }
    Command::SetCells { layer, changes }
}

/// Relleno 4-vecinos: pinta la región conectada de celdas con el mismo carácter que `(x, y)` en `grid`.
pub fn flood_fill(doc: &mut Document, grid: &CellGrid, layer: u64, x: u32, y: u32, value: DrawCell) -> Command {
    if x >= grid.cols || y >= grid.rows {
        return Command::SetCells { layer, changes: Vec::new() };
    }
    let target = grid.get(x, y).ch;
    let mut seen = vec![false; grid.cells.len()];
    let mut stack = vec![(x, y)];
    let mut region = Vec::new();
    while let Some((cx, cy)) = stack.pop() {
        let i = (cy * grid.cols + cx) as usize;
        if seen[i] || grid.cells[i].ch != target {
            continue;
        }
        seen[i] = true;
        region.push((cx, cy));
        if cx > 0 {
            stack.push((cx - 1, cy));
        }
        if cy > 0 {
            stack.push((cx, cy - 1));
        }
        if cx + 1 < grid.cols {
            stack.push((cx + 1, cy));
        }
        if cy + 1 < grid.rows {
            stack.push((cx, cy + 1));
        }
    }
    paint_cells(doc, layer, &region, Some(value))
}

/// Escribe texto desde `(x, y)`; `\n` vuelve a la columna `x` en la fila siguiente. Recorta en el borde.
pub fn type_text(doc: &mut Document, layer: u64, x: u32, y: u32, text: &str, fg: [u8; 3]) -> Command {
    let mut cmd = Command::SetCells { layer, changes: Vec::new() };
    let (mut cx, mut cy) = (x, y);
    for ch in text.chars() {
        if ch == '\n' {
            cx = x;
            cy += 1;
            continue;
        }
        let c = paint_cells(doc, layer, &[(cx, cy)], Some(DrawCell { ch, fg }));
        let _ = cmd.merge(c);
        cx += 1;
    }
    cmd
}

/// Pinta (o quita con `None`) color en una capa de pintura. Ignora coordenadas fuera del lienzo.
pub fn paint_color(doc: &mut Document, layer: u64, at: &[(u32, u32)], value: Option<[u8; 3]>) -> Command {
    let mut changes = Vec::new();
    if let Some(LayerKind::Paint { cols, rows, cells }) = doc.layer_mut(layer).map(|l| &mut l.kind) {
        for &(x, y) in at {
            if x >= *cols || y >= *rows {
                continue;
            }
            let i = (y * *cols + x) as usize;
            if cells[i] != value {
                changes.push((i, cells[i], value));
                cells[i] = value;
            }
        }
    }
    Command::SetColors { layer, changes }
}

/// Pinta el área contigua (4-vecinos) de celdas con carácter cuyo color en `grid` se parece al de `(x, y)`.
pub fn fill_color(doc: &mut Document, grid: &CellGrid, layer: u64, x: u32, y: u32, color: [u8; 3], tol: u8) -> Command {
    if x >= grid.cols || y >= grid.rows || grid.get(x, y).ch == ' ' {
        return Command::SetColors { layer, changes: Vec::new() };
    }
    let seed = grid.get(x, y).fg;
    let tol = tol as i32;
    let near = |c: imago_core::Rgb| (c.r as i32 - seed.r as i32).abs() <= tol && (c.g as i32 - seed.g as i32).abs() <= tol && (c.b as i32 - seed.b as i32).abs() <= tol;
    let mut seen = vec![false; grid.cells.len()];
    let mut stack = vec![(x, y)];
    let mut region = Vec::new();
    while let Some((cx, cy)) = stack.pop() {
        let i = (cy * grid.cols + cx) as usize;
        let c = grid.cells[i];
        if seen[i] || c.ch == ' ' || !near(c.fg) {
            continue;
        }
        seen[i] = true;
        region.push((cx, cy));
        if cx > 0 {
            stack.push((cx - 1, cy));
        }
        if cy > 0 {
            stack.push((cx, cy - 1));
        }
        if cx + 1 < grid.cols {
            stack.push((cx + 1, cy));
        }
        if cy + 1 < grid.rows {
            stack.push((cx, cy + 1));
        }
    }
    paint_color(doc, layer, &region, Some(color))
}

/// Rectángulo de selección en celdas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SelRect {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

impl SelRect {
    /// Rectángulo entre dos esquinas (incluidas).
    pub fn from_corners(a: (u32, u32), b: (u32, u32)) -> SelRect {
        let (x0, x1) = (a.0.min(b.0), a.0.max(b.0));
        let (y0, y1) = (a.1.min(b.1), a.1.max(b.1));
        SelRect { x: x0, y: y0, w: x1 - x0 + 1, h: y1 - y0 + 1 }
    }

    pub fn cells(&self) -> impl Iterator<Item = (u32, u32)> + '_ {
        (self.y..self.y.saturating_add(self.h)).flat_map(move |y| (self.x..self.x.saturating_add(self.w)).map(move |x| (x, y)))
    }
}

/// Bloque copiado de una capa de dibujo.
#[derive(Clone, Debug, PartialEq)]
pub struct Region {
    pub w: u32,
    pub h: u32,
    pub cells: Vec<Option<DrawCell>>,
}

/// Copia el contenido de `sel` (las celdas fuera del lienzo quedan vacías).
pub fn copy_region(doc: &Document, layer: u64, sel: SelRect) -> Region {
    let cells = sel.cells().map(|(x, y)| doc.drawing_cell(layer, x, y)).collect();
    Region { w: sel.w, h: sel.h, cells }
}

/// Vacía las celdas de `sel`.
pub fn clear_region(doc: &mut Document, layer: u64, sel: SelRect) -> Command {
    let at: Vec<(u32, u32)> = sel.cells().collect();
    paint_cells(doc, layer, &at, None)
}

/// Pega `r` con su esquina en `(x, y)`; las celdas vacías del bloque no borran lo de abajo. Recorta en el borde.
pub fn paste_region(doc: &mut Document, layer: u64, r: &Region, x: u32, y: u32) -> Command {
    let mut cmd = Command::SetCells { layer, changes: Vec::new() };
    for j in 0..r.h {
        for i in 0..r.w {
            if let Some(Some(c)) = r.cells.get((j * r.w + i) as usize) {
                let _ = cmd.merge(paint_cells(doc, layer, &[(x.saturating_add(i), y.saturating_add(j))], Some(*c)));
            }
        }
    }
    cmd
}
