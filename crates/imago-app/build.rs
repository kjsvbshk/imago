//! Genera el ícono del ejecutable (cigarra completa centrada sobre Carbon) y lo incrusta en Windows.
use std::path::PathBuf;

fn square(img: &image::DynamicImage, size: u32) -> image::RgbaImage {
    let (w, h) = (img.width() as f32, img.height() as f32);
    let s = size as f32 / w.max(h);
    let (nw, nh) = ((w * s).round().max(1.0) as u32, (h * s).round().max(1.0) as u32);
    let small = img.resize_exact(nw, nh, image::imageops::FilterType::Lanczos3).to_rgba8();
    let mut out = image::RgbaImage::from_pixel(size, size, image::Rgba([0x10, 0x11, 0x10, 255]));
    image::imageops::overlay(&mut out, &small, ((size - nw) / 2) as i64, ((size - nh) / 2) as i64);
    out
}

fn main() {
    let src = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../brand/assets/cicada-original.webp");
    println!("cargo:rerun-if-changed={}", src.display());
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let img = image::open(&src).expect("cigarra de la marca");
    let frames: Vec<image::codecs::ico::IcoFrame> = [256u32, 48, 32, 16]
        .iter()
        .map(|&s| image::codecs::ico::IcoFrame::as_png(square(&img, s).as_raw(), s, s, image::ExtendedColorType::Rgba8).expect("png"))
        .collect();
    let ico = out.join("imago.ico");
    let file = std::fs::File::create(&ico).expect("ico");
    image::codecs::ico::IcoEncoder::new(file).encode_images(&frames).expect("ico");
    let rc = out.join("imago.rc");
    std::fs::write(
        &rc,
        format!(
            "1 ICON \"{}\"\n1 VERSIONINFO\nFILEVERSION 0,1,0,0\nBEGIN\n BLOCK \"StringFileInfo\"\n BEGIN\n  BLOCK \"040904b0\"\n  BEGIN\n   VALUE \"FileDescription\", \"IMAGO\"\n   VALUE \"ProductName\", \"IMAGO\"\n   VALUE \"FileVersion\", \"0.1.0\"\n  END\n END\n BLOCK \"VarFileInfo\"\n BEGIN\n  VALUE \"Translation\", 0x409, 1200\n END\nEND\n",
            ico.display().to_string().replace('\\', "/")
        ),
    )
    .expect("rc");
    embed_resource::compile(&rc, embed_resource::NONE).manifest_optional().expect("no se pudo incrustar el ícono");
}
