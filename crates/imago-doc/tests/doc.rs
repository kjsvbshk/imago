use imago_core::{Rgb, RgbImage};
use imago_doc::*;
use std::sync::Arc;

fn doc() -> Document {
    Document::new_default(40, 20)
}

fn frame(d: &Document, f: u32) -> Frame {
    composite(d, f, 0.6, &mut RenderCache::default())
}

#[test]
fn default_document_has_mockup_layers() {
    let d = doc();
    let names: Vec<&str> = d.layers.iter().map(|l| l.name.as_str()).collect();
    assert_eq!(names, ["Fondo", "Imagen fuente", "ASCII", "Dibujo a mano", "Generativo · planeta"]);
    assert!(!d.layers[1].visible);
    assert_eq!(d.timeline.frames, 120);
    assert_eq!(d.timeline.fps, 24);
}

#[test]
fn composite_draws_planet_and_background() {
    let f = frame(&doc(), 0);
    assert_eq!((f.grid.cols, f.grid.rows), (40, 20));
    assert_eq!(f.background, Rgb::new(0x10, 0x11, 0x10));
    assert_ne!(f.grid.get(20, 10).ch, ' ');
}

#[test]
fn hidden_or_transparent_layer_is_skipped() {
    let mut d = doc();
    let g = d.layer_index(LayerTag::Generative).unwrap();
    d.layers[g].visible = false;
    assert!(frame(&d, 0).grid.cells.iter().all(|c| c.ch == ' '));
    d.layers[g].visible = true;
    d.layers[g].opacity = 0.0;
    assert!(frame(&d, 0).grid.cells.iter().all(|c| c.ch == ' '));
}

#[test]
fn drawing_layer_paints_over_lower_layers() {
    let mut d = doc();
    let id = d.layer_id(LayerTag::Drawing).unwrap();
    let g = d.layer_index(LayerTag::Generative).unwrap();
    d.layers.swap(g, g - 1); // dibujo encima del generativo
    paint_cells(&mut d, id, &[(20, 10)], Some(DrawCell { ch: 'Z', fg: [1, 2, 3] }));
    let c = frame(&d, 0).grid.get(20, 10);
    assert_eq!((c.ch, c.fg), ('Z', Rgb::new(1, 2, 3)));
}

#[test]
fn ascii_layer_converts_source_image() {
    let mut d = doc();
    let mut img = RgbImage::new(80, 40, Rgb::new(0, 0, 0));
    for y in 0..40 {
        for x in 40..80 {
            img.set(x, y, Rgb::new(255, 255, 255));
        }
    }
    d.media.frames = vec![Arc::new(img)];
    let g = d.layer_index(LayerTag::Generative).unwrap();
    d.layers[g].visible = false;
    let f = frame(&d, 0);
    assert_eq!(f.grid.get(1, 10).ch, ' ');
    assert_eq!(f.grid.get(38, 10).ch, '@');
}

#[test]
fn opacity_mixes_color_toward_background() {
    let mut d = doc();
    d.ink = "papel".into();
    let g = d.layer_index(LayerTag::Generative).unwrap();
    d.layers[g].opacity = 0.5;
    let c = frame(&d, 0).grid.get(20, 10);
    // mitad entre #F5F4ED y #101110
    assert_eq!(c.fg, Rgb::new(0x83, 0x83, 0x7F));
}

#[test]
fn timeline_interpolates_linear_and_smooth() {
    let mut t = Timeline::new(120, 24);
    t.set_key(Param::Gamma, 0, 1.0, Ease::Linear);
    t.set_key(Param::Gamma, 100, 2.0, Ease::Linear);
    assert_eq!(t.value(Param::Gamma, 50), Some(1.5));
    assert_eq!(t.value(Param::Gamma, 110), Some(2.0));
    assert_eq!(t.value(Param::Seed, 10), None);
    t.set_key(Param::Grain, 0, 0.0, Ease::Smooth);
    t.set_key(Param::Grain, 100, 1.0, Ease::Smooth);
    let v = t.value(Param::Grain, 25).unwrap();
    assert!(v < 0.25 && v > 0.1, "{v}");
    t.remove_key(Param::Gamma, 100);
    assert_eq!(t.value(Param::Gamma, 50), Some(1.0));
}

#[test]
fn light_angle_track_animates_planet() {
    let d = doc();
    assert_ne!(frame(&d, 0).grid, frame(&d, 30).grid);
}

