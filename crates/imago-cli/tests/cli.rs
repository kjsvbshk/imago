use std::path::{Path, PathBuf};
use std::process::Command;

fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("imago-cli-{}-{}", std::process::id(), name));
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn gradient_png(path: &Path) {
    let img = image::RgbImage::from_fn(200, 120, |x, y| image::Rgb([(x * 255 / 199) as u8, (y * 2) as u8, 90]));
    img.save(path).unwrap();
}

fn imago(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_imago")).args(args).output().unwrap()
}

#[test]
fn cli_png_output() {
    let d = dir("png");
    let (inp, out) = (d.join("in.png"), d.join("out.png"));
    gradient_png(&inp);
    let o = imago(&["convert", inp.to_str().unwrap(), "-o", out.to_str().unwrap(), "--cols", "40"]);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    assert!(std::fs::metadata(&out).unwrap().len() > 100);
}

#[test]
fn cli_txt_output_dims() {
    let d = dir("txt");
    let (inp, out) = (d.join("in.png"), d.join("x.txt"));
    gradient_png(&inp);
    let o = imago(&["convert", inp.to_str().unwrap(), "-o", out.to_str().unwrap(), "--cols", "40", "--rows", "10"]);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let txt = std::fs::read_to_string(&out).unwrap();
    let lines: Vec<&str> = txt.lines().collect();
    assert_eq!(lines.len(), 10);
    assert!(lines.iter().all(|l| l.chars().count() == 40));
}

#[test]
fn cli_ansi_output() {
    let d = dir("ans");
    let (inp, out) = (d.join("in.png"), d.join("x.ans"));
    gradient_png(&inp);
    let o = imago(&["convert", inp.to_str().unwrap(), "-o", out.to_str().unwrap(), "--cols", "20", "--ink", "espectro", "--ramp", "bloques"]);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    assert!(std::fs::read_to_string(&out).unwrap().contains("\x1b[38;2;"));
}

#[test]
fn cli_missing_input() {
    let d = dir("missing");
    let o = imago(&["convert", d.join("nada.png").to_str().unwrap(), "-o", d.join("o.png").to_str().unwrap()]);
    assert_eq!(o.status.code(), Some(1));
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(err.starts_with("error:"), "{err}");
    assert!(!err.contains("panicked"));
}

#[test]
fn cli_bad_extension() {
    let d = dir("ext");
    let inp = d.join("in.png");
    gradient_png(&inp);
    let o = imago(&["convert", inp.to_str().unwrap(), "-o", d.join("o.bmp").to_str().unwrap()]);
    assert_eq!(o.status.code(), Some(1));
}

#[test]
fn cli_unicode_path() {
    let d = dir("ñandú imágenes");
    let (inp, out) = (d.join("cigarra ñ.png"), d.join("salida á.txt"));
    gradient_png(&inp);
    let o = imago(&["convert", inp.to_str().unwrap(), "-o", out.to_str().unwrap(), "--cols", "30", "--calibrate"]);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    assert!(out.exists());
}

fn expect_clean_error(args: &[&str]) {
    let o = imago(args);
    let err = String::from_utf8_lossy(&o.stderr);
    assert_eq!(o.status.code(), Some(1), "args {args:?}: {err}");
    assert!(err.starts_with("error:") && !err.contains("panicked"), "args {args:?}: {err}");
}

fn with_input(name: &str, w: u32, h: u32) -> (PathBuf, String) {
    let d = dir(name);
    let inp = d.join("in.png");
    image::RgbImage::from_pixel(w, h, image::Rgb([120, 60, 30])).save(&inp).unwrap();
    (d.clone(), d.join("o.png").to_str().unwrap().to_string())
}

#[test]
fn cli_rejects_huge_grid() {
    let (d, out) = with_input("huge", 20, 12);
    let inp = d.join("in.png");
    expect_clean_error(&["convert", inp.to_str().unwrap(), "-o", &out, "--cols", "100000", "--rows", "100000"]);
    expect_clean_error(&["convert", inp.to_str().unwrap(), "-o", &out, "--cols", "20", "--aspect", "1e-9"]);
}

#[test]
fn cli_tall_image_errors_fast() {
    let (d, out) = with_input("tall", 3, 5000);
    let t = std::time::Instant::now();
    expect_clean_error(&["convert", d.join("in.png").to_str().unwrap(), "-o", &out]);
    assert!(t.elapsed().as_secs() < 10);
}

#[test]
fn cli_rejects_bad_numbers() {
    let (d, out) = with_input("nums", 20, 12);
    let inp = d.join("in.png");
    let base = ["convert", inp.to_str().unwrap(), "-o", out.as_str()];
    for extra in [
        ["--gamma", "0"], ["--gamma=-1", "--invert"], ["--gamma", "NaN"],
        ["--clahe", "NaN"], ["--font-size", "NaN"], ["--font-size=-5", "--invert"], ["--font-size", "0"],
        ["--aspect", "inf"], ["--saturation", "NaN"],
    ] {
        let args: Vec<&str> = base.iter().copied().chain(extra).collect();
        expect_clean_error(&args);
    }
}
