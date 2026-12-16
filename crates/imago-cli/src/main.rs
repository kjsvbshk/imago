//! `imago`: línea de comandos del motor de IMAGO.
use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand, ValueEnum};
use imago_core::{apply_ink, calibrate, convert, preset, rows_for, ConvertParams, Dither, Ink, Ramp};
use imago_io::{load_image, missing_glyphs, render_png, to_ansi, to_txt, MonoFont};
use std::path::PathBuf;

/// Límites para no agotar memoria ni tiempo: 4 millones de celdas, 200 megapíxeles de PNG.
const MAX_CELLS: u64 = 4_000_000;
const MAX_PNG_PIXELS: u64 = 200_000_000;

fn require(ok: bool, msg: &str) -> Result<()> {
    if ok { Ok(()) } else { bail!("{msg}") }
}

const DEFAULT_FONT: &[u8] = include_bytes!("../../../assets/fonts/JetBrainsMono-Regular.ttf");

#[derive(Parser)]
#[command(name = "imago", version, about = "IMAGO — the art of transformation.")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Clone, Copy, ValueEnum)]
enum DitherArg {
    None,
    Fs,
}

#[derive(Subcommand)]
enum Cmd {
    /// Convierte una imagen en arte de caracteres (.png, .txt o .ans según la salida).
    Convert {
        input: PathBuf,
        #[arg(short, long)]
        output: PathBuf,
        #[arg(long, default_value_t = 160)]
        cols: u32,
        #[arg(long)]
        rows: Option<u32>,
        /// Proporción ancho/alto del lienzo (por defecto, la de la imagen).
        #[arg(long)]
        aspect: Option<f32>,
        /// Preset (clasico, bloques, binario, denso) o los caracteres de la rampa.
        #[arg(long, default_value = "clasico")]
        ramp: String,
        /// Reordena la rampa midiendo la tinta de cada glifo en la fuente.
        #[arg(long)]
        calibrate: bool,
        #[arg(long, default_value_t = 0.8)]
        gamma: f32,
        #[arg(long, default_value_t = 2.5)]
        clahe: f32,
        #[arg(long, default_value_t = 1.25)]
        saturation: f32,
        #[arg(long, default_value_t = 0.3)]
        y_align: f32,
        #[arg(long, value_enum, default_value_t = DitherArg::None)]
        dither: DitherArg,
        #[arg(long)]
        invert: bool,
        /// fuente, espectro, fosforo, ambar o papel.
        #[arg(long, default_value = "fuente")]
        ink: String,
        #[arg(long, default_value_t = 12.0)]
        font_size: f32,
        #[arg(long)]
        font: Option<PathBuf>,
        /// Escribe la matriz de índices de la rampa como CSV (para la prueba de paridad).
        #[arg(long, hide = true)]
        dump_indices: Option<PathBuf>,
    },
}

