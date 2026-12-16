# IMAGO · Fase 1 — Motor ASCII y CLI · Plan de implementación

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Un motor de conversión imagen → arte de caracteres, 100 % propio, y una CLI `imago` que convierte una imagen a PNG, TXT o ANSI con calidad igual al script de referencia.

**Architecture:** Workspace de Cargo. `imago-core` (sin dependencias) contiene buffers de imagen, resample, color, CLAHE, rampas, dithering, tintas y el conversor. `imago-io` carga imágenes (`image`), rasteriza la fuente (`fontdue`) para calibrar glifos y renderizar PNG por software, y exporta TXT/ANSI. `imago-cli` une todo.

**Tech Stack:** Rust 1.100 estable · `image` 0.25 (features png, jpeg, webp) · `fontdue` 0.9 · `clap` 4 (derive) · `anyhow` 1 · Python 3.13 + opencv-python solo para la prueba de paridad.

**Spec:** `docs/superpowers/specs/2026-12-15-imago-design.md` (leer también `docs/reference/load_grid.py`).

## Global Constraints

- `imago-core` no tiene dependencias externas (solo `std`).
- Nada de OpenCV, imageproc ni bibliotecas de procesamiento de imágenes en Rust: resample, HSV, CLAHE, dithering son código propio.
- Parámetros por defecto (del script de referencia): rampa `" .:-=+*xoa0#%@"`, saturación ×1.25, CLAHE de color 2.0 / teselas 8×8, brillo V×1.3+25, CLAHE de luminancia 2.5 / 8×8, gamma 0.8, `y_align` 0.3.
- Convención HSV de 8 bits como OpenCV: H en 0–180, S y V en 0–255.
- Luminancia: `Y = 0.299R + 0.587G + 0.114B`.
- Fuente por defecto: JetBrains Mono Regular (OFL), en `assets/fonts/JetBrainsMono-Regular.ttf`.
- Tintas del lienzo: `fuente` (color por celda), `espectro` (degradado 135° `#FF5E3A 0%, #FFB238 25%, #B7F774 50%, #3AD6E0 75%, #7A5CFF 100%`), `fosforo` `#B7F774`, `ambar` `#FFB000`, `papel` `#F5F4ED`. Fondo del lienzo `#101110`.
- Rampas predefinidas: `clasico` = `" .:-=+*xoa0#%@"`, `bloques` = `" ░▒▓█"`, `binario` = `" .01"`, `denso` = `" .'`,:;-~+=*tfjxnuvczoa0#%@"`.
- Plataforma: Windows 11; rutas con espacios y acentos deben funcionar.
- Commits en el repo `imago/` al final de cada tarea; no se hace push.

## Review Focus

1. **Imagen plana** (todos los píxeles iguales): la normalización min-max divide por cero → debe dar una rejilla de un solo carácter, sin NaN ni pánico. (Tarea 7)
2. **Imagen más chica que la rejilla** (p. ej. 20×12 px a 160 columnas): el resample debe ampliar sin pánico ni celdas vacías. (Tarea 2)
3. **Rampas Unicode** (`bloques`): se indexa por `char`, no por byte; un glifo que falta en la fuente se informa, no rompe el render. (Tareas 5 y 8)
4. **PNG en escala de grises o con transparencia**: se convierte a RGB8 componiendo el alfa sobre `#101110`. (Tarea 8)
5. **Archivo inexistente o corrupto**: la CLI muestra un mensaje claro y sale con código 1, sin pánico. (Tarea 9)

---

## Estructura de archivos

