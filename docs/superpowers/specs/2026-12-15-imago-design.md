# IMAGO — diseño del programa

Fecha: 2026-12-15 · Estado: aprobado por el dueño (mockup aprobado + "inicia la creación del programa")

Mockup de referencia (fuente de verdad visual): https://claude.ai/artifact/8jkknbdyX6Ca1JQu5FFGTN
— pantallas "Editor · Imagen → ASCII" y "Ajustes · Apariencia y temas".
Identidad de marca: `brand/` (BRAND-GUIDELINES.md, `assets/cicada-original.webp`, 6 SVG).

## 1. Intención

Una aplicación de escritorio nativa, propia, para **crear, editar y animar arte de caracteres**
(ASCII / Unicode / ANSI) a partir de imágenes, de dibujo a mano y de algoritmos generativos.
Nace de ver arte ASCII hecho con un script de Python (OpenCV: recorte "cover", reducción a
cuadrícula, CLAHE, gamma, rampa de caracteres) y querer ir más allá: un motor propio con
editor, animación y exportación.

El dueño quiere controlar el motor: los algoritmos, el render y la interfaz son código propio.
Las dependencias externas solo se usan para hablar con el sistema operativo y el hardware
(ventanas, GPU), y para formatos de archivo que no aportan nada reimplementar.

Estética: minimalismo editorial suizo + terminal retro + laboratorio generativo. La interfaz
es monocroma por defecto (tema Imago). El color vive en el lienzo.

## 2. Objetivos

1. **Imagen → ASCII** de calidad igual o superior al script de referencia: recorte cover con
   alineación vertical, muestreo por área, CLAHE, gamma, normalización, rampas configurables,
   color por celda, dithering (Floyd–Steinberg como mínimo).
2. **Calibración de glifos**: la densidad de cada carácter se mide rasterizando la fuente real
   (JetBrains Mono por defecto), no a mano.
3. **Editor** con el layout del mockup: barra de título, barra de herramientas, panel de capas +
   charset, lienzo, panel de parámetros + exportación, línea de tiempo y barra de estado.
4. **Capas**: imagen fuente, ASCII (convertida), dibujo a mano, generativa, fondo. Visibilidad
   y opacidad por capa.
5. **Herramientas de edición**: seleccionar, pincel de caracteres, borrador, relleno, texto,
   cuentagotas. Deshacer/rehacer ilimitado por comandos.
6. **Animación**: línea de tiempo de fotogramas (24 fps por defecto, bucle), pistas de
   parámetros con fotogramas clave e interpolación; video de entrada procesado cuadro a cuadro.
7. **Generativo**: al menos el generador "planeta" del mockup (esfera iluminada + anillo +
   grano), con parámetros animables.
8. **Exportación**: PNG, TXT, ANSI (códigos de color de terminal), secuencia PNG y MP4.
9. **Temas de interfaz** (Ajustes → Apariencia): Imago (por defecto), Papel, Grafito, Fósforo,
   Ámbar, Nord, Dracula, Solarized, Gruvbox — con los tokens exactos del mockup
   (bg, panel, surf, line, text, muted, accent, ink, sel). Cambio en vivo, persistido.
10. **Tinta del lienzo** independiente del tema: espectro (degradado multicolor), fósforo,
    ámbar, papel, y "fuente" (color real de la imagen por celda).
11. **Formato de proyecto propio** `.imago`, versionado.

## 3. No-objetivos (por ahora)

- macOS y Linux: la arquitectura no los impide, pero solo se prueba y empaqueta Windows.
- Decodificadores propios de JPEG/PNG/WebP/video.
- Sistema de paneles acoplables (docking) y ventanas múltiples: el layout es fijo, como el mockup.
- Plugins, scripting, colaboración, nube.
- Exportar SVG (queda como opcional futuro).

## 4. Anti-objetivos (fracaso aunque "funcione")

- Usar un runtime web (Electron, Tauri, WebView) o un toolkit de widgets (egui, iced, Slint).
- Que la interfaz se vea "genérica" y no como el mockup: grilla suiza, mono para etiquetas,
  Inter para interfaz, sin sombras ni degradados en la UI (solo en el lienzo).
