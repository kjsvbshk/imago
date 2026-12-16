use crate::load::load_image;
use anyhow::{anyhow, bail, Context, Result};
use imago_core::RgbImage;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

/// Busca ffmpeg: primero la ruta configurada (si existe), después el PATH.
pub fn find_ffmpeg(custom: Option<&Path>) -> Option<PathBuf> {
    if let Some(p) = custom {
        if p.is_file() {
            return Some(p.to_path_buf());
        }
    }
    let exe = if cfg!(windows) { "ffmpeg.exe" } else { "ffmpeg" };
    std::env::var_os("PATH").and_then(|paths| std::env::split_paths(&paths).map(|d| d.join(exe)).find(|p| p.is_file()))
}

/// Argumentos de ffmpeg para recibir RGB crudo por stdin y escribir H.264 compatible (yuv420p, lados pares).
pub fn encode_args(out: &Path, w: u32, h: u32, fps: u32) -> Vec<String> {
    let mut a: Vec<String> = [
        "-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    a.push(format!("{w}x{h}"));
    a.extend(["-r".into(), fps.to_string(), "-i".into(), "-".into()]);
    a.extend(
        ["-vf", "pad=ceil(iw/2)*2:ceil(ih/2)*2", "-c:v", "libx264", "-pix_fmt", "yuv420p", "-crf", "18", "-movflags", "+faststart"]
            .iter()
            .map(|s| s.to_string()),
    );
    a.push(out.to_string_lossy().into_owned());
    a
}

/// Codificador de video: los cuadros se envían por tubería a un proceso ffmpeg.
pub struct VideoWriter {
    child: Child,
    w: u32,
    h: u32,
}

impl VideoWriter {
    pub fn start(ffmpeg: &Path, out: &Path, w: u32, h: u32, fps: u32) -> Result<VideoWriter> {
        if !ffmpeg.is_file() {
            bail!("no se encontró ffmpeg en {} — instálalo o indica su ruta en Ajustes › Exportación", ffmpeg.display());
        }
        let child = Command::new(ffmpeg)
            .args(encode_args(out, w, h, fps))
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .with_context(|| format!("no se pudo iniciar ffmpeg ({})", ffmpeg.display()))?;
        Ok(VideoWriter { child, w, h })
    }

    pub fn push(&mut self, img: &RgbImage) -> Result<()> {
        if img.width != self.w || img.height != self.h {
            bail!("el cuadro mide {}×{}, se esperaba {}×{}", img.width, img.height, self.w, self.h);
        }
        let stdin = self.child.stdin.as_mut().ok_or_else(|| anyhow!("ffmpeg cerró la entrada"))?;
        let mut raw = Vec::with_capacity(img.data.len() * 3);
        for p in &img.data {
            raw.extend_from_slice(&[p.r, p.g, p.b]);
        }
        stdin.write_all(&raw).context("ffmpeg dejó de recibir cuadros")
    }

    pub fn finish(mut self) -> Result<()> {
        drop(self.child.stdin.take());
        let out = self.child.wait_with_output().context("ffmpeg no terminó")?;
        if !out.status.success() {
            bail!("ffmpeg falló: {}", String::from_utf8_lossy(&out.stderr).trim());
        }
        Ok(())
    }
}

/// Guarda un `RgbImage` como PNG.
pub fn save_png(path: &Path, img: &RgbImage) -> Result<()> {
    let mut raw = Vec::with_capacity(img.data.len() * 3);
    for p in &img.data {
        raw.extend_from_slice(&[p.r, p.g, p.b]);
    }
    image::save_buffer(path, &raw, img.width, img.height, image::ExtendedColorType::Rgb8)
        .with_context(|| format!("no se pudo guardar {}", path.display()))
}

/// Guarda el cuadro `index` de una secuencia como `dir/frame_0000.png`.
pub fn save_sequence_frame(dir: &Path, index: u32, img: &RgbImage) -> Result<PathBuf> {
    let p = dir.join(format!("frame_{index:04}.png"));
    save_png(&p, img)?;
    Ok(p)
}

/// Filtro de ffmpeg para importar: remuestrea a `fps` y encaja el cuadro en `max_side`×`max_side` (lados pares).
pub fn import_filter(fps: u32, max_side: u32) -> String {
    format!("fps={fps},scale=w='min({max_side},iw)':h='min({max_side},ih)':force_original_aspect_ratio=decrease:force_divisible_by=2")
}

/// Decodifica un video a cuadros (a `fps`, lado máximo `max_side`, hasta `max_frames`) usando ffmpeg.
pub fn import_video(ffmpeg: &Path, input: &Path, fps: u32, max_side: u32, max_frames: u32) -> Result<Vec<RgbImage>> {
    if !ffmpeg.is_file() {
        bail!("importar video necesita ffmpeg — instálalo o indica su ruta en Ajustes › Exportación");
    }
    let dir = std::env::temp_dir().join(format!("imago-import-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir)?;
    let out = Command::new(ffmpeg)
        .args(["-y", "-loglevel", "error", "-i"])
        .arg(input)
        .args(["-vf", &import_filter(fps, max_side), "-frames:v", &max_frames.to_string()])
        .arg(dir.join("f_%05d.png"))
        .output()
        .with_context(|| format!("no se pudo ejecutar ffmpeg ({})", ffmpeg.display()))?;
    if !out.status.success() {
        bail!("ffmpeg no pudo leer {}: {}", input.display(), String::from_utf8_lossy(&out.stderr).trim());
    }
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)?.filter_map(|e| e.ok().map(|e| e.path())).collect();
    files.sort();
    let frames = files.iter().map(|f| load_image(f)).collect::<Result<Vec<_>>>();
    let _ = std::fs::remove_dir_all(&dir);
    let frames = frames?;
    if frames.is_empty() {
        bail!("{} no tiene cuadros de video", input.display());
    }
    Ok(frames)
}
