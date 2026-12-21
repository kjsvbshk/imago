//! Paridad con los tokens aprobados del mockup 0.3 (`docs/mockups/imago-0.3/tokens.json`).
use imago_render::{hex, Color};
use imago_ui::*;
use serde_json::Value;

fn tokens() -> Value {
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/mockups/imago-0.3/tokens.json");
    serde_json::from_str(&std::fs::read_to_string(p).expect("tokens.json")).expect("json")
}

fn hex_of(c: Color) -> String {
    format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2])
}

fn roles(t: &Theme) -> [(&'static str, Color); 11] {
    [
        ("bg", t.bg),
        ("panel", t.panel),
        ("surf", t.surf),
        ("line", t.line),
        ("text", t.text),
        ("muted", t.muted),
        ("accent", t.accent),
        ("ink", t.ink),
        ("sel", t.sel),
        ("special", t.special),
        ("special_ink", t.special_ink),
    ]
}

#[test]
fn themes_match_tokens_json() {
    let tk = tokens();
    let themes = tk["themes"].as_array().unwrap();
    assert_eq!(THEMES.len(), 11);
    assert_eq!(themes.len(), THEMES.len());
    for (t, j) in THEMES.iter().zip(themes) {
        assert_eq!(t.id, j["id"].as_str().unwrap());
        assert_eq!(t.name, j["name"].as_str().unwrap(), "{}", t.id);
        assert_eq!(t.desc, j["desc"].as_str().unwrap(), "{}", t.id);
        for (role, c) in roles(t) {
            assert_eq!(hex_of(c), j["colors"][role].as_str().unwrap().to_uppercase(), "{}.{}", t.id, role);
        }
    }
}

#[test]
fn new_themes_meet_contrast() {
    for id in ["especimen", "grabado"] {
        let t = theme(id);
        let pairs = [
            (t.text, t.bg, 4.5),
            (t.text, t.panel, 4.5),
            (t.text, t.surf, 4.5),
            (t.text, t.sel, 4.5),
            (t.muted, t.bg, 4.5),
            (t.muted, t.panel, 4.5),
            (t.muted, t.sel, 4.5),
            (t.ink, t.accent, 4.5),
            (t.special_ink, t.special, 4.5),
            (t.accent, t.panel, 3.0),
        ];
        for (i, (fg, bg, min)) in pairs.into_iter().enumerate() {
            let r = contrast(fg, bg);
            assert!(r >= min, "{id} par {i}: {r:.2} < {min}");
        }
    }
}

#[test]
fn contrast_matches_wcag() {
    assert!((contrast(hex(0x000000), hex(0xFFFFFF)) - 21.0).abs() < 0.01);
    assert!((contrast(hex(0xFFFFFF), hex(0x000000)) - 21.0).abs() < 0.01);
    assert!((contrast(hex(0x777777), hex(0x777777)) - 1.0).abs() < 0.001);
}

#[test]
fn style_matches_tokens_json() {
    let tk = tokens();
    let space: Vec<f32> = tk["space"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap() as f32).collect();
    assert_eq!(style::SP.to_vec(), space);
    let ty = &tk["type"];
    let f = |k: &str| ty[k].as_f64().unwrap() as f32;
    assert_eq!(style::FS_DIALOG, f("serif_dialog"));
    assert_eq!(style::FS_SECTION, f("serif_section"));
    assert_eq!(style::FS_UI, f("ui"));
    assert_eq!(style::FS_LABEL, f("label"));
    assert_eq!(style::FS_DATA, f("data"));
    assert_eq!(tk["serif"].as_str(), Some("Source Serif 4"));
}
