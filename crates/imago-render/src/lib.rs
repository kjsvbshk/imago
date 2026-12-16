//! IMAGO render: dibujo 2D por GPU (wgpu) — rectángulos, trazos, texto con atlas de glifos e imágenes.
mod atlas;
mod draw;
mod fonts;
mod geom;
mod gpu;

pub use draw::{DrawList, ImageId};
pub use fonts::{FontId, Fonts};
pub use geom::{hex, with_alpha, Color, Rect};
pub use gpu::Renderer;
