use image::codecs::gif::GifEncoder;
use image::{Delay, Frame, RgbaImage};
use imago_core::{Rgb, RgbImage};
use imago_io::*;
use std::path::PathBuf;

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("imago-media-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    d.join(name)
}

fn write_gif(p: &PathBuf, delay_ms: u32, n: usize) {
    let f = std::fs::File::create(p).unwrap();
    let mut enc = GifEncoder::new(f);
    for i in 0..n {
        let img = RgbaImage::from_pixel(20, 10, image::Rgba([200, (i * 60) as u8, 40, 255]));
        enc.encode_frame(Frame::from_parts(img, 0, 0, Delay::from_numer_denom_ms(delay_ms, 1))).unwrap();
    }
}

fn close(a: Rgb, b: Rgb, tol: i32) -> bool {
    (a.r as i32 - b.r as i32).abs() <= tol && (a.g as i32 - b.g as i32).abs() <= tol && (a.b as i32 - b.b as i32).abs() <= tol
}

#[test]
fn gif_roundtrip_frames_and_fps() {
    let p = tmp("a.gif");
    write_gif(&p, 100, 3);
    let c = load_gif(&p, 640, 360).unwrap();
    assert_eq!(c.frames.len(), 3);
    assert_eq!((c.frames[0].width, c.frames[0].height), (20, 10));
    assert!((c.fps - 10.0).abs() < 0.01, "{}", c.fps);
    assert!(close(c.frames[1].get(5, 5), Rgb::new(200, 60, 40), 8), "{:?}", c.frames[1].get(5, 5));
}

#[test]
fn gif_zero_delay_defaults_to_10fps() {
    let p = tmp("z.gif");
    write_gif(&p, 0, 2);
    assert!((load_gif(&p, 640, 360).unwrap().fps - 10.0).abs() < 0.01);
}

fn gradient(w: u32, h: u32, f: u32) -> RgbImage {
    let mut img = RgbImage::new(w, h, Rgb::new(0, 0, 0));
    for y in 0..h {
        for x in 0..w {
            img.set(x, y, Rgb::new((x * 4) as u8, (f * 20) as u8, 128));
        }
    }
    img
}

#[test]
fn mp4_roundtrip_native() {
    let p = tmp("v.mp4");
    let mut enc = Mp4Encoder::new(&p, 64, 48, 24).unwrap();
    for f in 0..10 {
        enc.push(&gradient(64, 48, f)).unwrap();
    }
    enc.finish().unwrap();
    let c = decode_mp4(&p, 640, 360).unwrap();
    assert_eq!(c.frames.len(), 10);
    assert_eq!((c.frames[9].width, c.frames[9].height), (64, 48));
    assert!((c.fps - 24.0).abs() < 0.5, "{}", c.fps);
    assert!(close(c.frames[9].get(40, 10), Rgb::new(160, 180, 128), 14), "{:?}", c.frames[9].get(40, 10));
}

#[test]
fn mp4_odd_size_is_padded() {
    let p = tmp("odd.mp4");
    let mut enc = Mp4Encoder::new(&p, 63, 47, 12).unwrap();
    enc.push(&gradient(63, 47, 0)).unwrap();
    enc.finish().unwrap();
    let c = decode_mp4(&p, 640, 360).unwrap();
    assert_eq!((c.frames[0].width, c.frames[0].height), (64, 48));
}

#[test]
fn decode_mp4_rejects_garbage() {
    let p = tmp("bad.mp4");
    std::fs::write(&p, b"esto no es un video de verdad 1234567890").unwrap();
    let e = decode_mp4(&p, 640, 360).unwrap_err();
    assert!(format!("{e:#}").contains("MP4"), "{e:#}");
}

#[test]
fn load_clip_unknown_without_ffmpeg_errors() {
    let p = tmp("x.webm");
    std::fs::write(&p, b"..").unwrap();
    let e = load_clip(&p, None, 24, 640, 360).unwrap_err();
    assert!(format!("{e:#}").contains("ffmpeg"), "{e:#}");
}

#[test]
fn fit_side_bounds_both_sides() {
    let img = fit_side(RgbImage::new(1000, 3000, Rgb::new(1, 2, 3)), 640);
    assert!(img.width <= 640 && img.height <= 640);
    assert_eq!(img.height, 640);
    let small = fit_side(RgbImage::new(10, 20, Rgb::new(1, 2, 3)), 640);
    assert_eq!((small.width, small.height), (10, 20));
}
