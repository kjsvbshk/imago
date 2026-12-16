//! Paridad con `docs/reference/load_grid.py`. Requiere Python con opencv-python, numpy y pillow:
//! `cargo test -p imago-cli -- --ignored parity`
use std::path::PathBuf;
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

fn read_csv(p: &PathBuf) -> Vec<i32> {
    std::fs::read_to_string(p).unwrap().split([',', '\n']).map(|v| v.trim().parse().unwrap()).collect()
}

fn compare(a: &[i32], b: &[i32]) -> (f32, f32) {
    assert_eq!(a.len(), b.len());
    let n = a.len() as f32;
    let exact = a.iter().zip(b).filter(|(x, y)| x == y).count() as f32 / n;
    let near = a.iter().zip(b).filter(|(x, y)| (**x - **y).abs() <= 1).count() as f32 / n;
    (exact, near)
}

#[test]
#[ignore = "requiere Python con opencv-python"]
fn parity_with_reference() {
    let (cols, rows) = (160u32, 100u32);
    let img = root().join("tests/fixtures/mona-lisa.jpg");
    let dir = std::env::temp_dir().join(format!("imago-parity-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (py_csv, rs_csv) = (dir.join("py.csv"), dir.join("rs.csv"));

    let py = Command::new("python")
        .arg(root().join("tests/parity/dump_indices.py"))
        .args([img.to_str().unwrap(), &cols.to_string(), &rows.to_string(), py_csv.to_str().unwrap()])
        .arg(dir.join("small.png"))
        .output()
        .expect("python no está disponible");
    assert!(py.status.success(), "{}", String::from_utf8_lossy(&py.stderr));

    let run = |input: &PathBuf, aspect: f32, csv: &PathBuf| {
        let o = Command::new(env!("CARGO_BIN_EXE_imago"))
            .args(["convert", input.to_str().unwrap(), "-o", dir.join("x.txt").to_str().unwrap()])
            .args(["--cols", &cols.to_string(), "--rows", &rows.to_string(), "--aspect", &aspect.to_string()])
            .args(["--dump-indices", csv.to_str().unwrap()])
            .output()
            .unwrap();
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
        compare(&read_csv(&py_csv), &read_csv(csv))
    };

    // 1. Etapas posteriores al reescalado (color, CLAHE, normalización, gamma, rampa):
    //    se parte de la misma imagen reducida que produjo el script.
    let (stages, _) = run(&dir.join("small.png"), cols as f32 / rows as f32, &dir.join("stages.csv"));
    // 2. Proceso completo: el script amplía y luego reduce; IMAGO reduce una sola vez por área.
    let (exact, near) = run(&img, (cols * 7) as f32 / (rows * 13) as f32, &rs_csv);
    eprintln!("paridad: etapas {:.2}% · completo exacta {:.2}%, ±1 {:.2}%", stages * 100.0, exact * 100.0, near * 100.0);
    assert!(stages >= 0.99, "etapas {:.2}%", stages * 100.0);
    assert!(exact >= 0.80, "exacta {:.2}%", exact * 100.0);
    assert!(near >= 0.98, "±1 {:.2}%", near * 100.0);
}
