//! IMAGO doc: el documento editable — capas, compuesto, línea de tiempo, comandos y archivo `.imago`.
mod composite;
mod document;
mod edit;
mod file;
mod timeline;

pub use composite::{composite, Frame, RenderCache};
pub use document::{AsciiSettings, Document, DrawCell, Layer, LayerKind, LayerTag, Media, CARBON};
pub use edit::{flood_fill, paint_cells, type_text, Command, History};
pub use file::{load, save, FORMAT_VERSION};
pub use timeline::{Ease, Key, Param, Timeline, Track};