```
imago/
├── Cargo.toml                       workspace
├── assets/fonts/JetBrainsMono-Regular.ttf
├── crates/
│   ├── imago-core/src/
│   │   ├── lib.rs                   re-exports
│   │   ├── image.rs                 RgbImage, GrayImage, Rgb
│   │   ├── grid.rs                  Cell, CellGrid
│   │   ├── resample.rs              resize_area, cover_crop, rows_for
│   │   ├── color.rs                 rgb_to_hsv, hsv_to_rgb, to_gray
│   │   ├── clahe.rs                 clahe
│   │   ├── ramp.rs                  Ramp, presets, calibrate
│   │   ├── dither.rs                quantize, dither_fs
│   │   ├── ink.rs                   Ink, apply_ink
│   │   └── convert.rs               ConvertParams, convert
│   ├── imago-io/src/
│   │   ├── lib.rs
│   │   ├── load.rs                  load_image
│   │   ├── font.rs                  MonoFont (métricas, cobertura, raster)
│   │   ├── render.rs                render_png
│   │   └── text.rs                  to_txt, to_ansi
│   └── imago-cli/src/main.rs
├── tests/parity/                    prueba de paridad con Python
└── docs/ …
```

---

### Task 1: Workspace, buffers de imagen y rejilla de celdas

**Files:**
- Create: `Cargo.toml`, `.gitignore`, `crates/imago-core/Cargo.toml`, `crates/imago-core/src/{lib.rs,image.rs,grid.rs}`

**Interfaces:**
- Produces:
  - `pub struct Rgb { pub r: u8, pub g: u8, pub b: u8 }` (Copy, Eq, Debug) + `Rgb::from_hex(&str) -> Option<Rgb>`
  - `pub struct RgbImage { pub width: u32, pub height: u32, pub data: Vec<Rgb> }` con `new(w,h,fill)`, `get(x,y) -> Rgb`, `set(x,y,Rgb)`
  - `pub struct GrayImage { pub width: u32, pub height: u32, pub data: Vec<u8> }` con `new`, `get`, `set`
  - `pub struct Cell { pub ch: char, pub fg: Rgb }`
  - `pub struct CellGrid { pub cols: u32, pub rows: u32, pub cells: Vec<Cell> }` con `new(cols, rows, fill: Cell)`, `get(c,r) -> Cell`, `set(c,r,Cell)`; fila mayor (`r * cols + c`)

- [ ] **Step 1:** `git init` en `imago/`; workspace con `members = ["crates/*"]`, `resolver = "2"`; `.gitignore` con `target/`.
- [ ] **Step 2: Tests que fallan** en `grid.rs` y `image.rs`:
  - `grid_index_is_row_major`: grid 3×2, `set(2,1, Cell{ch:'@',..})` → `cells[5].ch == '@'`.
  - `rgb_from_hex`: `Rgb::from_hex("#B7F774") == Some(Rgb{r:0xB7,g:0xF7,b:0x74})`; `from_hex("zz")` es `None`.
  - `rgb_image_get_set`: set (1,1) en 2×2 y leerlo.
- [ ] **Step 3:** `cargo test -p imago-core` → FAIL (no compila).
- [ ] **Step 4:** Implementar los tipos.
- [ ] **Step 5:** `cargo test -p imago-core` → PASS.
- [ ] **Step 6:** Commit `core: workspace, buffers y rejilla`.

### Task 2: Resample por área y recorte "cover"

**Files:** Create `crates/imago-core/src/resample.rs`

**Interfaces:**
- Consumes: `RgbImage`, `GrayImage` (Task 1)
- Produces:
  - `pub fn resize_area(img: &RgbImage, w: u32, h: u32) -> RgbImage`
  - `pub fn cover_crop(img: &RgbImage, aspect: f32, y_align: f32) -> RgbImage` — recorta (sin escalar) al mayor rectángulo con `ancho/alto == aspect`, centrado en X, con `y0 = ((alto_sobrante) * y_align) as u32`.
  - `pub fn rows_for(cols: u32, aspect: f32, cell_w: f32, cell_h: f32) -> u32` = `max(1, round(cols * cell_w / (aspect * cell_h)))`, donde `aspect` = ancho/alto del lienzo.

