<p align="center">
  <img src="docs/img/banner.png" alt="IMAGO — The art of transformation." width="100%">
</p>

<h1 align="center">IMAGO</h1>

<p align="center"><strong>The art of transformation.</strong></p>

<p align="center">
  Motor nativo para crear, editar y animar arte de caracteres (ASCII).<br>
  Minimalismo editorial suizo · identidad de terminal retro · laboratorio generativo.<br>
  Rust + <code>winit</code> + <code>wgpu</code>, con interfaz propia (sin egui, Tauri ni Electron).
</p>

<p align="center">
  <a href="https://github.com/kjsvbshk/imago/releases/latest">Descargar para Windows</a> ·
  <a href="#cómo-se-usa">Cómo se usa</a> ·
  <a href="#atajos-de-teclado">Atajos</a> ·
  <a href="brand/BRAND-GUIDELINES.md">Marca</a>
</p>

---

![El editor de video de IMAGO, con el tema Espécimen](docs/img/editor.png)

## Qué hace

- **Convierte** fotos, GIF y videos en caracteres, con CLAHE idéntico a OpenCV y rampas calibradas midiendo la tinta real de cada glifo.
- **Dibuja** a mano con caracteres: pincel de 1 a 9 celdas, borrador, relleno, texto, cuentagotas y selección para copiar, cortar y mover.
- **Pinta color** sobre el resultado, en una capa propia, con trazo o por áreas.
- **Genera** arte procedural (planeta con anillo, luz y grano) y lo **anima** con claves por parámetro.
- **Exporta** PNG, TXT, ANSI, secuencia PNG y **MP4 H.264**, sin ffmpeg.

## Interfaz

Once temas para la interfaz: el lienzo conserva siempre los colores del documento. Los títulos van en Source Serif 4, la interfaz en Inter y los datos en JetBrains Mono.

| | |
|---|---|
| ![Editor de imagen con el tema Espécimen](docs/img/editor-imagen.png) | ![Editor de imagen con el tema claro Grabado](docs/img/tema-grabado.png) |
| **Editor de imagen** · tema Espécimen | **Tema Grabado**: la interfaz cambia, la lámina no |
| ![Menú radial de caracteres sobre el lienzo](docs/img/menu-radial.png) | ![Ajustes con los temas en tarjetas](docs/img/ajustes-temas.png) |
| **Menú radial**: mantén `C` sobre el lienzo, apunta y suelta | **Ajustes → Apariencia**: cada tema con su miniatura |

## Dos editores

Al crear un archivo (**Archivo → Nuevo**, `Ctrl+N`) eliges qué vas a hacer. El lienzo empieza en blanco, o con la plantilla del planeta si la marcas.

| | Editor de imagen | Editor de video |
|---|---|---|
| Fuente | Foto (PNG, JPG, WebP) o el primer cuadro de un GIF o video | MP4, MOV, WMV, AVI o GIF: hasta 30 s a 30 fps por defecto (ajustable hasta 60 s en *Ajustes → Video*) |
| Línea de tiempo | — | Miniaturas, recorte con entrada y salida, claves por parámetro y reproducción en bucle |
| Exporta | PNG · TXT · ANSI | MP4 · secuencia PNG · cuadro actual en PNG |

El primer inicio abre un **tutorial guiado** de 7 pasos, que puedes repetir desde **Ayuda → Tutorial**.

## Ejecutar

