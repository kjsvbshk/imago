//! IMAGO core: motor de conversión imagen → celdas de caracteres. Sin dependencias.
pub mod grid;
pub mod image;
pub mod resample;
pub mod color;
pub mod clahe;
pub mod ramp;
pub mod dither;
pub mod ink;
pub mod convert;

pub use grid::{Cell, CellGrid};
pub use image::{GrayImage, Rgb, RgbImage};
pub use convert::{convert, ConvertParams, Dither};
pub use ink::{apply_ink, Ink};
pub use ramp::{calibrate, preset, Ramp};
pub use resample::rows_for;