Resample por área = promedio de los píxeles fuente cubiertos por cada píxel destino, ponderado por la fracción de cobertura (como `INTER_AREA` al reducir). Al ampliar, cada destino toma el píxel fuente que contiene su centro.

- [ ] **Step 1: Tests que fallan:**
  - `area_downscale_averages_blocks`: 4×4 con bloques 2×2 de valores (0,100,200,40) → 2×2 con exactamente esos valores.
  - `area_uniform_stays_uniform`: 37×23 todo (10,20,30) → 7×5 todo (10,20,30).
  - `area_upscale_small_image`: 20×12 → 160×80 sin pánico y con `data.len() == 12800`.
  - `cover_crop_wide_to_portrait`: 400×200, aspect 0.8, y_align 0.3 → 160×200, columna x=0 del resultado = columna x=120 del original.
  - `cover_crop_y_align`: 100×300, aspect 1.0, y_align 0.3 → 100×100 empezando en y=60.
  - `rows_for_default`: `rows_for(160, 1080.0/1350.0, 0.6, 1.0) == 120`.
- [ ] **Step 2:** `cargo test -p imago-core resample` → FAIL.
- [ ] **Step 3:** Implementar.
- [ ] **Step 4:** `cargo test -p imago-core resample` → PASS.
- [ ] **Step 5:** Commit `core: resample por área y recorte cover`.

### Task 3: Color — gris y HSV estilo OpenCV

**Files:** Create `crates/imago-core/src/color.rs`

**Interfaces:**
- Produces:
  - `pub fn to_gray(img: &RgbImage) -> GrayImage` (Y = 0.299R+0.587G+0.114B, redondeo al entero más cercano)
  - `pub fn rgb_to_hsv(c: Rgb) -> (u8, u8, u8)` — H 0–180, S/V 0–255 (fórmulas de `cv2.COLOR_RGB2HSV` para 8 bits)
  - `pub fn hsv_to_rgb(h: u8, s: u8, v: u8) -> Rgb`

- [ ] **Step 1: Tests que fallan:**
  - `gray_weights`: (255,0,0)→76, (0,255,0)→150, (0,0,255)→29, (255,255,255)→255.
  - `hsv_primaries`: rojo → (0,255,255); verde → (60,255,255); azul → (120,255,255); gris (128,128,128) → (0,0,128).
  - `hsv_roundtrip`: para 1000 colores pseudoaleatorios (LCG fijo, semilla 42), `hsv_to_rgb(rgb_to_hsv(c))` difiere ≤ 3 por canal.
- [ ] **Step 2:** `cargo test -p imago-core color` → FAIL.
- [ ] **Step 3:** Implementar.
- [ ] **Step 4:** `cargo test -p imago-core color` → PASS.
- [ ] **Step 5:** Commit `core: gris y HSV`.

### Task 4: CLAHE propio

**Files:** Create `crates/imago-core/src/clahe.rs`

**Interfaces:**
- Produces: `pub fn clahe(img: &GrayImage, clip_limit: f32, tiles_x: u32, tiles_y: u32) -> GrayImage`

Algoritmo (equivalente a `cv2.createCLAHE`): si el tamaño no es múltiplo de las teselas, rellenar por reflexión (`BORDER_REFLECT_101`) hasta serlo. Por tesela: histograma de 256; `clip = max(1, (clip_limit * area_tesela / 256) as u32)`; recortar cada bin a `clip`, sumar el exceso y repartirlo: `exceso/256` a cada bin y el resto, de uno en uno, a bins espaciados `max(256/resto, 1)` empezando en 0. LUT = CDF escalada por `255/area_tesela`, redondeada y saturada. Cada píxel interpola bilinealmente las LUT de las 4 teselas cuyos centros lo rodean (en los bordes se usa la tesela más cercana).

