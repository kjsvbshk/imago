use imago_render::*;

fn renderer() -> Option<Renderer> {
    match Renderer::headless() {
        Ok(r) => Some(r),
        Err(e) => {
            eprintln!("sin GPU disponible, se omite: {e:#}");
            None
        }
    }
}

fn px(img: &[u8], w: u32, x: u32, y: u32) -> [u8; 4] {
    let i = ((y * w + x) * 4) as usize;
    [img[i], img[i + 1], img[i + 2], img[i + 3]]
}

#[test]
fn rect_fills_expected_pixels() {
    let Some(mut r) = renderer() else { return };
    let fonts = Fonts::load();
    let mut dl = DrawList::default();
    dl.rect(Rect::new(10.0, 10.0, 20.0, 10.0), hex(0xB7F774));
    let img = r.render_offscreen(&dl, &fonts, 64, 32, 1.0, hex(0x101110));
    assert_eq!(px(&img, 64, 15, 15), [0xB7, 0xF7, 0x74, 255]);
    assert_eq!(px(&img, 64, 5, 5), [0x10, 0x11, 0x10, 255]);
    assert_eq!(px(&img, 64, 35, 15), [0x10, 0x11, 0x10, 255]);
}

#[test]
fn scale_factor_scales_geometry() {
    let Some(mut r) = renderer() else { return };
    let fonts = Fonts::load();
    let mut dl = DrawList::default();
    dl.rect(Rect::new(10.0, 0.0, 10.0, 10.0), hex(0xFFFFFF));
    let img = r.render_offscreen(&dl, &fonts, 64, 32, 2.0, hex(0x000000));
    assert_eq!(px(&img, 64, 25, 5)[0], 255);
    assert_eq!(px(&img, 64, 41, 5)[0], 0);
}

#[test]
fn text_leaves_ink_inside_its_box() {
    let Some(mut r) = renderer() else { return };
    let fonts = Fonts::load();
    let mut dl = DrawList::default();
    let w = dl.text(&fonts, FontId::Mono, 24.0, 4.0, 4.0, hex(0xFFFFFF), "@#");
    assert!(w > 20.0 && w < 40.0, "{w}");
    let img = r.render_offscreen(&dl, &fonts, 64, 40, 1.0, hex(0x000000));
    let lit = (0..40).flat_map(|y| (0..64).map(move |x| (x, y))).filter(|&(x, y)| px(&img, 64, x, y)[0] > 128).count();
    assert!(lit > 40, "{lit}");
    assert!((0..40).all(|y| px(&img, 64, 60, y)[0] == 0));
}

#[test]
fn clip_limits_drawing() {
    let Some(mut r) = renderer() else { return };
    let fonts = Fonts::load();
    let mut dl = DrawList::default();
    dl.push_clip(Rect::new(0.0, 0.0, 16.0, 32.0));
    dl.rect(Rect::new(0.0, 0.0, 64.0, 32.0), hex(0xFFFFFF));
    dl.pop_clip();
    let img = r.render_offscreen(&dl, &fonts, 64, 32, 1.0, hex(0x000000));
    assert_eq!(px(&img, 64, 8, 8)[0], 255);
    assert_eq!(px(&img, 64, 30, 8)[0], 0);
}

#[test]
fn image_is_drawn() {
    let Some(mut r) = renderer() else { return };
    let fonts = Fonts::load();
    let id = r.create_image(2, 1, &[255, 0, 0, 255, 0, 0, 255, 255]);
    let mut dl = DrawList::default();
    dl.image(id, Rect::new(0.0, 0.0, 64.0, 32.0), hex(0xFFFFFF));
    let img = r.render_offscreen(&dl, &fonts, 64, 32, 1.0, hex(0x000000));
    assert!(px(&img, 64, 4, 16)[0] > 200 && px(&img, 64, 60, 16)[2] > 200);
}

#[test]
fn atlas_overflow_recycles_without_corruption() {
    let Some(mut r) = renderer() else { return };
    let fonts = Fonts::load();
    // Muchos tamaños distintos llenan el atlas varias veces; el último cuadro debe seguir correcto.
    for size in (8..200).step_by(3) {
        let mut dl = DrawList::default();
        dl.text(&fonts, FontId::Mono, size as f32, 0.0, 0.0, hex(0xFFFFFF), "ABCDEFGHIJKLMNOPQRSTUVWXYZ@#%&");
        r.render_offscreen(&dl, &fonts, 32, 32, 1.0, hex(0x000000));
    }
    let mut dl = DrawList::default();
    dl.rect(Rect::new(0.0, 0.0, 8.0, 8.0), hex(0xFFFFFF));
    let img = r.render_offscreen(&dl, &fonts, 32, 32, 1.0, hex(0x000000));
    assert_eq!(px(&img, 32, 4, 4)[0], 255);
    assert_eq!(px(&img, 32, 20, 20)[0], 0);
}

#[test]
fn fonts_measure_monospace() {
    let fonts = Fonts::load();
    let a = fonts.measure(FontId::Mono, 12.0, "MMMM", 0.0);
    let b = fonts.measure(FontId::Mono, 12.0, "....", 0.0);
    assert!((a - b).abs() < 0.01);
    assert!(fonts.measure(FontId::Ui, 12.0, "Archivo", 0.1) > fonts.measure(FontId::Ui, 12.0, "Archivo", 0.0));
}

#[test]
fn serif_loads_and_measures() {
    let fonts = Fonts::load();
    let s = fonts.measure(FontId::Serif, 15.0, "Capas", 0.0);
    assert!(s > 0.0);
    assert!((s - fonts.measure(FontId::Ui, 15.0, "Capas", 0.0)).abs() > 0.1);
}

#[test]
fn serif_covers_spanish() {
    let fonts = Fonts::load();
    for c in "Parámetros Exportación Añadir ¿ñ".chars() {
        assert_eq!(fonts.resolve(FontId::Serif, c), FontId::Serif, "{c:?}");
    }
}

#[test]
fn drawlist_reports_colors_and_fonts() {
    let fonts = Fonts::load();
    let mut dl = DrawList::default();
    dl.rect(Rect::new(0.0, 0.0, 4.0, 4.0), hex(0x123456));
    dl.text(&fonts, FontId::Serif, 15.0, 0.0, 0.0, hex(0xABCDEF), "Capas");
    assert!(dl.uses_color(hex(0x123456)));
    assert!(dl.uses_color(hex(0xABCDEF)));
    assert!(!dl.uses_color(hex(0x000001)));
    assert!(dl.uses_font(FontId::Serif));
    assert!(!dl.uses_font(FontId::Mono));
}

#[test]
fn drawlist_fades_and_shifts_since_mark() {
    let mut dl = DrawList::default();
    dl.rect(Rect::new(0.0, 0.0, 4.0, 4.0), hex(0x112233));
    let m = dl.mark();
    dl.rect(Rect::new(10.0, 10.0, 4.0, 4.0), hex(0x445566));
    dl.fade_since(m, 0.5);
    dl.shift_since(m, 3.0, -2.0);
    assert!(dl.uses_color(hex(0x112233)), "lo anterior a la marca no cambia");
    assert!(!dl.uses_color(hex(0x445566)));
    assert!(dl.uses_color(with_alpha(hex(0x445566), 0.5)));
    assert_eq!(dl.bounds_since(m), Some(Rect::new(13.0, 8.0, 4.0, 4.0)));
}