#[test]
fn undo_redo_stroke() {
    let mut d = doc();
    let id = d.layer_id(LayerTag::Drawing).unwrap();
    let mut h = History::default();
    let cmd = paint_cells(&mut d, id, &[(1, 1), (2, 1)], Some(DrawCell { ch: '#', fg: [9, 9, 9] }));
    h.push(cmd);
    assert_eq!(d.drawing_cell(id, 1, 1).map(|c| c.ch), Some('#'));
    assert!(h.undo(&mut d));
    assert_eq!(d.drawing_cell(id, 1, 1), None);
    assert!(h.redo(&mut d));
    assert_eq!(d.drawing_cell(id, 2, 1).map(|c| c.ch), Some('#'));
    assert!(!h.redo(&mut d));
}

#[test]
fn undo_snapshot_restores_params() {
    let mut d = doc();
    let mut h = History::default();
    let before = d.clone();
    d.cols = 80;
    h.push(Command::Replace { before: Box::new(before), after: Box::new(d.clone()) });
    h.undo(&mut d);
    assert_eq!(d.cols, 40);
}

#[test]
fn paint_out_of_range_is_ignored() {
    let mut d = doc();
    let id = d.layer_id(LayerTag::Drawing).unwrap();
    let cmd = paint_cells(&mut d, id, &[(40, 0), (0, 20), (999, 999)], Some(DrawCell { ch: '#', fg: [0, 0, 0] }));
    assert!(cmd.is_empty());
}

#[test]
fn flood_fill_is_bounded_by_different_chars() {
    let mut d = doc();
    let id = d.layer_id(LayerTag::Drawing).unwrap();
    let g = d.layer_index(LayerTag::Generative).unwrap();
    d.layers[g].visible = false;
    // pared vertical en la columna 5
    let wall: Vec<(u32, u32)> = (0..20).map(|r| (5, r)).collect();
    paint_cells(&mut d, id, &wall, Some(DrawCell { ch: '|', fg: [0, 0, 0] }));
    let grid = frame(&d, 0).grid;
    flood_fill(&mut d, &grid, id, 0, 0, DrawCell { ch: '.', fg: [0, 0, 0] });
    assert_eq!(d.drawing_cell(id, 4, 19).map(|c| c.ch), Some('.'));
    assert_eq!(d.drawing_cell(id, 5, 3).map(|c| c.ch), Some('|'));
    assert_eq!(d.drawing_cell(id, 6, 0), None);
}

#[test]
fn type_text_advances_and_clips() {
    let mut d = doc();
    let id = d.layer_id(LayerTag::Drawing).unwrap();
    type_text(&mut d, id, 37, 2, "hola", [1, 1, 1]);
    assert_eq!(d.drawing_cell(id, 37, 2).map(|c| c.ch), Some('h'));
    assert_eq!(d.drawing_cell(id, 39, 2).map(|c| c.ch), Some('l'));
}

#[test]
fn resize_keeps_drawing_top_left() {
    let mut d = doc();
    let id = d.layer_id(LayerTag::Drawing).unwrap();
    paint_cells(&mut d, id, &[(3, 3)], Some(DrawCell { ch: 'x', fg: [0, 0, 0] }));
    d.set_size(60, 30);
    assert_eq!(d.drawing_cell(id, 3, 3).map(|c| c.ch), Some('x'));
    assert_eq!((d.cols, d.rows), (60, 30));
}