- [ ] **Step 1: Tests que fallan:**
  - `clahe_constant_image_is_stable`: 64×64 todo 100 → todos los píxeles iguales entre sí (sin bandas).
  - `clahe_increases_contrast`: degradado horizontal 64×64 de 100 a 140 → rango de salida (max−min) ≥ 80.
  - `clahe_non_multiple_size`: 61×37 no entra en pánico y conserva el tamaño.
  - `clahe_is_monotonic_in_tile`: dentro de una imagen con una sola tesela (tiles 1×1), píxeles de entrada mayores nunca dan salida menor.
- [ ] **Step 2:** `cargo test -p imago-core clahe` → FAIL.
- [ ] **Step 3:** Implementar.
- [ ] **Step 4:** `cargo test -p imago-core clahe` → PASS.
- [ ] **Step 5:** Commit `core: CLAHE`.

### Task 5: Rampas y calibración de glifos

**Files:** Create `crates/imago-core/src/ramp.rs`

**Interfaces:**
- Produces:
  - `pub struct Ramp { chars: Vec<char> }` con `Ramp::new(s: &str) -> Ramp` (por `char`, no bytes), `len()`, `get(i) -> char`, `index_for(lum: f32) -> usize` = `clamp(round(lum * (len-1)), 0, len-1)` con `lum` en 0..1
  - `pub fn preset(name: &str) -> Option<Ramp>` con los 4 presets de Global Constraints
  - `pub fn calibrate(chars: &str, coverage: impl Fn(char) -> f32) -> Ramp` — ordena por cobertura ascendente; empates en el orden original; elimina duplicados

- [ ] **Step 1: Tests que fallan:**
  - `ramp_counts_chars_not_bytes`: `preset("bloques").unwrap().len() == 5`.
  - `index_for_extremes`: rampa clásica, `index_for(0.0)==0`, `index_for(1.0)==13`, `index_for(-1.0)==0`, `index_for(2.0)==13`.
  - `calibrate_sorts_by_coverage`: chars `"@. "` con cobertura {'@':0.6,'.':0.05,' ':0.0} → `" .@"`.
  - `unknown_preset_is_none`.
- [ ] **Step 2:** `cargo test -p imago-core ramp` → FAIL.
- [ ] **Step 3:** Implementar.
- [ ] **Step 4:** `cargo test -p imago-core ramp` → PASS.
- [ ] **Step 5:** Commit `core: rampas y calibración`.

### Task 6: Cuantización y dithering Floyd–Steinberg

**Files:** Create `crates/imago-core/src/dither.rs`

**Interfaces:**
- Produces:
  - `pub fn quantize(lum: &[f32], levels: usize) -> Vec<usize>` — `round(l * (levels-1))`, saturado
  - `pub fn dither_fs(lum: &[f32], cols: u32, rows: u32, levels: usize) -> Vec<usize>` — difusión del error 7/16, 3/16, 5/16, 1/16, recorrido serpentina

- [ ] **Step 1: Tests que fallan:**
  - `quantize_matches_rounding`: `[0.0, 0.5, 1.0]` con 3 niveles → `[0,1,2]`.
  - `dither_preserves_mean`: rejilla 64×64 toda 0.3 con 2 niveles → proporción de 1s entre 0.27 y 0.33.
  - `dither_extremes_untouched`: todo 0.0 → todo 0; todo 1.0 → todo `levels-1`.
- [ ] **Step 2:** `cargo test -p imago-core dither` → FAIL.
- [ ] **Step 3:** Implementar.
- [ ] **Step 4:** `cargo test -p imago-core dither` → PASS.
- [ ] **Step 5:** Commit `core: dithering`.

### Task 7: Conversor y tintas

**Files:** Create `crates/imago-core/src/{convert.rs,ink.rs}`; modify `lib.rs`

