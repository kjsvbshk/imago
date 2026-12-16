//! Decodificación de video con Media Foundation (Windows): H.264 completo (High, B-frames), HEVC y MOV,
//! con la aceleración del sistema y sin ffmpeg.
use crate::media::{fit_side, import_step, rotate, Clip};
use anyhow::{anyhow, bail, Context, Result};
use imago_core::{Rgb, RgbImage};
use std::path::Path;
use windows::core::HSTRING;
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};

const STREAM: u32 = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;

fn hi_lo(v: u64) -> (u32, u32) {
    ((v >> 32) as u32, v as u32)
}

/// Lee hasta `max_frames` cuadros, reducidos a `max_side`, girados según los metadatos del archivo.
pub fn decode(path: &Path, max_side: u32, max_frames: usize, max_fps: f32) -> Result<Clip> {
    unsafe {
        // Puede que COM ya esté iniciado en este hilo con otro modo: no es un error.
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        MFStartup(MF_VERSION, MFSTARTUP_FULL).context("Media Foundation no está disponible")?;
        let r = read(path, max_side, max_frames, max_fps);
        let _ = MFShutdown();
        r
    }
}

unsafe fn read(path: &Path, max_side: u32, max_frames: usize, max_fps: f32) -> Result<Clip> {
    let mut attrs = None;
    MFCreateAttributes(&mut attrs, 3)?;
    let attrs = attrs.ok_or_else(|| anyhow!("atributos"))?;
    // Conversión de color y decodificación por hardware cuando el equipo la ofrece.
    attrs.SetUINT32(&MF_SOURCE_READER_ENABLE_ADVANCED_VIDEO_PROCESSING, 1)?;
    attrs.SetUINT32(&MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, 1)?;
    let url = HSTRING::from(path.as_os_str());
    let reader = MFCreateSourceReaderFromURL(&url, &attrs).map_err(|e| anyhow!("Windows no puede leer {} como video ({e})", path.display()))?;
    reader.SetStreamSelection(MF_SOURCE_READER_ALL_STREAMS.0 as u32, false)?;
    reader.SetStreamSelection(STREAM, true).map_err(|_| anyhow!("{} no tiene pista de video", path.display()))?;

    // Giro y cuadros por segundo del formato original.
    let native = reader.GetNativeMediaType(STREAM, 0)?;
    let rot = native.GetUINT32(&MF_MT_VIDEO_ROTATION).unwrap_or(0);
    let fps = native
        .GetUINT64(&MF_MT_FRAME_RATE)
        .ok()
        .map(hi_lo)
        .filter(|(n, d)| *n > 0 && *d > 0)
        .map(|(n, d)| (n as f64 / d as f64).clamp(1.0, 120.0) as f32)
        .unwrap_or(24.0);

    // Pedimos RGB32 (BGRX); el procesador de video del sistema convierte.
    let want = MFCreateMediaType()?;
    want.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
    want.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32)?;
    // Que el sistema entregue los cuadros ya reducidos (mucho más rápido que reducirlos aquí).
    if let Ok(v) = native.GetUINT64(&MF_MT_FRAME_SIZE) {
        let (nw, nh) = hi_lo(v);
        let big = nw.max(nh).max(1);
        if big > max_side && max_side > 0 {
            let k = max_side as f64 / big as f64;
            let (tw, th) = (((nw as f64 * k).round() as u32).max(2) & !1, ((nh as f64 * k).round() as u32).max(2) & !1);
            let _ = want.SetUINT64(&MF_MT_FRAME_SIZE, ((tw as u64) << 32) | th as u64);
        }
    }
    reader.SetCurrentMediaType(STREAM, None, &want).map_err(|e| anyhow!("no se pudo convertir el video a RGB ({e})"))?;
    let cur = reader.GetCurrentMediaType(STREAM)?;
    let (w, h) = hi_lo(cur.GetUINT64(&MF_MT_FRAME_SIZE)?);
    if w == 0 || h == 0 {
        bail!("el video no declara su tamaño");
    }
    let stride = cur.GetUINT32(&MF_MT_DEFAULT_STRIDE).map(|s| s as i32).unwrap_or(w as i32 * 4);

    let mut frames = Vec::new();
    let max_frames = max_frames.max(1);
    let step = import_step(fps, max_fps);
    let mut index = 0usize;
    let mut truncated = false;
    loop {
        let mut flags = 0u32;
        let mut sample: Option<IMFSample> = None;
        reader.ReadSample(STREAM, 0, None, Some(&mut flags), None, Some(&mut sample))?;
        if flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 {
            break;
        }
        let Some(sample) = sample else { continue };
        let take = index.is_multiple_of(step);
        index += 1;
        if !take {
            continue;
        }
        if frames.len() >= max_frames {
            // Hay más video que el límite.
            truncated = true;
            break;
        }
        let buf = sample.ConvertToContiguousBuffer()?;
        let mut ptr = std::ptr::null_mut();
        let mut len = 0u32;
        buf.Lock(&mut ptr, None, Some(&mut len))?;
        let data = std::slice::from_raw_parts(ptr, len as usize);
        let row = stride.unsigned_abs() as usize;
        let mut img = RgbImage::new(w, h, Rgb::default());
        if row >= w as usize * 4 && data.len() >= row * h as usize {
            for y in 0..h {
                // Paso negativo = imagen de abajo hacia arriba.
                let sy = if stride < 0 { h - 1 - y } else { y } as usize;
                let line = &data[sy * row..sy * row + w as usize * 4];
                for (x, px) in line.as_chunks::<4>().0.iter().enumerate() {
                    img.set(x as u32, y, Rgb::new(px[2], px[1], px[0]));
                }
            }
        }
        let _ = buf.Unlock();
        frames.push(fit_side(rotate(&img, rot), max_side));
    }
    if frames.is_empty() {
        bail!("no se pudo decodificar ningún cuadro de {}", path.display());
    }
    Ok(Clip { frames, fps: fps / step as f32, truncated })
}