Descarga `IMAGO-0.2.0-win64.zip` desde [Releases](https://github.com/kjsvbshk/imago/releases), descomprímelo y abre `IMAGO.exe`.

Desde el código (hace falta [Rust](https://rustup.rs) estable, una GPU con DirectX 12 o Vulkan y, en Windows, las herramientas de compilación de C++ de Visual Studio):

```powershell
cargo run --release -p imago-app                      # IMAGO Studio
cargo run --release -p imago-app -- ruta\a\clip.gif   # abrir directamente un archivo
cargo run --release -p imago-cli -- convert foto.jpg -o salida.png --cols 140
```

Empaquetar: `powershell -ExecutionPolicy Bypass -File scripts/package.ps1` genera `dist/IMAGO-<versión>-win64.zip`.

GIF y MP4 se leen y escriben de forma nativa. En Windows los videos se decodifican con Media Foundation del sistema (H.264 de teléfonos y redes con B-frames, HEVC, aceleración por hardware); OpenH264 queda como respaldo. [ffmpeg](https://ffmpeg.org) es **opcional**: solo se usa para formatos que el sistema no abre. Si no está en el `PATH`, indica su ruta en *Ajustes → Exportación*.

En el editor de video, los fps y la duración se cambian con **− / +** (o la rueda) en la cabecera de la línea de tiempo; cambiar los fps conserva la duración, el recorte y las claves.

## Cómo se usa

| Zona | Qué hace |
|---|---|
| **Riel** | Mover lienzo (V), selección (M), pincel de caracteres (B), borrador (E), pintar color (P), relleno (G), texto (T), cuentagotas (I). Debajo, el tamaño del pincel y la ayuda. |
| **01 — Capas** | Cada fila muestra un ícono, qué hace y su opacidad. Con clic la editas; el ojo la muestra u oculta; la rueda cambia la opacidad. **+** añade una capa de dibujo, de pintura de color o generativa, y la papelera elimina la activa. |
| **02 — Charset** | La rampa de densidad, con un botón por carácter. Con clic eliges el carácter del pincel; los presets cambian el estilo. Sobre el lienzo, mantén `C` para abrir el menú radial: apunta a un carácter y suelta. |
| **Lienzo** | Indica el tipo de editor y tiene el botón **Importar**. La rueda hace zoom hacia el cursor; el botón central mueve el lienzo; `0` restablece el zoom. |
| **03 — Parámetros** | Cambian según la capa activa: columnas, gamma, contraste, saturación, luz, grano, colores del pincel y de la pintura. Aquí está la **tinta del lienzo**: *original* conserva el color de la fuente; *espectro*, *fósforo*, *ámbar* y *papel* la tiñen. |
| **04 — Exportar** | Formatos según el editor y el botón **RENDERIZAR →**. |
| **Línea de tiempo** (video) | Arrastra las asas de la tira para recortar. Con clic en una pista añades una clave en ese cuadro, y con clic derecho la quitas. |

Los documentos se guardan como `.imago`: un JSON versionado (formato 2) que se escribe de forma atómica. Los archivos de la v0.1 se abren como video.

## Atajos de teclado

Pulsa `?`, `Ctrl+/` o `F1` para ver el panel completo. Es la misma tabla que usan los menús, así que todo lo que aparece ahí funciona.

| Generales | | Selección y edición | |
|---|---|---|---|
| `Ctrl+Z` / `Ctrl+Shift+Z` | Deshacer / rehacer | `M` · `Ctrl+A` | Selección · seleccionar todo |
| `Ctrl+N` · `Ctrl+O` | Nuevo · abrir | `Ctrl+C` · `Ctrl+X` · `Ctrl+V` | Copiar · cortar · pegar |
| `Ctrl+S` · `Ctrl+Shift+S` | Guardar · guardar como | `← → ↑ ↓` · `Supr` | Mover · borrar la selección |
| `Ctrl+I` · `Ctrl+E` | Importar · exportar | `B` `E` `P` `G` `T` `I` | Herramientas |
| `Ctrl+,` | Ajustes | `[` · `]` | Tamaño del pincel |
| | | `C` (mantener) | Menú radial de caracteres |
| **Capas** | | **Video** | |
| `Ctrl+Shift+N` · `Ctrl+Shift+P` | Capa de dibujo · de pintura | `Espacio` | Reproducir · pausar |
| `Ctrl+]` · `Ctrl+[` | Subir · bajar capa | `,` · `.` | Cuadro anterior · siguiente |
| `Ctrl+H` · `Ctrl+Supr` | Ocultar · eliminar capa | `Shift+I` · `Shift+O` | Entrada · salida del recorte |

## Estructura

| Crate | Responsabilidad |
|---|---|
| `imago-core` | Conversión imagen → celdas, CLAHE, rampas calibradas, dithering, tintas. |
| `imago-io` | Imágenes, GIF, video con Media Foundation (Windows) y MP4 H.264 nativo (OpenH264 + `mp4`), fuente monoespaciada, PNG/TXT/ANSI y ffmpeg opcional. |
| `imago-gen` | Generador procedural (planeta). |
| `imago-doc` | Documento: imagen o video, capas (incluida la pintura de color), composición, línea de tiempo con recorte, deshacer/rehacer y formato `.imago`. |
| `imago-render` | Renderizador 2D sobre wgpu: atlas de glifos, MSAA 4× y render fuera de pantalla. |
| `imago-ui` | Interfaz de modo inmediato propia, íconos y los 11 temas. |
| `imago-app` | IMAGO Studio (binario `imago-studio`, empaquetado como `IMAGO.exe`). |
| `imago-cli` | Conversión por lotes (`imago-cli.exe`). |

Desarrollo: `cargo test --workspace` · `cargo clippy --workspace --all-targets -- -D warnings`.
Para capturar la interfaz sin abrir ventana:
`cargo run -p imago-app -- --screenshot out/ui.png [--video] [--template] [--new] [--shortcuts] [--tutorial 3] [--settings] [--radial] [--theme nord]`.

## Marca

La identidad (cigarra, tipografía y composiciones) está en [`brand/`](brand/BRAND-GUIDELINES.md). La imagen de la cigarra nunca se recorta, recolorea ni altera.

## Licencias

- Código: MIT.
- Fuentes: JetBrains Mono e Inter, bajo SIL Open Font License (`assets/fonts`).
- Video: IMAGO compila [OpenH264](https://github.com/cisco/openh264) de Cisco desde su código fuente (licencia BSD-2). La licencia de patentes H.264 que Cisco cubre solo aplica a sus binarios oficiales, no a los compilados desde el código. Si distribuyes IMAGO con fines comerciales, revisa tu situación de licencias de H.264.