**Interfaces:**
- Consumes: Tasks 1–6.
- Produces:
  - `pub enum Dither { None, FloydSteinberg }`
  - `pub struct ConvertParams { pub cols: u32, pub rows: u32, pub y_align: f32, pub saturation: f32, pub color_clahe: f32, pub brightness_mul: f32, pub brightness_add: f32, pub lum_clahe: f32, pub clahe_tiles: u32, pub gamma: f32, pub ramp: Ramp, pub dither: Dither, pub invert: bool }` con `Default` = valores de Global Constraints, `cols 160`, `rows 100`, `brightness_mul 1.3`, `brightness_add 25.0`, `clahe_tiles 8`, `Dither::None`, `invert false`
  - `pub fn convert(img: &RgbImage, p: &ConvertParams, aspect: f32) -> CellGrid` — `aspect` = ancho/alto del lienzo de salida
  - `pub enum Ink { Fuente, Espectro, Fosforo, Ambar, Papel }` + `Ink::parse(&str) -> Option<Ink>`
  - `pub fn apply_ink(grid: &mut CellGrid, ink: Ink)` — `Fuente` no cambia nada; sólidos fijan `fg`; `Espectro` asigna a cada celda el color del degradado de 135° en su posición normalizada (t = proyección de (c/cols, r/rows) sobre la diagonal, 0..1), interpolando linealmente entre las 5 paradas

Pasos de `convert`, en este orden (paridad con `load_grid.py`): `cover_crop(img, aspect, y_align)` → `resize_area(cols, rows)` → color: HSV, S×saturation, CLAHE(color_clahe) sobre V, V×brightness_mul+brightness_add, saturar, volver a RGB → luminancia: `to_gray` → CLAHE(lum_clahe) → /255 → normalizar min-max (si max==min, todo 0.0) → `invert` opcional (1−l) → `l^gamma` → índice por `Ramp::index_for` o `dither_fs` con `ramp.len()` niveles.

- [ ] **Step 1: Tests que fallan:**
  - `convert_dimensions`: imagen 300×200, cols 80, rows 40 → grid 80×40.
  - `convert_flat_image_no_nan`: imagen 50×50 toda (90,90,90) → todas las celdas con el mismo `ch` (el primero de la rampa).
  - `convert_gradient_monotonic`: degradado horizontal negro→blanco 400×100, cols 40, rows 10, `lum_clahe` 0.0001 → en cada fila el índice de rampa no decrece de izquierda a derecha.
  - `convert_invert_flips`: con `invert`, la celda más clara pasa a ser el primer carácter.
  - `ink_espectro_corners`: grid 10×10 → celda (0,0) = `#FF5E3A`, celda (9,9) = `#7A5CFF` (±2 por canal).
  - `ink_solid`: `Ink::Fosforo` → todas las celdas `#B7F774`.
- [ ] **Step 2:** `cargo test -p imago-core convert ink` → FAIL.
- [ ] **Step 3:** Implementar.
- [ ] **Step 4:** `cargo test -p imago-core` → PASS (todo el crate).
- [ ] **Step 5:** Commit `core: conversor y tintas`.

### Task 8: imago-io — carga, fuente, render PNG, TXT y ANSI

**Files:**
- Create: `crates/imago-io/Cargo.toml` (`image = { version = "0.25", default-features = false, features = ["png","jpeg","webp"] }`, `fontdue = "0.9"`, `anyhow = "1"`), `src/{lib.rs,load.rs,font.rs,render.rs,text.rs}`
- Create: `assets/fonts/JetBrainsMono-Regular.ttf` (descargar de la release oficial de JetBrains/JetBrainsMono, archivo `fonts/ttf/JetBrainsMono-Regular.ttf`) y `assets/fonts/OFL.txt`