- Que el algoritmo de conversión dependa de una biblioteca de procesamiento de imágenes
  (OpenCV, imageproc): CLAHE, resample, dithering y color son código propio.
- Una vista previa lenta: cambiar un slider debe verse en el mismo cuadro (objetivo <16 ms a
  160×80 celdas).

## 5. Restricciones

- Windows 11, Rust estable (1.100 instalado). Python 3.13 disponible solo para comparar
  contra el script de referencia.
- ffmpeg **no está instalado**: la exportación/entrada de video lo invoca como programa externo
  y la app debe avisar claramente si falta (y permitir indicar su ruta).
- Fuentes: Inter y JetBrains Mono (licencia OFL) incluidas en `assets/fonts/`.
- La cigarra se usa tal cual (sin recortar, recolorear ni redibujar), según la guía de marca.

## 6. Enfoques considerados

| Enfoque | A favor | En contra |
|---|---|---|
| **A. Rust + winit + wgpu, motores propios (elegido)** | Control total, nativo, rápido; UI dibujada por el propio renderer | Más trabajo inicial en la UI |
| B. Rust + egui para la UI | Editor usable en semanas | Contradice el objetivo de UI propia; look difícil de igualar |
| C. Web (Tauri/Electron) + canvas | Prototipo muy rápido | Anti-objetivo explícito del dueño |

Se eligió **A**, con un recorte de alcance que lo hace viable: UI propia **en modo inmediato**
con layout fijo (sin docking) y un conjunto pequeño de widgets.

## 7. Arquitectura (decidida)

Workspace de Cargo en `imago/`:

| Crate | Responsabilidad | Dependencias externas permitidas |
|---|---|---|
| `imago-core` | Rejilla de celdas, conversión imagen→celdas (cover/crop, resample por área, HSV, CLAHE, gamma, normalización, rampas, dithering), calibración de glifos, tintas | ninguna (solo `std`) |
| `imago-gen` | Generadores procedurales (planeta, ruido), parámetros animables | `imago-core` |
| `imago-doc` | Documento: capas, compuesto de celdas, comandos deshacer/rehacer, línea de tiempo/fotogramas clave, serialización `.imago` | `serde`, `serde_json` |
| `imago-io` | Decodificar imágenes (`image` con features mínimas: png, jpeg, webp), exportar PNG/TXT/ANSI/secuencia, puente a ffmpeg por proceso | `image` |
| `imago-render` | Contexto wgpu, atlas de glifos, lotes de rectángulos + glifos instanciados, render a textura (para exportar PNG idéntico a la vista) | `wgpu`, `fontdue` (rasterizar TTF) |
| `imago-ui` | UI en modo inmediato propia: layout por cajas fijas, widgets (botón, botón-icono, slider, segmentado, desplegable, lista, campo numérico, línea de tiempo, diálogo), temas, entrada de ratón/teclado | `imago-render` |
| `imago-app` (binario) | Bucle de ventana (winit), pantallas Editor y Ajustes, herramientas, conexión de todo | `winit`, `pollster`, `rfd` (diálogo de archivo nativo) |

Reglas:
- `imago-core` no conoce GPU ni ventanas: es probable unitariamente y usable desde una CLI.
- Un binario CLI `imago-cli` (en `imago-app` o crate aparte) convierte imagen→PNG/TXT/ANSI
  desde la primera fase, para validar el motor antes de la UI.
- El render de exportación PNG usa el mismo pipeline que la vista (render a textura), para
  que lo exportado sea idéntico a lo que se ve.
- Rasterizar fuentes con `fontdue` es una decisión del builder aceptada: el "motor tipográfico"
  propio es el atlas, la métrica de celda y la calibración; no se reescribe un parser TrueType.

## 8. Comportamiento clave

- **Conversión**: parámetros = columnas (60–240), filas derivadas por aspecto de celda de la
  fuente, alineación Y, gamma, CLAHE (clip + teselas), saturación, brillo, rampa, dithering,
  invertir. Cambiar cualquiera recalcula la capa ASCII.
- **Pincel de caracteres**: pinta el carácter y color elegidos sobre la capa de dibujo, celda a
  celda; el cuentagotas toma carácter+color del compuesto.
