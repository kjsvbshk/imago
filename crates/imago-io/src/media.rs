//! Medios sin ffmpeg: GIF (crate `image`) y MP4 H.264 (contenedor `mp4` + códec OpenH264 compilado desde su código fuente).
use crate::load::load_image;
use crate::video::import_video;
use anyhow::{anyhow, bail, Context, Result};
use image::AnimationDecoder;
use imago_core::{Rgb, RgbImage};
use openh264::decoder::{Decoder, DecoderConfig, Flush};
use openh264::encoder::{BitRate, Encoder, EncoderConfig, FrameRate};
use openh264::formats::{RgbSliceU8, YUVBuffer, YUVSource};
use openh264::OpenH264API;
use std::io::Cursor;
use std::path::Path;

const CARBON: Rgb = Rgb { r: 0x10, g: 0x11, b: 0x10 };
/// Tamaño máximo de archivo de video que se lee en memoria.
const MAX_FILE: u64 = 1 << 30;

/// Cuadros decodificados y su ritmo.
#[derive(Clone, Debug)]
pub struct Clip {
    pub frames: Vec<RgbImage>,
    pub fps: f32,
    /// El archivo tenía más cuadros que el límite y se cortó.
    pub truncated: bool,
}

/// Cada cuántos cuadros se guarda uno para no pasar de `max_fps` (60 fps → 1 de cada 2 a 30 fps).
pub fn import_step(fps: f32, max_fps: f32) -> usize {
    if !(fps > 0.0 && max_fps > 0.0) {
        return 1;
    }
    ((fps / max_fps).round() as usize).max(1)
}

/// Reduce la imagen para que ningún lado pase de `max_side` (mantiene la proporción; nunca agranda).
pub fn fit_side(img: RgbImage, max_side: u32) -> RgbImage {
    let max_side = max_side.max(1);
    let (w, h) = (img.width, img.height);
    if w <= max_side && h <= max_side {
        return img;
    }
    let k = max_side as f32 / w.max(h) as f32;
    let (nw, nh) = (((w as f32 * k).round() as u32).max(1), ((h as f32 * k).round() as u32).max(1));
    let raw: Vec<u8> = img.data.iter().flat_map(|c| [c.r, c.g, c.b]).collect();
    let buf = image::RgbImage::from_raw(w, h, raw).expect("tamaño coherente");
    let small = image::imageops::resize(&buf, nw, nh, image::imageops::FilterType::Triangle);
    let mut out = RgbImage::new(nw, nh, CARBON);
    for (x, y, p) in small.enumerate_pixels() {
        out.set(x, y, Rgb::new(p[0], p[1], p[2]));
    }
    out
}

fn from_rgba(img: &image::RgbaImage) -> RgbImage {
    let (w, h) = img.dimensions();
    let mut out = RgbImage::new(w, h, CARBON);
    for (x, y, p) in img.enumerate_pixels() {
        let a = p[3] as f32 / 255.0;
        let m = |c: u8, bg: u8| (c as f32 * a + bg as f32 * (1.0 - a)).round() as u8;
        out.set(x, y, Rgb::new(m(p[0], CARBON.r), m(p[1], CARBON.g), m(p[2], CARBON.b)));
    }
    out
}

/// GIF animado: cuadros completos sobre Carbon. Un retardo de 0 ms se toma como 10 fps.
pub fn load_gif(path: &Path, max_side: u32, max_frames: usize) -> Result<Clip> {
    let file = std::fs::File::open(path).with_context(|| format!("no se pudo abrir {}", path.display()))?;
    let dec = image::codecs::gif::GifDecoder::new(std::io::BufReader::new(file)).with_context(|| format!("{} no es un GIF válido", path.display()))?;
    let mut frames = Vec::new();
    let mut total_ms = 0.0f64;
    let max_frames = max_frames.max(1);
    let mut truncated = false;
    for f in dec.into_frames() {
        if frames.len() >= max_frames {
            truncated = true;
            break;
        }
        let f = f.with_context(|| format!("GIF dañado: {}", path.display()))?;
        let (n, d) = f.delay().numer_denom_ms();
        total_ms += n as f64 / d.max(1) as f64;
        frames.push(fit_side(from_rgba(f.buffer()), max_side));
    }
    if frames.is_empty() {
        bail!("{} no tiene cuadros", path.display());
    }
    let avg = total_ms / frames.len() as f64;
    let fps = if avg < 1.0 { 10.0 } else { (1000.0 / avg).clamp(1.0, 60.0) as f32 };
    Ok(Clip { frames, fps, truncated })
}

