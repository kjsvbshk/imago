//! Tokens de estilo de la 0.3 (de `docs/mockups/imago-0.3/tokens.json`).

/// Escala de espaciado en px lógicos.
pub const SP: [f32; 6] = [4.0, 8.0, 12.0, 16.0, 24.0, 32.0];
/// Título de diálogo (Source Serif 4).
pub const FS_DIALOG: f32 = 20.0;
/// Título de sección (Source Serif 4).
pub const FS_SECTION: f32 = 15.0;
/// Texto de interfaz (Inter).
pub const FS_UI: f32 = 13.0;
/// Etiquetas y descripciones (Inter).
pub const FS_LABEL: f32 = 11.0;
/// Datos y valores (JetBrains Mono).
pub const FS_DATA: f32 = 11.0;
/// Radio de esquina de controles (botones, campos, listas).
pub const R_CTRL: f32 = 6.0;
/// Radio de tarjetas y menús desplegables.
pub const R_CARD: f32 = 10.0;
/// Radio de diálogos.
pub const R_DIALOG: f32 = 14.0;

/// Mezcla de dos colores (`t` = 0 → `a`, 1 → `b`), opaca.
pub fn mix(a: imago_render::Color, b: imago_render::Color, t: f32) -> imago_render::Color {
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    [l(a[0], b[0]), l(a[1], b[1]), l(a[2], b[2]), 255]
}
