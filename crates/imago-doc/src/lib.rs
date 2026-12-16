//! IMAGO doc: el documento editable — capas, compuesto, línea de tiempo, comandos y archivo `.imago`.
mod composite;
mod document;
mod edit;
mod file;
mod timeline;

pub use composite::{composite, Frame, RenderCache};
pub use document::{AsciiSettings, DocKind, Document, DrawCell, Layer, LayerKind, LayerTag, Media, CARBON, MAX_SIDE};
pub use edit::{clear_region, copy_region, fill_color, flood_fill, paint_cells, paint_color, paste_region, type_text, Command, History, Region, SelRect};
pub use file::{load, save, FORMAT_VERSION};
pub use timeline::{Ease, Key, Param, Timeline, Track};