/// Separa un flujo Annex B en unidades NAL sin códigos de inicio.
fn split_annexb(s: &[u8]) -> Vec<&[u8]> {
    let mut out = Vec::new();
    let mut i = 0;
    let mut start = None;
    while i + 3 <= s.len() {
        if s[i] == 0 && s[i + 1] == 0 && s[i + 2] == 1 {
            if let Some(st) = start {
                let mut e = i;
                while e > st && s[e - 1] == 0 {
                    e -= 1;
                }
                out.push(&s[st..e]);
            }
            i += 3;
            start = Some(i);
        } else {
            i += 1;
        }
    }
    if let Some(st) = start {
        if st < s.len() {
            out.push(&s[st..]);
        }
    }
    out
}

fn decoded_to_rgb(img: &openh264::decoder::DecodedYUV<'_>) -> RgbImage {
    let (w, h) = img.dimensions();
    let mut buf = vec![0u8; w * h * 3];
    img.write_rgb8(&mut buf);
    RgbImage { width: w as u32, height: h as u32, data: buf.as_chunks::<3>().0.iter().map(|c| Rgb::new(c[0], c[1], c[2])).collect() }
}

/// Giro (0, 90, 180 o 270 grados, horario) que pide la matriz `tkhd` de una pista (16.16).
pub fn rotation_degrees(a: i32, b: i32, c: i32, d: i32) -> u32 {
    match (a.signum(), b.signum(), c.signum(), d.signum()) {
        (0, 1, -1, 0) => 90,
        (-1, 0, 0, -1) => 180,
        (0, -1, 1, 0) => 270,
        _ => 0,
    }
}

/// Gira una imagen 90, 180 o 270 grados en sentido horario.
pub fn rotate(img: &RgbImage, deg: u32) -> RgbImage {
    let (w, h) = (img.width, img.height);
    match deg % 360 {
        90 | 270 => {
            let mut out = RgbImage::new(h, w, Rgb::default());
            for y in 0..h {
                for x in 0..w {
                    let (nx, ny) = if deg % 360 == 90 { (h - 1 - y, x) } else { (y, w - 1 - x) };
                    out.set(nx, ny, img.get(x, y));
                }
            }
            out
        }
        180 => {
            let mut out = RgbImage::new(w, h, Rgb::default());
            for y in 0..h {
                for x in 0..w {
                    out.set(w - 1 - x, h - 1 - y, img.get(x, y));
                }
            }
            out
        }
        _ => img.clone(),
    }
}

/// Cuadros por segundo a partir de `mdhd` y del número de muestras, sin redondear (29.97 queda 29.97).
pub fn mp4_fps(samples: u32, timescale: u32, duration: u64) -> f32 {
    if timescale == 0 || duration == 0 || samples == 0 {
        return 24.0;
    }
    let fps = samples as f64 * timescale as f64 / duration as f64;
    if fps.is_finite() && fps > 0.0 {
        fps.clamp(1.0, 120.0) as f32
    } else {
        24.0
    }
}

/// MP4 / MOV con video H.264, decodificado sin ffmpeg. Un archivo dañado que haga fallar al lector
/// se convierte en un error (y entonces se intenta con ffmpeg), nunca en un cierre de la app.
pub fn decode_mp4(path: &Path, max_side: u32, max_frames: usize, max_fps: f32) -> Result<Clip> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| decode_mp4_inner(path, max_side, max_frames, max_fps))) {
        Ok(r) => r,
        Err(_) => Err(anyhow!("{} es un MP4 dañado o no compatible", path.display())),
    }
}

