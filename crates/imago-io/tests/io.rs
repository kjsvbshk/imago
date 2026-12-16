use imago_core::{Cell, CellGrid, Rgb};
use imago_io::{load_image, missing_glyphs, render_png, to_ansi, to_txt, MonoFont};
use std::path::PathBuf;

const FONT: &[u8] = include_bytes!("../../../assets/fonts/JetBrainsMono-Regular.ttf");

fn tmp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("imago-io-tests-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir.join(name)
}

fn font() -> MonoFont {
    MonoFont::from_bytes(FONT, 12.0).unwrap()
}

#[test]
fn load_gray_png_as_rgb() {
    let p = tmp("gray.png");
    image::GrayImage::from_pixel(2, 2, image::Luma([77])).save(&p).unwrap();
    let img = load_image(&p).unwrap();
    assert_eq!((img.width, img.height), (2, 2));
    assert_eq!(img.get(1, 1), Rgb::new(77, 77, 77));
}

#[test]
fn load_rgba_composites_on_carbon() {
    let p = tmp("alpha.png");
    image::RgbaImage::from_pixel(1, 1, image::Rgba([255, 255, 255, 0])).save(&p).unwrap();
    assert_eq!(load_image(&p).unwrap().get(0, 0), Rgb::new(0x10, 0x11, 0x10));
}

#[test]
fn load_missing_file_errors() {
    let p = tmp("no-existe.png");
    let err = load_image(&p).unwrap_err().to_string();
    assert!(err.contains("no-existe.png"), "{err}");
}

#[test]
fn load_corrupt_file_errors() {
    let p = tmp("corrupto.png");
    std::fs::write(&p, b"no soy un png").unwrap();
    assert!(load_image(&p).is_err());
}

#[test]
fn font_coverage_order() {
    let f = font();
    assert_eq!(f.coverage(' '), 0.0);
    assert!(f.coverage('@') > f.coverage('.'));
    assert!(f.coverage('█') > f.coverage('@'));
}

#[test]
fn font_has_block_glyphs() {
    let f = font();
    assert!(f.has_glyph('█'));
    assert!(!f.has_glyph('\u{10FFFD}'));
}

#[test]
fn render_png_size() {
    let f = font();
    let (cw, ch) = f.cell_size();
    assert!(cw > 0 && ch > cw);
    let blank = CellGrid::new(10, 5, Cell { ch: ' ', fg: Rgb::new(255, 255, 255) });
    let bg = Rgb::new(0x10, 0x11, 0x10);
    let img = render_png(&blank, &f, bg);
    assert_eq!((img.width, img.height), (10 * cw, 5 * ch));
    assert!(img.data.iter().all(|&c| c == bg));
    let full = CellGrid::new(10, 5, Cell { ch: '█', fg: Rgb::new(255, 255, 255) });
    assert!(render_png(&full, &f, bg).data.iter().any(|&c| c == Rgb::new(255, 255, 255)));
}

#[test]
fn missing_glyphs_reported() {
    let mut g = CellGrid::new(2, 1, Cell { ch: 'a', fg: Rgb::default() });
    g.set(1, 0, Cell { ch: '\u{10FFFD}', fg: Rgb::default() });
    assert_eq!(missing_glyphs(&g, &font()), vec!['\u{10FFFD}']);
}

#[test]
fn txt_roundtrip() {
    let mut g = CellGrid::new(3, 2, Cell { ch: ' ', fg: Rgb::default() });
    for (i, ch) in "abcdef".chars().enumerate() {
        g.set(i as u32 % 3, i as u32 / 3, Cell { ch, fg: Rgb::default() });
    }
    assert_eq!(to_txt(&g), "abc\ndef");
}

#[test]
fn ansi_emits_color_once_per_run() {
    let g = CellGrid::new(3, 1, Cell { ch: '#', fg: Rgb::new(1, 2, 3) });
    let s = to_ansi(&g);
    assert_eq!(s.matches("38;2;").count(), 1);
    assert!(s.contains("\x1b[38;2;1;2;3m###"));
    assert!(s.ends_with("\x1b[0m"));
}
