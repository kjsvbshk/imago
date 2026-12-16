# IMAGO 0.2 — editores de imagen y video, ayuda integrada y medios ligeros

Fecha: 2026-12-16 · Aprobado en conversación por el usuario ("eso es") · Sigue a `2026-12-15-imago-design.md`.

## Intención

La 0.1 funciona, pero el usuario no entiende del todo la interfaz, en especial las capas, y el documento nuevo arranca con un ejemplo. La 0.2 resuelve eso:

- hace la app explicable: tutorial, atajos y capas que dicen qué son;
- separa dos flujos con herramientas propias: imagen y video;
- amplía el color: tinta original y pintura de zonas;
- abre GIF y video sin depender de ffmpeg.

## Objetivos

1. **Tutorial guiado** la primera vez que se abre la app, y repetible desde *Ayuda → Tutorial*. Son de 6 a 8 pasos: cada paso resalta una zona con una tarjeta explicativa y los botones Anterior / Siguiente / Saltar.
2. **Capas comprensibles.** Cada fila muestra:
   - un ícono del tipo de capa;
   - el nombre;
   - una línea que dice qué hace ("Conversión de la imagen a caracteres", "Tu dibujo a mano", "Color pintado sobre el resultado"…).

   Al seleccionar una capa, el panel derecho se titula "Parámetros · <capa>" y muestra solo los controles de esa capa. Solo aparecen las capas que el documento usa. Un botón **+** añade capas: Dibujo, Pintura de color, Generativo · planeta. Las capas añadidas se pueden borrar.
3. **Documento nuevo en blanco.** `Ctrl+N` abre el diálogo *Nuevo* con dos tarjetas, **Imagen** y **Video**, más:
   - proporción: 1:1, 4:5, 6:5, 16:9, 9:16;
   - columnas;
   - casilla "empezar con plantilla generativa" (el planeta).

   El documento nuevo solo tiene Fondo y Dibujo. Al iniciar la app se abre un documento de imagen en blanco.
4. **Editor de imagen y editor de video.** El tipo se fija al crear el documento.
   - **Imagen:**
     - sin línea de tiempo (el lienzo ocupa esa altura);
     - importa imágenes (PNG, JPG, WebP) y, como cuadro fijo, el primer cuadro de un GIF;
     - herramientas de dibujo, pintura de color y selección;
     - ajustes de conversión y encuadre vertical;
     - exporta PNG, TXT y ANSI.
   - **Video:**
     - línea de tiempo con tira de miniaturas del clip;
     - recorte de inicio y fin arrastrando asas en la regla (define la reproducción y la exportación);
     - claves por parámetro y reproducción en bucle;
     - importa GIF y video;
     - exporta MP4, secuencia PNG y el fotograma actual en PNG.
5. **Panel de atajos completo:** `Ctrl+/` o `?`, y *Ayuda → Atajos*. Es un cajón lateral con scroll, agrupado como la referencia del usuario (encabezados en mono, tecla a la izquierda y acción a la derecha). Grupos: General, Archivo, Herramientas, Selección y portapapeles, Capas, Línea de tiempo (solo en video), Vista. Solo lista atajos que funcionan.
6. **Tinta.** Cinco botones: espectro, fósforo, ámbar, papel y **original** (el color de la imagen, antes escondido en el menú *Render*).
7. **Pintar zonas de color.** Herramienta nueva en el riel, *Pintar color* (`P`), con un selector de color: muestras más campo hex.
   - Pinta sobre una capa *Pintura de color*, que se crea sola si no existe. Esa capa recolorea lo que hay debajo y respeta los caracteres: no pinta celdas vacías.
   - Tamaño de pincel con `[` y `]`.
   - Con el **Relleno** sobre una capa de pintura, rellena el área contigua de color parecido del resultado.
8. **Selección y portapapeles** en capas de dibujo, para que los atajos de la referencia tengan sentido:
   - herramienta Selección rectangular (`M`);
   - `Ctrl+C`, `Ctrl+X`, `Ctrl+V`, `Supr`, `Ctrl+A`, flechas para mover y `Esc` para soltar.
9. **README de presentación:** banner con la cigarra, el nombre IMAGO y "The art of transformation", más una captura del editor.
10. **Medios ligeros, sin ffmpeg:**
    - **GIF** decodificado dentro de la app (crate `image`, feature gif);
    - **MP4/MOV en H.264** decodificado dentro de la app (`mp4` + `openh264` compilado desde su código fuente);
    - **export MP4** también dentro de la app, con el codificador de openh264;
    - ffmpeg queda como respaldo para otros formatos (WebM, MKV, AVI, H.265).
    - Límites: 640 px por lado, 360 cuadros.

## No objetivos

- Dibujo a mano distinto en cada cuadro del video: en 0.2 el dibujo se aplica a todos los cuadros.
- Audio.
- Edición no lineal con varios clips.

## Anti-objetivos

- Un tutorial que bloquee: siempre se puede saltar.
- Atajos listados que no hacen nada.
- Romper los `.imago` de la 0.1: se migran al abrir.
- Pantallas que se salgan del estilo del mockup aprobado.

## Enfoques considerados

- **Video sin ffmpeg.**
  - (a) ffmpeg obligatorio, como en la 0.1: el usuario no lo tiene instalado.
  - (b) Decodificador propio en Rust puro: no hay uno maduro para H.264.
  - (c) **Elegido:** openh264 compilado desde su código fuente, con `mp4` para el contenedor. Una prueba desechable codificó, empaquetó y decodificó 10/10 cuadros en este equipo.
  - Costo: más tiempo de compilación, y la licencia de patentes de H.264 no está cubierta al compilar openh264 desde su código fuente (aceptable para uso personal; se anota en el README).
- **Tipo de documento.**
  - Modo conmutado dentro de un mismo documento: confunde, que es justo la queja.
  - **Elegido:** campo `kind` fijo en el documento.
- **Pintura de color.**
  - Pintar directamente el color de las celdas de dibujo: no sirve sobre la conversión ASCII.
  - **Elegido:** capa de máscara de color que recolorea el resultado de abajo.

## Decisiones técnicas

- Formato `.imago` versión 2: `kind` ("image" | "video"), capa `paint`, y en la línea de tiempo el rango `start`/`end`.
  - Los archivos versión 1 se migran: `kind` = video y el rango cubre toda la duración.
  - `load` acepta las versiones 1 y 2.
- El modo de lienzo (Imagen → ASCII / Dibujo / Generativo) desaparece. Lo sustituye una cabecera con el tipo de editor, el botón *Importar…* y la capa activa.
- El tutorial y los atajos se dibujan como superposiciones de la UI propia. `tutorial_done` se guarda en settings.
- Exportar MP4 usa el codificador propio. ffmpeg solo se usa para importar formatos que el decodificador propio no lee.

## Lo que queda al implementador

Iconos exactos, textos del tutorial, paleta de muestras del selector de color, y diseño fino del diálogo Nuevo y del cajón de atajos, siempre dentro del estilo del mockup.