fn decode_mp4_inner(path: &Path, max_side: u32, max_frames: usize, max_fps: f32) -> Result<Clip> {
    let len = std::fs::metadata(path).with_context(|| format!("no se pudo abrir {}", path.display()))?.len();
    if len > MAX_FILE {
        bail!("{} pesa más de 1 GB", path.display());
    }
    let data = std::fs::read(path).with_context(|| format!("no se pudo leer {}", path.display()))?;
    let mut rd = mp4::Mp4Reader::read_header(Cursor::new(&data), data.len() as u64).map_err(|e| anyhow!("{} no es un MP4 válido ({e})", path.display()))?;
    let (tid, count, fps, head) = {
        let (tid, tr) = rd
            .tracks()
            .iter()
            .find(|(_, t)| matches!(t.media_type(), Ok(mp4::MediaType::H264)))
            .ok_or_else(|| anyhow!("el MP4 {} no tiene video H.264", path.display()))?;
        let avc = tr.trak.mdia.minf.stbl.stsd.avc1.as_ref().ok_or_else(|| anyhow!("MP4 sin configuración H.264"))?;
        let mut head = Vec::new();
        for p in avc.avcc.sequence_parameter_sets.iter().chain(&avc.avcc.picture_parameter_sets) {
            head.extend([0, 0, 0, 1]);
            head.extend(&p.bytes);
        }
        let len_size = (avc.avcc.length_size_minus_one & 3) as usize + 1;
        let stsz = &tr.trak.mdia.minf.stbl.stsz;
        let count = stsz.sample_count;
        let mdhd = &tr.trak.mdia.mdhd;
        let fps = mp4_fps(count, mdhd.timescale, mdhd.duration);
        let m = &tr.trak.tkhd.matrix;
        let rot = rotation_degrees(m.a, m.b, m.c, m.d);
        let sizes: Vec<u32> = if stsz.sample_size > 0 { vec![stsz.sample_size] } else { stsz.sample_sizes.clone() };
        (*tid, count, fps, (head, len_size, rot, sizes))
    };
    let (head, len_size, rot, sizes) = head;
    // Una muestra no puede ser más grande que el archivo (evita reservar memoria absurda).
    if sizes.iter().any(|z| *z as u64 > len) {
        bail!("{} es un MP4 dañado (muestra más grande que el archivo)", path.display());
    }
    // Sin vaciado automático: los B-frames (H.264 High de teléfonos y redes) necesitan reordenarse.
    let new_dec = || Decoder::with_api_config(OpenH264API::from_source(), DecoderConfig::new().flush_after_decode(Flush::NoFlush));
    let mut dec = new_dec().map_err(|e| anyhow!("no se pudo iniciar el decodificador H.264: {e}"))?;
    let step = import_step(fps, max_fps);
    let max_frames = max_frames.max(1);
    let mut frames = Vec::new();
    let mut decoded = 0usize;
    let mut truncated = false;
    let mut keep = |img: RgbImage, frames: &mut Vec<RgbImage>, truncated: &mut bool| {
        if frames.len() >= max_frames {
            *truncated = true;
        } else if decoded.is_multiple_of(step) {
            frames.push(fit_side(rotate(&img, rot), max_side));
        }
        decoded += 1;
    };
    let mut pkt = Vec::new();
    // Tras un error el decodificador se reinicia y espera al siguiente cuadro clave.
    let mut fresh = true;
    for i in 1..=count {
        if truncated {
            break;
        }
        let Some(s) = rd.read_sample(tid, i).map_err(|e| anyhow!("MP4 dañado en la muestra {i}: {e}"))? else { continue };
        if fresh && !s.is_sync {
            continue;
        }
        pkt.clear();
        if fresh {
            pkt.extend(&head);
            fresh = false;
        }
        let b = &s.bytes[..];
        let mut j = 0;
        while j + len_size <= b.len() {
            let l = b[j..j + len_size].iter().fold(0usize, |a, x| (a << 8) | *x as usize);
            j += len_size;
            if j + l > b.len() {
                break;
            }
            pkt.extend([0, 0, 0, 1]);
            pkt.extend(&b[j..j + l]);
            j += l;
        }
        match dec.decode(&pkt) {
            Ok(Some(img)) => {
                let rgb = decoded_to_rgb(&img);
                keep(rgb, &mut frames, &mut truncated);
            }
            Ok(None) => {}
            Err(_) => {
                if let Ok(rest) = dec.flush_remaining() {
                    for img in rest.iter() {
                        keep(decoded_to_rgb(img), &mut frames, &mut truncated);
                    }
                }
                dec = new_dec().map_err(|e| anyhow!("no se pudo reiniciar el decodificador H.264: {e}"))?;
                fresh = true;
            }
        }
    }
    if !truncated {
        if let Ok(rest) = dec.flush_remaining() {
            for img in rest.iter() {
                keep(decoded_to_rgb(img), &mut frames, &mut truncated);
            }
        }
    }
    if frames.is_empty() {
        bail!("no se pudo decodificar ningún cuadro de {}", path.display());
    }
    Ok(Clip { frames, fps: fps / step as f32, truncated })
}