- **Animación**: cada pista anima un parámetro numérico (luz, gamma, semilla…); interpolación
  lineal y suave. Reproducir/pausa, ir a fotograma, bucle.
- **Temas**: los tokens viven en una tabla; cambiar de tema solo cambia la paleta de la UI.
- **Persistencia**: ajustes de la app en `%APPDATA%\imago\settings.json`; proyectos `.imago`
  (JSON versionado; la imagen fuente se referencia por ruta y se guarda copia opcional).

## 8b. Referencias en el repositorio

- `docs/reference/mockup/editor.dc.html` y `ajustes.dc.html`: código del mockup aprobado.
  Los **tokens de los 9 temas** están en el arreglo `THEMES` (bg, panel, surf, line, text,
  muted, accent, ink, sel) y las **medidas del layout** en los estilos: barra de título 40 px,
  barra de herramientas 56 px, panel izquierdo 240 px, panel derecho 300 px, línea de tiempo
  176 px (cabecera 36 + pistas de 46), barra de estado 24 px, diálogo de Ajustes 900×640.
  Las tintas del lienzo y el generador "planeta" (función `gen`) también están ahí.
- `docs/reference/load_grid.py`: script de referencia. Sus valores son los **parámetros por
  defecto** del motor: rampa `" .:-=+*xoa0#%@"`, saturación ×1.25, CLAHE de color 2.0 / 8×8,
  brillo V×1.3+25, CLAHE de luminancia 2.5 / 8×8, gamma 0.8, Y_ALIGN 0.3.
  Prueba de paridad de la fase 1: con la misma imagen, los índices de carácter del motor
  coinciden con los del script en ≥95 % de las celdas (diferencias por redondeo de CLAHE/resample).
  Las imágenes de prueba se generan en los tests (degradados, círculo) y se agrega una foto
  libre de derechos en `tests/fixtures/`.

## 8c. Decisiones del builder (tomadas al revisar el diseño)

- **Capas y tiempo**: la capa de dibujo a mano es **una sola para toda la línea de tiempo**
  (no hay animación cuadro a cuadro dibujada en esta versión). La capa ASCII **se reconvierte
  en cada fotograma** a partir de sus parámetros animados (o del cuadro de video). El formato
  `.imago` es versionado, así que la animación cuadro a cuadro puede agregarse después.
- **Alcance del plan**: la fase 1 se planifica al detalle; las fases 2–7 quedan como esquema y
  se planifican en detalle al terminar la anterior.
- **Uso de la marca**: barra de título (miniatura de la cigarra + "IMAGO"), bloque "acerca de"
  en Ajustes (como el mockup) y pantalla de carga con la composición vertical (04). Todo se
  compone de forma nativa: se decodifica el WEBP original y el texto lo dibuja el propio
  renderer. No se agrega un renderer de SVG. Icono del .exe: la cigarra completa, sin recortar,
  centrada sobre un cuadrado carbón `#101110`.

## 9. Lo que queda al criterio del builder

- Estructura interna de módulos de cada crate, nombres de tipos.
- Detalles del algoritmo CLAHE (interpolación bilineal entre teselas, como OpenCV).
- Atajos de teclado (convenciones habituales: V, B, E, G, T, I; Ctrl+Z/Ctrl+Shift+Z; Espacio = play).
- Formato exacto del JSON `.imago` mientras sea versionado.
- Iconografía (trazos simples como en el mockup).

## 10. Orden de construcción

1. Núcleo + CLI (conversión de calidad, calibración de glifos, export PNG/TXT/ANSI por software).
2. Renderer wgpu + ventana que muestra una conversión con zoom y desplazamiento.
3. UI propia: layout del mockup, widgets, temas, panel de parámetros conectado al núcleo.
4. Documento: capas, herramientas de dibujo, deshacer/rehacer, guardar/abrir `.imago`.
5. Animación: línea de tiempo, fotogramas clave, generador planeta, video de entrada.
6. Exportación de video (ffmpeg) y secuencias; Ajustes completos.
7. Pulido y empaquetado Windows (instalador).

Cada fase termina con algo que se puede ejecutar y ver.