**Interfaces:**
- Consumes: `RgbImage`, `CellGrid`, `Rgb` (core)
- Produces:
  - `pub fn load_image(path: &Path) -> anyhow::Result<RgbImage>` — cualquier formato soportado → RGB8; alfa compuesto sobre `#101110`
  - `pub struct MonoFont` con `MonoFont::from_bytes(&[u8], px: f32) -> anyhow::Result<MonoFont>`, `cell_size() -> (u32, u32)` (avance de `'M'` redondeado, alto de línea redondeado), `coverage(ch) -> f32` (fracción de tinta del glifo en su celda, 0..1), `has_glyph(ch) -> bool`
  - `pub fn render_png(grid: &CellGrid, font: &MonoFont, bg: Rgb) -> RgbImage` — tamaño `cols*cw × rows*ch`; cada glifo se mezcla sobre el fondo con su cobertura alfa; glifo faltante → se dibuja `'?'`
  - `pub fn missing_glyphs(grid: &CellGrid, font: &MonoFont) -> Vec<char>`
  - `pub fn to_txt(grid: &CellGrid) -> String` — filas unidas por `\n`, sin espacios finales recortados
  - `pub fn to_ansi(grid: &CellGrid) -> String` — por celda `\x1b[38;2;R;G;Bm` solo cuando cambia el color; `\x1b[0m` al final de cada fila

- [ ] **Step 1: Tests que fallan** (`crates/imago-io/tests/io.rs`, fuente cargada con `include_bytes!` desde `assets/fonts`):
  - `load_gray_png_as_rgb`: escribir un PNG L8 2×2 a un temporal, cargar → píxel (v,v,v).
  - `load_rgba_composites_on_carbon`: PNG RGBA con alfa 0 → (0x10,0x11,0x10).
  - `load_missing_file_errors`: ruta inexistente → `Err` cuyo mensaje contiene la ruta.
  - `font_coverage_order`: `coverage(' ') == 0.0` y `coverage('@') > coverage('.')`.
  - `font_has_block_glyphs`: `has_glyph('█')` es true.
  - `render_png_size`: grid 10×5 → imagen `10*cw × 5*ch`, y una rejilla de espacios es toda del color de fondo.
  - `txt_roundtrip`: grid 3×2 con "abc"/"def" → `"abc\ndef"`.
  - `ansi_emits_color_once_per_run`: fila de 3 celdas del mismo color → exactamente una secuencia `38;2;`.
- [ ] **Step 2:** `cargo test -p imago-io` → FAIL.
- [ ] **Step 3:** Implementar.
- [ ] **Step 4:** `cargo test -p imago-io` → PASS.
- [ ] **Step 5:** Commit `io: carga, fuente, render PNG, TXT y ANSI`.

### Task 9: CLI `imago`

**Files:** Create `crates/imago-cli/Cargo.toml` (`[[bin]] name = "imago"`, `clap = { version = "4", features = ["derive"] }`, `anyhow`), `src/main.rs`, `crates/imago-cli/tests/cli.rs`

**Interfaces:**
- Consumes: `convert`, `ConvertParams`, `apply_ink`, `Ink`, `preset`, `calibrate` (core); `load_image`, `MonoFont`, `render_png`, `to_txt`, `to_ansi`, `missing_glyphs` (io)
- Produces: comando

```
imago convert <ENTRADA> -o <SALIDA> [--cols 160] [--rows N] [--aspect 0.8]
      [--ramp clasico|bloques|binario|denso|"<caracteres>"] [--calibrate]
      [--gamma 0.8] [--clahe 2.5] [--saturation 1.25] [--y-align 0.3]
      [--dither none|fs] [--invert] [--ink fuente|espectro|fosforo|ambar|papel]
      [--font-size 12] [--font <ruta.ttf>]
```
  Formato por extensión de salida: `.png`, `.txt`, `.ans`. Si falta `--rows`, se calcula con `rows_for(cols, aspect, cw, ch)`; si falta `--aspect`, se usa el de la imagen de entrada. `--calibrate` reordena la rampa con `MonoFont::coverage`. Glifos faltantes → aviso por stderr. Errores → mensaje `error: …` y código de salida 1.