/// Escribe MP4 H.264 sin ffmpeg. Los lados impares se rellenan con Carbon hasta ser pares.
pub struct Mp4Encoder {
    enc: Encoder,
    path: std::path::PathBuf,
    w: u32,
    h: u32,
    fps: u32,
    sps: Vec<u8>,
    pps: Vec<u8>,
    samples: Vec<(Vec<u8>, bool)>,
}

impl Mp4Encoder {
    pub fn new(path: &Path, w: u32, h: u32, fps: u32) -> Result<Self> {
        let (w, h) = ((w.max(2) + 1) & !1, (h.max(2) + 1) & !1);
        let fps = fps.clamp(1, 120);
        let bps = (w as u64 * h as u64 * fps as u64 * 4).clamp(500_000, 40_000_000) as u32;
        let cfg = EncoderConfig::new().bitrate(BitRate::from_bps(bps)).max_frame_rate(FrameRate::from_hz(fps as f32));
        let enc = Encoder::with_api_config(OpenH264API::from_source(), cfg).map_err(|e| anyhow!("no se pudo iniciar el codificador H.264: {e}"))?;
        Ok(Mp4Encoder { enc, path: path.to_path_buf(), w, h, fps, sps: Vec::new(), pps: Vec::new(), samples: Vec::new() })
    }

    pub fn push(&mut self, img: &RgbImage) -> Result<()> {
        let (w, h) = (self.w as usize, self.h as usize);
        let mut rgb = vec![0u8; w * h * 3];
        for px in rgb.as_chunks_mut::<3>().0 {
            px.copy_from_slice(&[CARBON.r, CARBON.g, CARBON.b]);
        }
        for y in 0..(img.height as usize).min(h) {
            for x in 0..(img.width as usize).min(w) {
                let c = img.get(x as u32, y as u32);
                rgb[(y * w + x) * 3..(y * w + x) * 3 + 3].copy_from_slice(&[c.r, c.g, c.b]);
            }
        }
        let yuv = YUVBuffer::from_rgb8_source(RgbSliceU8::new(&rgb, (w, h)));
        let bs = self.enc.encode(&yuv).map_err(|e| anyhow!("error al codificar H.264: {e}"))?.to_vec();
        let mut avcc = Vec::new();
        let mut sync = false;
        for nal in split_annexb(&bs) {
            match nal.first().map(|b| b & 0x1f) {
                Some(7) => self.sps = nal.to_vec(),
                Some(8) => self.pps = nal.to_vec(),
                Some(t) => {
                    sync |= t == 5;
                    avcc.extend((nal.len() as u32).to_be_bytes());
                    avcc.extend(nal);
                }
                None => {}
            }
        }
        if !avcc.is_empty() {
            self.samples.push((avcc, sync));
        }
        Ok(())
    }