#[test]
fn save_load_roundtrip_and_errors() {
    let dir = std::env::temp_dir().join(format!("imago-doc-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join("p.imago");
    let mut d = doc();
    let id = d.layer_id(LayerTag::Drawing).unwrap();
    paint_cells(&mut d, id, &[(1, 2)], Some(DrawCell { ch: 'ñ', fg: [5, 6, 7] }));
    save(&p, &d).unwrap();
    let back = load(&p).unwrap();
    assert_eq!(back.drawing_cell(id, 1, 2).map(|c| c.ch), Some('ñ'));
    assert_eq!(back.timeline, d.timeline);

    std::fs::write(&p, "{ esto no es json").unwrap();
    assert!(load(&p).is_err());
    let mut future: serde_json::Value = serde_json::to_value(&d).unwrap();
    future["version"] = 99.into();
    std::fs::write(&p, future.to_string()).unwrap();
    assert!(load(&p).unwrap_err().to_string().contains("versión"));
}

#[test]
fn load_tolerates_inconsistent_drawing_size() {
    let dir = std::env::temp_dir().join(format!("imago-doc-bad-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join("p.imago");
    let mut v: serde_json::Value = serde_json::to_value(doc()).unwrap();
    let i = v["layers"].as_array().unwrap().iter().position(|l| l["kind"]["type"] == "drawing").unwrap();
    v["layers"][i]["kind"]["cells"] = serde_json::json!([]);
    std::fs::write(&p, v.to_string()).unwrap();
    let d = load(&p).unwrap();
    let id = d.layer_id(LayerTag::Drawing).unwrap();
    assert_eq!(d.drawing_cell(id, 39, 19), None);
}

#[test]
fn set_cols_derives_rows_from_canvas_aspect() {
    let mut d = doc();
    d.aspect = 1.2;
    d.set_cols(80, 0.6);
    assert_eq!((d.cols, d.rows), (80, 40));
    d.aspect = 0.8;
    d.set_cols(80, 0.6);
    assert_eq!((d.cols, d.rows), (80, 60));
    d.set_cols(100_000, 0.6);
    assert!(d.cols <= 400 && d.rows <= 400);
}

fn load_json(name: &str, edit: impl FnOnce(&mut serde_json::Value)) -> anyhow::Result<Document> {
    let dir = std::env::temp_dir().join(format!("imago-doc-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join("p.imago");
    let mut v: serde_json::Value = serde_json::to_value(doc()).unwrap();
    edit(&mut v);
    std::fs::write(&p, v.to_string()).unwrap();
    load(&p)
}

#[test]
fn load_rejects_oversized_canvas_without_allocating() {
    let err = load_json("huge", |v| {
        v["cols"] = serde_json::json!(70000);
        v["rows"] = serde_json::json!(70000);
    })
    .unwrap_err();
    assert!(format!("{err:#}").contains("400"), "{err:#}");
}

#[test]
fn load_normalizes_timeline_ids_and_keys() {
    let d = load_json("norm", |v| {
        v["timeline"]["frames"] = serde_json::json!(0);
        v["timeline"]["fps"] = serde_json::json!(0);
        v["next_id"] = serde_json::json!(0);
        let keys = v["timeline"]["tracks"][0]["keys"].as_array_mut().unwrap();
        keys.reverse();
    })
    .unwrap();
    assert!(d.timeline.frames >= 1 && d.timeline.fps >= 1);
    let max_id = d.layers.iter().map(|l| l.id).max().unwrap();
    assert!(d.next_id > max_id);
    let keys = &d.timeline.tracks[0].keys;
    assert!(keys.windows(2).all(|w| w[0].frame < w[1].frame));
}

#[test]
fn render_cache_stays_within_cell_budget_at_max_size() {
    let mut d = Document::new_default(400, 400);
    let mut cache = RenderCache::default();
    // Cada fotograma tiene otro ángulo de luz: una entrada nueva por fotograma.
    for f in 0..120 {
        composite(&d, f, 0.6, &mut cache);
    }
    assert!(cache.cells() <= RenderCache::MAX_CELLS, "{} celdas", cache.cells());
    d.set_cols(40, 0.6);
    composite(&d, 0, 0.6, &mut cache);
    assert!(cache.cells() > 0);
}

#[test]
fn history_stays_within_cell_budget() {
    let mut d = Document::new_default(400, 400);
    let mut h = History::default();
    for i in 0..200 {
        let before = d.clone();
        d.timeline.fps = 1 + i % 60;
        h.push(Command::Replace { before: Box::new(before), after: Box::new(d.clone()) });
    }
    assert!(h.cells() <= History::MAX_CELLS, "{} celdas", h.cells());
    assert!(h.can_undo());
}

// ---------- 0.2 ----------

fn tags(d: &Document) -> Vec<LayerTag> {
    d.layers.iter().map(|l| l.kind.tag()).collect()
}

#[test]
fn new_blank_has_only_background_and_drawing() {
    let d = Document::new_blank(DocKind::Image, 80, 1.0, 0.6, false);
    assert_eq!(d.kind, DocKind::Image);
    assert_eq!(tags(&d), [LayerTag::Background, LayerTag::Drawing]);
    assert_eq!((d.cols, d.rows), (80, 48));
    assert!(d.timeline.tracks.is_empty());
    assert!(frame(&d, 0).grid.cells.iter().all(|c| c.ch == ' '));
}

#[test]
fn new_blank_template_adds_planet() {
    let img = Document::new_blank(DocKind::Image, 80, 1.0, 0.6, true);
    assert_eq!(tags(&img), [LayerTag::Background, LayerTag::Drawing, LayerTag::Generative]);
    assert!(img.timeline.tracks.is_empty());
    let vid = Document::new_blank(DocKind::Video, 80, 1.0, 0.6, true);
    assert!(vid.timeline.track(Param::LightAngle).is_some());
}

#[test]
fn paint_layer_recolors_only_non_empty_cells() {
    let mut d = Document::new_blank(DocKind::Image, 10, 2.0, 0.6, false);
    let draw = d.layer_id(LayerTag::Drawing).unwrap();
    paint_cells(&mut d, draw, &[(1, 1)], Some(DrawCell { ch: '#', fg: [255, 255, 255] }));
    let p = d.add_layer("Pintura de color", LayerKind::new_paint(d.cols, d.rows));
    paint_color(&mut d, p, &[(1, 1), (2, 1)], Some([255, 0, 0]));
    let f = frame(&d, 0);
    assert_eq!((f.grid.get(1, 1).ch, f.grid.get(1, 1).fg), ('#', imago_core::Rgb::new(255, 0, 0)));
    assert_eq!(f.grid.get(2, 1).ch, ' ', "la pintura no crea caracteres");
    d.layer_mut(p).unwrap().opacity = 0.5;
    let f = frame(&d, 0);
    assert_eq!(f.grid.get(1, 1).fg, imago_core::Rgb::new(255, 128, 128));
}

#[test]
fn fill_color_stops_at_different_colors() {
    let mut d = Document::new_blank(DocKind::Image, 10, 2.0, 0.6, false);
    let draw = d.layer_id(LayerTag::Drawing).unwrap();
    let w = DrawCell { ch: '#', fg: [255, 255, 255] };
    let g = DrawCell { ch: '#', fg: [0, 200, 0] };
    paint_cells(&mut d, draw, &[(0, 0), (1, 0), (2, 0)], Some(w));
    paint_cells(&mut d, draw, &[(3, 0), (4, 0)], Some(g));
    let p = d.add_layer("Pintura de color", LayerKind::new_paint(d.cols, d.rows));
    let grid = frame(&d, 0).grid;
    fill_color(&mut d, &grid, p, 0, 0, [0, 0, 255], 24);
    let f = frame(&d, 0);
    assert_eq!(f.grid.get(2, 0).fg, imago_core::Rgb::new(0, 0, 255));
    assert_eq!(f.grid.get(3, 0).fg, imago_core::Rgb::new(0, 200, 0));
}

#[test]
fn copy_cut_paste_roundtrip() {
    let mut d = Document::new_blank(DocKind::Image, 10, 2.0, 0.6, false);
    let id = d.layer_id(LayerTag::Drawing).unwrap();
    let a = DrawCell { ch: 'A', fg: [1, 2, 3] };
    paint_cells(&mut d, id, &[(1, 1), (2, 2)], Some(a));
    let sel = SelRect { x: 1, y: 1, w: 2, h: 2 };
    let r = copy_region(&d, id, sel);
    assert_eq!((r.w, r.h), (2, 2));
    clear_region(&mut d, id, sel);
    assert_eq!(d.drawing_cell(id, 1, 1), None);
    paste_region(&mut d, id, &r, 5, 0);
    assert_eq!(d.drawing_cell(id, 5, 0), Some(a));
    assert_eq!(d.drawing_cell(id, 6, 1), Some(a));
}

#[test]
fn paste_region_clips_at_canvas_edge() {
    let mut d = Document::new_blank(DocKind::Image, 10, 2.0, 0.6, false);
    let id = d.layer_id(LayerTag::Drawing).unwrap();
    let a = DrawCell { ch: 'A', fg: [1, 2, 3] };
    let r = Region { w: 3, h: 3, cells: vec![Some(a); 9] };
    assert_eq!((d.cols, d.rows), (10, 3));
    let cmd = paste_region(&mut d, id, &r, 9, 1);
    assert_eq!(d.drawing_cell(id, 9, 2), Some(a));
    assert!(!cmd.is_empty());
}

#[test]
fn v1_file_migrates_to_video() {
    let d = load_json("v1", |v| {
        v["version"] = serde_json::json!(1);
        v.as_object_mut().unwrap().remove("kind");
    })
    .unwrap();
    assert_eq!(d.kind, DocKind::Video);
    assert_eq!(d.timeline.range(), (0, d.timeline.frames));
    assert_eq!(d.version, FORMAT_VERSION);
}

#[test]
fn timeline_range_is_clamped() {
    let mut t = Timeline::new(100, 24);
    assert_eq!(t.range(), (0, 100));
    t.start = 30;
    t.end = 20;
    assert_eq!(t.range(), (30, 31));
    t.start = 500;
    t.end = 0;
    assert_eq!(t.range(), (99, 100));
}

#[test]
fn ensure_source_layers_inserts_below_drawing() {
    let mut d = Document::new_blank(DocKind::Image, 40, 1.0, 0.6, false);
    let (src, ascii) = d.ensure_source_layers();
    assert_eq!(tags(&d), [LayerTag::Background, LayerTag::Source, LayerTag::Ascii, LayerTag::Drawing]);
    assert!(!d.layer(src).unwrap().visible);
    assert_eq!(d.ensure_source_layers(), (src, ascii), "idempotente");
}

#[test]
fn every_layer_kind_describes_itself() {
    let d = Document::new_default(10, 5);
    for l in &d.layers {
        assert!(l.kind.describe().len() > 10);
    }
}