fn run() -> Result<()> {
    let Cmd::Convert {
        input, output, cols, rows, aspect, ramp, calibrate: calib, gamma, clahe, saturation, y_align,
        dither, invert, ink, font_size, font, dump_indices,
    } = Cli::parse().cmd;

    let ext = output.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    if !["png", "txt", "ans"].contains(&ext.as_str()) {
        bail!("formato de salida no soportado: «{}» (usa .png, .txt o .ans)", output.display());
    }
    let ink = Ink::parse(&ink).with_context(|| format!("tinta desconocida: {ink}"))?;
    if cols == 0 || rows == Some(0) {
        bail!("columnas y filas deben ser mayores que 0");
    }
    require(gamma.is_finite() && gamma > 0.0, "--gamma debe ser un número mayor que 0")?;
    require(clahe.is_finite() && clahe >= 0.0, "--clahe debe ser un número ≥ 0 (0 lo desactiva)")?;
    require(saturation.is_finite() && saturation >= 0.0, "--saturation debe ser un número ≥ 0")?;
    require(y_align.is_finite(), "--y-align debe ser un número entre 0 y 1")?;
    require(font_size.is_finite() && (1.0..=512.0).contains(&font_size), "--font-size debe estar entre 1 y 512")?;
    if let Some(a) = aspect {
        require(a.is_finite() && a > 0.0, "--aspect debe ser un número mayor que 0")?;
    }

    let font_bytes = match &font {
        Some(p) => std::fs::read(p).with_context(|| format!("no se pudo leer la fuente {}", p.display()))?,
        None => DEFAULT_FONT.to_vec(),
    };
    let mono = MonoFont::from_bytes(&font_bytes, font_size)?;
    let (cw, ch) = mono.cell_size();

    let img = load_image(&input)?;
    let aspect = match (aspect, rows) {
        (Some(a), _) => a,
        (None, Some(r)) => (cols as f64 * cw as f64 / (r as f64 * ch as f64)) as f32,
        (None, None) => img.width as f32 / img.height as f32,
    };
    let rows = match rows {
        Some(r) => r,
        None => {
            let r = (cols as f64 * cw as f64 / (aspect as f64 * ch as f64)).round();
            if !(r >= 1.0 && r <= MAX_CELLS as f64) {
                bail!("la proporción da {r:.0} filas; indica --rows o un --aspect más razonable");
            }
            rows_for(cols, aspect, cw as f32, ch as f32)
        }
    };
    let cells = cols as u64 * rows as u64;
    if cells > MAX_CELLS {
        bail!("{cols} × {rows} = {cells} celdas supera el máximo de {MAX_CELLS}; reduce --cols o indica --rows");
    }
    if ext == "png" && cells * cw as u64 * ch as u64 > MAX_PNG_PIXELS {
        bail!("el PNG tendría más de {MAX_PNG_PIXELS} píxeles; reduce --cols, --rows o --font-size");
    }

    let mut ramp = preset(&ramp).unwrap_or_else(|| Ramp::new(&ramp));
    if calib {
        ramp = calibrate(&ramp.as_string(), |c| mono.coverage(c));
    }
    let params = ConvertParams {
        cols, rows, y_align, saturation, lum_clahe: clahe, gamma, ramp, invert,
        dither: match dither { DitherArg::None => Dither::None, DitherArg::Fs => Dither::FloydSteinberg },
        ..Default::default()
    };
    let mut grid = convert(&img, &params, aspect);

    if let Some(path) = dump_indices {
        let idx = |c: char| params.ramp.chars().iter().position(|&x| x == c).unwrap_or(0);
        let csv = (0..grid.rows)
            .map(|r| (0..grid.cols).map(|c| idx(grid.get(c, r).ch).to_string()).collect::<Vec<_>>().join(","))
            .collect::<Vec<_>>()
            .join("\n");
        std::fs::write(&path, csv).with_context(|| format!("no se pudo escribir {}", path.display()))?;
    }

    apply_ink(&mut grid, ink);
    let missing = missing_glyphs(&grid, &mono);
    if !missing.is_empty() {
        eprintln!("aviso: la fuente no tiene estos glifos, se dibujan como «?»: {}", missing.iter().collect::<String>());
    }

    let write = |bytes: &[u8]| std::fs::write(&output, bytes).with_context(|| format!("no se pudo escribir {}", output.display()));
    match ext.as_str() {
        "txt" => write(to_txt(&grid).as_bytes())?,
        "ans" => write(to_ansi(&grid).as_bytes())?,
        _ => {
            let png = render_png(&grid, &mono, imago_core::Rgb::new(0x10, 0x11, 0x10));
            let raw: Vec<u8> = png.data.iter().flat_map(|c| [c.r, c.g, c.b]).collect();
            image::save_buffer(&output, &raw, png.width, png.height, image::ExtendedColorType::Rgb8)
                .with_context(|| format!("no se pudo escribir {}", output.display()))?;
        }
    }
    eprintln!("{} × {} celdas → {}", grid.cols, grid.rows, output.display());
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("error: {e:#}");
        std::process::exit(1);
    }
}