    pub fn finish(self) -> Result<()> {
        if self.samples.is_empty() || self.sps.is_empty() || self.pps.is_empty() {
            bail!("no hay cuadros para escribir el MP4");
        }
        let tmp = self.path.with_extension("mp4.tmp");
        let file = std::fs::File::create(&tmp).with_context(|| format!("no se pudo escribir {}", tmp.display()))?;
        let cfg = mp4::Mp4Config {
            major_brand: "isom".parse().expect("fourcc"),
            minor_version: 512,
            compatible_brands: ["isom", "iso2", "avc1", "mp41"].iter().map(|b| b.parse().expect("fourcc")).collect(),
            timescale: 1000,
        };
        let mut wr = mp4::Mp4Writer::write_start(std::io::BufWriter::new(file), &cfg).map_err(|e| anyhow!("MP4: {e}"))?;
        let timescale = self.fps * 1000;
        wr.add_track(&mp4::TrackConfig {
            track_type: mp4::TrackType::Video,
            timescale,
            language: "und".into(),
            media_conf: mp4::MediaConfig::AvcConfig(mp4::AvcConfig { width: self.w as u16, height: self.h as u16, seq_param_set: self.sps, pic_param_set: self.pps }),
        })
        .map_err(|e| anyhow!("MP4: {e}"))?;
        for (i, (bytes, sync)) in self.samples.into_iter().enumerate() {
            let s = mp4::Mp4Sample { start_time: i as u64 * 1000, duration: 1000, rendering_offset: 0, is_sync: sync, bytes: bytes.into() };
            wr.write_sample(1, &s).map_err(|e| anyhow!("MP4: {e}"))?;
        }
        wr.write_end().map_err(|e| anyhow!("MP4: {e}"))?;
        drop(wr);
        std::fs::rename(&tmp, &self.path).with_context(|| format!("no se pudo guardar {}", self.path.display()))?;
        Ok(())
    }
}

/// Carga un clip según la extensión: GIF y MP4/MOV H.264 sin ffmpeg; el resto (o un MP4 que no sea H.264) con ffmpeg.
pub fn load_clip(path: &Path, ffmpeg: Option<&Path>, fps: u32, max_side: u32, max_frames: usize, max_fps: f32) -> Result<Clip> {
    let ext = path.extension().and_then(|e| e.to_str()).map(|e| e.to_ascii_lowercase()).unwrap_or_default();
    let via_ffmpeg = |why: Option<anyhow::Error>| -> Result<Clip> {
        match ffmpeg {
            Some(ff) => {
                let f = (fps.max(1) as f32).min(max_fps.max(1.0)) as u32;
                let frames = import_video(ff, path, f, max_side, max_frames as u32)?;
                let truncated = frames.len() >= max_frames;
                Ok(Clip { frames, fps: f as f32, truncated })
            }
            None => match why {
                Some(e) => Err(e.context("y este formato necesitaría ffmpeg — indica su ruta en Ajustes › Exportación")),
                None => bail!("{} necesita ffmpeg para abrirse — indica su ruta en Ajustes › Exportación (GIF, MP4 y MOV no lo necesitan)", path.display()),
            },
        }
    };
    match ext.as_str() {
        "gif" => load_gif(path, max_side, max_frames),
        "png" | "jpg" | "jpeg" | "webp" => Ok(Clip { frames: vec![fit_side(load_image(path)?, max_side)], fps: 0.0, truncated: false }),
        "mp4" | "m4v" | "mov" | "wmv" | "avi" | "mkv" | "webm" => {
            // 1) El decodificador de Windows (H.264 completo, HEVC, aceleración por hardware).
            #[cfg(windows)]
            let first = crate::mf::decode(path, max_side, max_frames, max_fps);
            #[cfg(not(windows))]
            let first: Result<Clip> = Err(anyhow!("sin decodificador del sistema"));
            match first {
                Ok(c) => Ok(c),
                // 2) OpenH264 propio para MP4/MOV; 3) ffmpeg si está configurado.
                Err(e) if matches!(ext.as_str(), "mp4" | "m4v" | "mov") => match decode_mp4(path, max_side, max_frames, max_fps) {
                    Ok(c) => Ok(c),
                    Err(e2) => via_ffmpeg(Some(e2.context(format!("{e:#}")))),
                },
                Err(e) => via_ffmpeg(Some(e)),
            }
        }
        _ => via_ffmpeg(None),
    }
}
