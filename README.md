# IMAGO

**The art of transformation.** Motor nativo para crear, editar y animar arte de caracteres (ASCII) —
minimalismo editorial suizo, identidad de terminal retro y un laboratorio generativo.
Escrito en Rust con `winit` + `wgpu` y una interfaz propia (sin egui, Tauri ni Electron).

## Ejecutar

Requisitos: [Rust](https://rustup.rs) estable y una GPU con DirectX 12 o Vulkan.

```powershell
# Editor (IMAGO Studio)
cargo run --release -p imago-app

# Abrir directamente un archivo (.imago, imagen o video)
cargo run --release -p imago-app -- ruta\a\foto.jpg

# Línea de comandos: imagen → ASCII
cargo run --release -p imago-cli -- convert foto.jpg -o salida.png --cols 140
```

Para un ejecutable empaquetado: `powershell -ExecutionPolicy Bypass -File scripts/package.ps1`
genera `dist/IMAGO-<versión>-win64.zip` con `IMAGO.exe` (editor), `imago-cli.exe` (línea de comandos) y las licencias de las fuentes.

**Opcional — ffmpeg.** Exportar MP4 e importar video usan [ffmpeg](https://ffmpeg.org). Si no está en
el `PATH`, indica su ruta en *Ajustes → Exportación*. Sin ffmpeg todo lo demás funciona, incluida
la exportación de secuencias PNG.

## Cómo se usa

| Zona | Qué hace |
|---|---|
| **Barra de título** | Menús Archivo · Editar · Capa · Render · Animación · Exportar, nombre del documento (● = sin guardar), ajustes. Arrastra para mover la ventana; doble clic maximiza. |
| **Riel** | Seleccionar/mover (V), pincel de caracteres (B), borrador (E), relleno (G), texto (T), cuentagotas (I), generador. |
| **01 — Capas** | Clic activa · ◉ muestra/oculta · rueda sobre la fila cambia la opacidad en pasos de 5 %. |
| **02 — Charset** | La rampa de densidad (de menos a más tinta). Clic en un carácter = pincel. Presets calibrados midiendo la cobertura real de cada glifo. |
| **Lienzo** | Modos *Imagen → ASCII*, *Dibujo*, *Generativo*. Rueda = zoom hacia el cursor; botón central o herramienta Seleccionar = mover; `0` restablece. |
| **03 — Parámetros** | Columnas, gamma, CLAHE, saturación (o luz y grano en modo generativo). Si el parámetro está animado, mover el deslizador escribe una clave en el fotograma actual. |
| **04 — Exportar** | Elige PNG · TXT · ANSI · MP4 y pulsa **RENDERIZAR →**. La secuencia PNG está en el menú Exportar. |
| **Línea de tiempo** | Clic o arrastre en la regla = ir a un fotograma. Clic en una pista = añadir clave; clic derecho sobre una clave = quitarla. Espacio reproduce en bucle. |

Atajos: `Ctrl+N/O/S`, `Ctrl+Shift+S`, `Ctrl+I` importar imagen, `Ctrl+E` exportar, `Ctrl+Z` / `Ctrl+Shift+Z`
deshacer/rehacer, `Ctrl+,` ajustes, `←/→` fotograma, `Inicio/Fin`. También puedes arrastrar un archivo a la ventana.

Los documentos se guardan como `.imago` (JSON versionado; el guardado es atómico).

## Estructura

| Crate | Responsabilidad |
|---|---|
| `imago-core` | Conversión imagen → celdas, CLAHE idéntico a OpenCV, rampas calibradas, dithering, tintas. |
| `imago-io` | Carga de imágenes, fuente monoespaciada, PNG/TXT/ANSI, video vía ffmpeg. |
| `imago-gen` | Generador procedural (planeta con anillo, luz y grano con semilla). |
| `imago-doc` | Documento: capas, composición, línea de tiempo con interpolación, deshacer/rehacer, formato `.imago`. |
| `imago-render` | Renderizador 2D sobre wgpu: atlas de glifos, MSAA 4×, render fuera de pantalla. |
| `imago-ui` | Interfaz de modo inmediato propia y los 9 temas. |
| `imago-app` | IMAGO Studio (binario `imago-studio`). |
| `imago-cli` | Binario `imago` para conversión por lotes. |

Desarrollo: `cargo test --workspace` · `cargo clippy --workspace --all-targets`.
Para verificar la interfaz sin abrir ventana:
`cargo run -p imago-app -- --screenshot out/ui.png [--settings] [--splash] [--theme nord] [--frame 60]`.

## Marca

La identidad (cigarra, tipografía y composiciones) está en [`brand/`](brand/BRAND-GUIDELINES.md).
La imagen de la cigarra nunca se recorta, recolorea ni altera.

## Licencias

Código: MIT. Fuentes: JetBrains Mono e Inter bajo SIL Open Font License (`assets/fonts`).
