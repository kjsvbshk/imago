use imago_core::{Rgb, RgbImage};
use imago_io::*;

fn tmp(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("imago-video-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn line_height_one_matches_font_size() {
    let f = MonoFont::with_line_height(include_bytes!("../../../assets/fonts/JetBrainsMono-Regular.ttf"), 12.0, 1.0).unwrap();
    assert_eq!(f.cell_size(), (7, 12));
    let g = f.glyph('M');
    assert!(g.y >= 0 && g.y + g.height as i32 <= 12, "M dentro de la celda: y={} h={}", g.y, g.height);
}

#[test]
fn custom_ffmpeg_path_is_used_when_it_exists() {
    let d = tmp("ff");
    let fake = d.join("ffmpeg.exe");
    std::fs::write(&fake, b"").unwrap();
    assert_eq!(find_ffmpeg(Some(&fake)), Some(fake.clone()));
    let missing = d.join("no-existe.exe");
    assert_ne!(find_ffmpeg(Some(&missing)), Some(missing));
}

#[test]
fn encode_args_pipe_rgb_into_h264() {
    let a = encode_args(std::path::Path::new("out.mp4"), 841, 600, 24);
    let s = a.join(" ");
    assert!(s.contains("-f rawvideo -pix_fmt rgb24 -s 841x600 -r 24 -i -"), "{s}");
    assert!(s.contains("-c:v libx264") && s.contains("-pix_fmt yuv420p"), "{s}");
    assert!(s.contains("pad=ceil(iw/2)*2:ceil(ih/2)*2"), "{s}");
    assert_eq!(a.last().unwrap(), "out.mp4");
}

#[test]
fn video_writer_without_ffmpeg_fails_clearly() {
    let d = tmp("noff");
    let err = VideoWriter::start(&d.join("missing-ffmpeg.exe"), &d.join("o.mp4"), 4, 4, 24).err().unwrap();
    assert!(format!("{err:#}").contains("ffmpeg"));
}

#[test]
fn png_sequence_writes_numbered_files() {
    let d = tmp("seq");
    let img = RgbImage::new(4, 3, Rgb::new(1, 2, 3));
    for i in 0..3 {
        save_sequence_frame(&d, i, &img).unwrap();
    }
    for i in 0..3 {
        assert!(d.join(format!("frame_{i:04}.png")).exists());
    }
    let back = load_image(&d.join("frame_0001.png")).unwrap();
    assert_eq!(back.get(0, 0), Rgb::new(1, 2, 3));
}

#[test]
fn import_filter_bounds_both_sides() {
    let f = import_filter(24, 640);
    assert!(f.starts_with("fps=24,"), "{f}");
    assert!(f.contains("min(640,iw)") && f.contains("min(640,ih)") && f.contains("force_original_aspect_ratio=decrease"), "{f}");
}
