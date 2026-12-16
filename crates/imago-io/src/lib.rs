//! IMAGO io: carga de imágenes, fuente monoespaciada, render PNG y exportación de texto.
mod font;
mod load;
mod media;
mod render;
mod text;
mod video;

pub use font::MonoFont;
pub use load::load_image;
pub use media::{decode_mp4, fit_side, load_clip, load_gif, mp4_fps, rotate, rotation_degrees, Clip, Mp4Encoder};
pub use render::{missing_glyphs, render_png};
pub use text::{to_ansi, to_txt};
pub use video::{encode_args, find_ffmpeg, import_filter, import_video, save_png, save_sequence_frame, VideoWriter};