- [ ] **Step 1: Tests que fallan** (`tests/cli.rs`, ejecutando el binario con `env!("CARGO_BIN_EXE_imago")` sobre un PNG de degradado generado en un directorio temporal):
  - `cli_png_output`: sale con 0 y crea un PNG no vacío.
  - `cli_txt_output_dims`: `--cols 40 --rows 10 -o x.txt` → 10 líneas de 40 caracteres.
  - `cli_missing_input`: entrada inexistente → código 1, stderr empieza con `error:`, sin `panicked`.
  - `cli_unicode_path`: entrada en un directorio llamado `ñandú imágenes` funciona.
- [ ] **Step 2:** `cargo test -p imago-cli` → FAIL.
- [ ] **Step 3:** Implementar.
- [ ] **Step 4:** `cargo test --workspace` → PASS.
- [ ] **Step 5:** Prueba manual: `cargo run --release -p imago-cli -- convert brand/assets/cicada-original.webp -o cigarra.png --cols 120 --ink fosforo`, abrir `cigarra.png` y confirmar que la cigarra se reconoce.
- [ ] **Step 6:** Commit `cli: comando convert`.

### Task 10: Prueba de paridad con el script de referencia

**Files:** Create `tests/parity/dump_indices.py`, `tests/parity/README.md`, `tests/fixtures/` (foto libre de derechos, p. ej. un retrato de Wikimedia Commons en dominio público, ≤1 MB, con su atribución en `tests/fixtures/SOURCES.md`); add `crates/imago-cli/tests/parity.rs`; add flag oculto `--dump-indices <ruta.csv>` a la CLI

**Interfaces:**
- Consumes: CLI (Task 9)
- Produces: `dump_indices.py <imagen> <cols> <rows> <salida.csv>` — usa `load_grid` de `docs/reference/load_grid.py` con `COLS/ROWS` pasados por argumento y escribe la matriz de índices; el test Rust compara con `--dump-indices` de la CLI pasando `--aspect` = `(cols*7)/(rows*13)` (celda 7×13 del script) para que el recorte coincida.

- [ ] **Step 1: Test que falla** `parity_with_reference` (marcado `#[ignore]`: requiere Python con opencv): ejecuta ambos sobre la foto de `tests/fixtures/` a 160×100 → coincidencia exacta de índice en ≥95 % de las celdas y diferencia ≤1 en ≥99 %.
- [ ] **Step 2:** `pip install opencv-python numpy pillow` y `cargo test -p imago-cli -- --ignored parity` → FAIL.
- [ ] **Step 3:** Implementar el volcado y ajustar el núcleo solo si la diferencia viene de un error real (no por redondeo).
- [ ] **Step 4:** `cargo test -p imago-cli -- --ignored parity` → PASS; anotar el porcentaje obtenido en `tests/parity/README.md`.
- [ ] **Step 5:** Commit `test: paridad con el script de referencia`.

---

## Fases siguientes (esquema; se planifican en detalle al terminar la anterior)

2. **Renderer + ventana**: `imago-render` (wgpu, atlas de glifos con `fontdue`, rectángulos y glifos instanciados, render a textura) y `imago-app` con winit mostrando una conversión con zoom y desplazamiento.
3. **UI propia**: `imago-ui` en modo inmediato; layout y medidas del mockup (`docs/reference/mockup/editor.dc.html`), widgets, 9 temas con sus tokens, panel de parámetros conectado al núcleo, diálogo de Ajustes.
4. **Documento**: `imago-doc` con capas, compuesto, herramientas (pincel, borrador, relleno, texto, cuentagotas), deshacer/rehacer por comandos, `.imago` versionado.
5. **Animación**: línea de tiempo, pistas y fotogramas clave, generador planeta (`imago-gen`), video de entrada por ffmpeg.
6. **Exportación** de secuencias y MP4 (ffmpeg, con aviso si falta), ajustes persistidos en `%APPDATA%\imago`.
7. **Pulido y empaquetado** Windows: icono (cigarra completa sobre `#101110`), pantalla de carga con la composición vertical, instalador.
