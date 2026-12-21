# IMAGO 0.3 · Plan A — Sistema visual y mockup HTML

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Definir los tokens del sistema visual (11 temas, tipografía, espaciado) y construir un mockup HTML de IMAGO validado con el usuario. No se toca Rust.

**Architecture:**
- `tokens.json` es la fuente única de color, tipografía y espaciado; un script Node comprueba su contraste.
- Un script de build inserta los tokens y el arte ASCII de la cigarra en una plantilla HTML y produce un solo `index.html` autocontenido.
- El mockup se revisa en Chrome y se publica como artefacto privado.
- **Plan B** (Rust, pasos 4 y 5 del diseño) se escribe solo después de que el usuario apruebe el mockup, con los valores finales de `tokens.json`.

**Tech Stack:**
- Node 24: `node:test`, sin dependencias.
- HTML y CSS con variables.
- `imago.exe` (CLI del repo) para el ASCII.
- Google Fonts solo dentro del mockup.

**Spec:** `docs/superpowers/specs/2026-12-21-imago-sistema-visual-design.md`

## Global Constraints

- **Sin código de la app.** No se modifica nada en `crates/`.
- **Temas:** 11, en este orden de ids: `imago, especimen, grabado, papel, grafito, fosforo, ambar, nord, dracula, solarized, gruvbox`. El tema por defecto es `imago`.
- **Roles por tema:** `bg, panel, surf, line, text, muted, accent, ink, sel, special, special_ink`.
- **Temas existentes:** sus 9 colores se copian literalmente de `crates/imago-ui/src/theme.rs`, con `special = accent` y `special_ink = ink`.
- **Valores iniciales de Espécimen:**

  | Rol | Valor |
  |---|---|
  | `bg` | `#171813` |
  | `panel` | `#1C1D17` |
  | `surf` | `#121310` |
  | `line` | `#292A23` |
  | `text` | `#E9E2D2` |
  | `muted` | `#A69D83` |
  | `accent` | `#A4A66B` |
  | `ink` | `#171813` |
  | `sel` | `#2A2B22` |
  | `special` | `#B5704A` |
  | `special_ink` | `#171813` |

- **Valores iniciales de Grabado:**

  | Rol | Valor |
  |---|---|
  | `bg` | `#EDE6D6` |
  | `panel` | `#E5DDCB` |
  | `surf` | `#F5F0E4` |
  | `line` | `#CFC5AE` |
  | `text` | `#1E1D18` |
  | `muted` | `#6E6752` |
  | `accent` | `#62652F` |
  | `ink` | `#F5F0E4` |
  | `sel` | `#DCD3BC` |
  | `special` | `#9A5534` |
  | `special_ink` | `#F5F0E4` |

- **Contraste exigido** solo a `especimen` y `grabado`. En los otros 9 temas solo se informa.

  | Par | Mínimo |
  |---|---|
  | `text` sobre `bg`, `panel`, `surf` y `sel` | 4.5 |
  | `muted` sobre `bg` y `panel` | 4.5 |
  | `ink` sobre `accent` | 4.5 |
  | `special_ink` sobre `special` | 4.5 |
  | `accent` sobre `panel` | 3.0 |

- **Tipografía:**
  - Inter es la fuente principal de la interfaz.
  - JetBrains Mono va en datos, números de sección, la marca y el arte.
  - La serif (Source Serif 4 o Newsreader, que se elige en el mockup) va solo en títulos de sección y encabezados importantes.
  - Las mayúsculas espaciadas solo van en la marca y en los metadatos.
- **Espaciado:** retícula de 4 px, con pasos 4, 8, 12, 16, 24 y 32.
- **Forma:** esquinas rectas; radio de 2 px solo en el deslizador y la casilla. La agrupación se hace con espacio y superficies, no con recuadros.
- **Escala de tipo inicial:**

  | Uso | Familia y tamaño |
  |---|---|
  | Título de diálogo | serif 20 |
  | Título de sección | serif 15 |
  | Texto de la interfaz | Inter 13 |
  | Etiquetas | Inter 11 |
  | Datos | mono 11 |

- **Lienzo:** 1440×900. Columnas fijas: riel de 56, panel izquierdo de 240, panel derecho de 300. Barra superior de 40 y barra de estado de 24; estas medidas pueden ajustarse en el mockup.
- **Regla del rediseño:** el mockup solo muestra controles que la app 0.2.1 ya tiene. Cualquier otro lleva la marca visible `fase 6`.
- **Anti-objetivos (lista de revisión):**
  - estética SaaS o de dashboard;
  - glassmorphism;
  - gradientes morados o azules;
  - tarjetas por sección;
  - bordes en todo;
  - íconos sin etiqueta ni tooltip;
  - mayúsculas espaciadas en encabezados;
  - animaciones decorativas;
  - la cigarra como decoración.
- **La cigarra:** su imagen original no se altera. El ASCII de la cigarra está autorizado solo para el mockup.

## Review Focus

1. **Un color fijo que no viene de los tokens** hace que el cambio de tema deje partes con el color equivocado. Se espera que todo color salga de `var(--…)`. La prueba está en la Tarea 3: no puede haber hex en la plantilla.
2. **El ASCII de la cigarra desalineado** por la fuente: interlineado, kerning o ligaduras de JetBrains Mono. Se espera una retícula exacta. La prueba está en la Tarea 3: el `<pre>` del arte usa `font-variant-ligatures: none` y `line-height` fijo, y todas las líneas tienen el mismo largo.
3. **Las fuentes de Google no cargan dentro del artefacto publicado,** y todo cae a una fuente del sistema sin que se note. Se espera un aviso visible. La comprobación está en la Tarea 4: `document.fonts.check` y una etiqueta "fuente de respaldo" en la barra de revisión.
4. **La lista de 11 temas en Ajustes desborda el diálogo** a 1440×900. Se espera que entre o que se desplace dentro del diálogo. La comprobación está en la Tarea 4: captura con el diálogo abierto.
5. **Un error al copiar los 9 temas existentes** a `tokens.json` cambia en silencio un tema que el usuario ya usa. La prueba está en la Tarea 1: se compara contra `theme.rs`.

---

### Task 1: Tokens y prueba de contraste

**Files:**
- Create: `docs/mockups/imago-0.3/tokens.json`
- Create: `scripts/mockup/contrast.mjs`
- Test: `scripts/mockup/contrast.test.mjs`

**Interfaces:**
- **Produce `tokens.json`** con esta forma:

  ```json
  {
    "themes": [{ "id": "imago", "name": "Imago", "desc": "Por defecto · monocromo",
                 "colors": { "bg": "#101110", "...": "...", "special_ink": "#101110" } }],
    "type": { "serif_dialog": 20, "serif_section": 15, "ui": 13, "label": 11, "data": 11 },
    "space": [4, 8, 12, 16, 24, 32],
    "serif_candidates": ["Source Serif 4", "Newsreader"]
  }
  ```

  Los nombres y las descripciones de los temas existentes salen de `theme.rs`. Para los nuevos:

  | id | Nombre | Descripción |
  |---|---|---|
  | `especimen` | Espécimen | Oscuro · lámina entomológica |
  | `grabado` | Grabado | Claro · papel de grabado |

- **Produce en `contrast.mjs`:**
  - `ratio(hexA: string, hexB: string): number`, la fórmula de luminancia relativa de WCAG 2.x;
  - `PAIRS: Array<[fg: string, bg: string, min: number]>`, con los 9 pares de Global Constraints;
  - `check(theme): Array<{fg, bg, ratio, min, ok}>`;
  - un CLI `node scripts/mockup/contrast.mjs`, que imprime una tabla por tema y sale con 1 si falla `especimen` o `grabado`.

- [ ] **Step 1: Escribir las pruebas que fallan** en `scripts/mockup/contrast.test.mjs`, con `node:test`:
  - `ratio('#000000','#FFFFFF')` está a menos de 0.01 de `21`, y `ratio('#777777','#777777') === 1`.
  - `tokens.themes.map(t=>t.id)` es exactamente igual a la lista de 11 ids de Global Constraints.
  - Cada tema tiene las 11 claves de color, y cada valor cumple `/^#[0-9A-F]{6}$/i`.
  - **Copia fiel de los temas existentes.** Se lee `crates/imago-ui/src/theme.rs` y se parsea cada línea `t("id", "Name", "desc", [0x…, …])` con una regex. Para los 9 temas, los 9 colores coinciden en orden (`bg, panel, surf, line, text, muted, accent, ink, sel`) con los de `tokens.json`, y además `special === accent` y `special_ink === ink`.
  - Para `especimen` y `grabado`, todos los resultados de `check(theme)` tienen `ok === true`.

- [ ] **Step 2: Comprobar que falla.** Ejecutar `node --test scripts/mockup/`. Se espera un FAIL porque no existen ni el módulo ni `tokens.json`.

- [ ] **Step 3: Implementar.** Crear `contrast.mjs` y `tokens.json` con los valores de Global Constraints.
  - Si un par de Espécimen o Grabado no llega al mínimo, se ajusta solo la luminosidad del color de ese rol, sin cambiar el tono.
  - El ajuste se anota en el mensaje del commit.

- [ ] **Step 4: Comprobar que pasa.**
  - `node --test scripts/mockup/` debe pasar.
  - `node scripts/mockup/contrast.mjs` debe salir con 0 e imprimir la tabla; los fallos de los temas existentes aparecen marcados como "informativo".

- [ ] **Step 5: Commit.**

  ```bash
  git add -- docs/mockups/imago-0.3/tokens.json scripts/mockup/contrast.mjs scripts/mockup/contrast.test.mjs
  git commit -m "mockup 0.3: tokens de 11 temas y prueba de contraste" -- docs/mockups/imago-0.3/tokens.json scripts/mockup/contrast.mjs scripts/mockup/contrast.test.mjs
  ```

---

### Task 2: Arte ASCII de la cigarra

**Files:**
- Create: `docs/mockups/imago-0.3/cicada.txt`
- Create: `docs/mockups/imago-0.3/frames/` (3 archivos `.txt`, para el editor de video)

**Interfaces:**
- **Produce** `cicada.txt`: texto plano de 120 columnas, con líneas de largo uniforme, generado por IMAGO.
- **Produce** `frames/f1.txt`, `frames/f2.txt` y `frames/f3.txt`: variantes para las miniaturas de la línea de tiempo.

- [ ] **Step 1: Generar.**

  ```
  target/release/imago.exe convert brand/assets/cicada-original.webp -o docs/mockups/imago-0.3/cicada.txt --cols 120 --calibrate
  ```

  Si el binario está desactualizado o falla, usar `cargo run --release -p imago-cli -- convert …` con los mismos argumentos.

- [ ] **Step 2: Generar los 3 cuadros** con el mismo comando y `--cols 40`, variando `--gamma` (0.6, 0.8, 1.0), con salida en `frames/f1.txt` a `f3.txt`.

- [ ] **Step 3: Verificar.**
  - Ejecutar `node -e "const l=require('fs').readFileSync('docs/mockups/imago-0.3/cicada.txt','utf8').trimEnd().split(/\r?\n/);console.log(l.length,new Set(l.map(x=>x.length)))"`.
  - Se espera entre 40 y 90 filas y un único largo, `120`.
  - Abrir el archivo y confirmar a ojo que se reconoce la cigarra.
  - Si no se reconoce, se repite el Step 1 probando `--ramp denso` o cambiando `--clahe` entre 1.5 y 3.5. Se queda el que mejor se lea.

- [ ] **Step 4: Commit.**

  ```bash
  git add -- docs/mockups/imago-0.3/cicada.txt docs/mockups/imago-0.3/frames
  git commit -m "mockup 0.3: cigarra en ASCII generada con IMAGO" -- docs/mockups/imago-0.3/cicada.txt docs/mockups/imago-0.3/frames
  ```

---

### Task 3: Plantilla del mockup y build

**Files:**
- Create: `docs/mockups/imago-0.3/template.html`
- Create: `scripts/mockup/build.mjs`
- Create (generado y versionado): `docs/mockups/imago-0.3/index.html`
- Test: `scripts/mockup/build.test.mjs`

**Interfaces:**
- **Consume** `tokens.json` (Tarea 1) y `cicada.txt` y `frames/*.txt` (Tarea 2).
- **Produce** `build(): string` en `build.mjs`, que devuelve el HTML final y además lo escribe en `index.html`. La plantilla tiene estos marcadores:
  - `/*@THEMES*/` se reemplaza por un bloque CSS `[data-theme="id"]{--bg:…;--special-ink:…}` por cada tema.
  - `/*@TYPE*/` se reemplaza por variables `--fs-*` y `--sp-*`.
  - `<!--@CICADA-->` se reemplaza por el texto escapado de `cicada.txt`.
  - `<!--@FRAMES-->` se reemplaza por 3 `<pre>` con los cuadros.
  - `/*@TOKENS_JSON*/` se reemplaza por `const TOKENS = {...}` para el selector de temas.
- **Barra de revisión del mockup.** Va fuera del marco de 1440×900, arriba, y no forma parte del diseño. Tiene:
  - un selector de tema (los 11);
  - un selector de vista: `imagen`, `video` y `ajustes` (el editor de imagen con el diálogo de Ajustes abierto);
  - un selector de serif: `Source Serif 4` y `Newsreader`;
  - una etiqueta de estado de fuentes.

**Contenido obligatorio.** Son las capacidades de la 0.2.1; ningún control extra salvo los marcados `fase 6`:

- **Barra superior**
  - Marca `IMAGO` en mono espaciada.
  - Menús Archivo, Editar, Capa, Vista, Exportar y Ayuda, en Inter `muted`; el hover los pasa a `text`.
  - Al centro, `cigarra.imago`, con un indicador de cambios sin guardar.
  - A la derecha, el estado y un ícono de Ajustes.
- **Riel**
  - 8 herramientas en tres grupos separados por espacio: [mover V, selección M] [pincel B, borrador E, relleno G, texto T] [pintar color P, cuentagotas I].
  - La activa (pincel) se marca en `accent`.
  - Cada herramienta tiene un `title` con su nombre y su atajo.
  - Debajo, el tamaño del pincel (1–9) y la ayuda `?`.
- **Panel izquierdo**
  - `01 Capas`, con título serif y número mono.
  - Filas de capa: Imagen (conversión a caracteres), Dibujo (activa), Pintura de color y Fondo. Cada fila tiene ícono, nombre, la línea "qué hace", la opacidad en mono y el ojo.
  - Un **+** y la papelera.
  - `02 Charset`: la rampa con un carácter seleccionado y un selector de preset (clásico, bloques, binario, denso).
- **Lienzo**
  - La mesa de trabajo en `--surf`.
  - Una lámina centrada con el `<pre>` de la cigarra en JetBrains Mono, `font-variant-ligatures:none` y `line-height` fijo.
  - Marcas de registro `+` en las cuatro esquinas.
  - Metadatos en las esquinas, en mono `muted`: `120×N`, zoom `100 %`, celda `34,12`.
  - El botón **Importar**.
- **Inspector (panel derecho)**
  - `03 Parámetros · Imagen`, con columnas, gamma, contraste, saturación, luz y grano, cada uno con su valor mono a la derecha.
  - `Tinta del lienzo`: original, espectro, fósforo, ámbar y papel.
  - `04 Exportar`: PNG, TXT y ANSI en imagen; MP4, secuencia PNG y cuadro actual en video.
  - **RENDERIZAR →** como acción primaria en `--special` con `--special-ink`.
- **Barra de estado**
  - En mono `muted`: `IMAGEN · 120×N · celda 34,12 · listo`.
  - A la derecha, `wgpu`.
- **Vista video**
  - El mismo layout y la línea de tiempo abajo.
  - Cabecera con fps `30` y duración, cada una con − / +.
  - La tira de miniaturas (los 3 cuadros).
  - Asas de entrada y salida.
  - Pistas por parámetro, con claves en `--accent` y el cabezal en `--text`.
  - Reproducir y pausar.
  - La barra de estado dice `VIDEO`.
- **Vista Ajustes**
  - Diálogo con título serif `Ajustes`.
  - Secciones **Tema**, Interfaz (escala), Exportación (ruta de ffmpeg y px de exportación), Documento (columnas por defecto) y Video (fps y segundos de importación).
  - En Tema, los 11 temas con nombre, descripción y una muestra de 5 colores (`bg, panel, text, accent, special`). El activo se marca en `accent`.
  - La lista se desplaza dentro del diálogo si no entra.
  - La acción primaria `Cerrar` va en `--special`.

- [ ] **Step 1: Escribir las pruebas que fallan** en `scripts/mockup/build.test.mjs`:
  - `build()` devuelve un HTML sin marcadores `@THEMES`, `@TYPE`, `@CICADA`, `@FRAMES` ni `@TOKENS_JSON`.
  - El HTML contiene un bloque `[data-theme="<id>"]` por cada uno de los 11 ids.
  - El HTML contiene la primera línea de `cicada.txt`, escapada.
  - La plantilla, sin contar los marcadores, no contiene ningún literal `#[0-9a-fA-F]{3,8}\b` ni `rgb(` fuera de `/*@…*/`. Es decir, todo color sale de variables.
  - La plantilla contiene `font-variant-ligatures` en la regla del arte.
  - La plantilla no contiene `linear-gradient`, `radial-gradient` ni `backdrop-filter` (anti-objetivos).

- [ ] **Step 2: Comprobar que falla.** Ejecutar `node --test scripts/mockup/`. Se espera un FAIL porque no existen `build.mjs` ni la plantilla.

- [ ] **Step 3: Implementar** `build.mjs` y `template.html` con el contenido obligatorio.
  - Las fuentes se cargan con un `<link>` a Google Fonts: Inter 400/500/600, JetBrains Mono 400/700, Source Serif 4 400/600 y Newsreader 400/600.
  - La serif activa se cambia con una variable `--serif`.
  - Los íconos son SVG en línea con `stroke: currentColor`.

- [ ] **Step 4: Comprobar que pasa.** Ejecutar `node --test scripts/mockup/` y luego `node scripts/mockup/build.mjs`. Las pruebas deben pasar y `index.html` debe quedar generado.

- [ ] **Step 5: Commit.**

  ```bash
  git add -- docs/mockups/imago-0.3/template.html docs/mockups/imago-0.3/index.html scripts/mockup/build.mjs scripts/mockup/build.test.mjs
  git commit -m "mockup 0.3: plantilla, build y las tres vistas" -- docs/mockups/imago-0.3/template.html docs/mockups/imago-0.3/index.html scripts/mockup/build.mjs scripts/mockup/build.test.mjs
  ```

---

### Task 4: Revisión propia en Chrome y publicación

**Files:**
- Modify: `docs/mockups/imago-0.3/template.html` y `index.html` (las correcciones)
- Create: `docs/mockups/imago-0.3/capturas/` (PNG)

- [ ] **Step 1: Abrir y fotografiar.**
  - Abrir `index.html` en Chrome con una ventana de 1440 px de ancho o más.
  - Capturar las tres vistas en `especimen`, `grabado` e `imago`; son 9 capturas en `capturas/<vista>-<tema>.png`.
  - Capturar también la vista `imagen` en los otros 8 temas, a escala reducida.

- [ ] **Step 2: Revisar contra la lista de anti-objetivos y contra el Review Focus.**
  - En consola, `document.fonts.check('15px "Source Serif 4"')` y `document.fonts.check('11px "JetBrains Mono"')` deben dar `true`. Si no, la etiqueta de estado de fuentes debe decir "fuente de respaldo".
  - El `<pre>` de la cigarra se ve como una retícula alineada.
  - El diálogo de Ajustes no se desborda.
  - Ningún tema deja texto ilegible.
  - Lo que falle se corrige en la plantilla, se vuelve a generar el HTML y se repite la captura.

- [ ] **Step 3: Publicar.** Leer `guide` (topics `pages` y `design`) del servidor de artefactos y publicar `index.html` como artefacto privado, titulado "IMAGO 0.3 — mockup".
  - Si la página publicada no puede cargar Google Fonts, se cambia a fuentes en `@font-face` con datos base64, solo en el artefacto. Para eso se descargan los archivos, **pidiendo permiso al usuario** primero.

- [ ] **Step 4: Comprobar que pasa.** Ejecutar `node --test scripts/mockup/`. Las pruebas deben seguir pasando después de las correcciones.

- [ ] **Step 5: Commit.**

  ```bash
  git add -- docs/mockups/imago-0.3
  git commit -m "mockup 0.3: revisión en Chrome, capturas y publicación" -- docs/mockups/imago-0.3
  ```

---

### Task 5: Validación con el usuario (puerta)

- [ ] **Step 1: Presentar.** Mostrar al usuario el enlace del artefacto y las capturas de Espécimen, Grabado e Imago, y preguntar qué cambiaría. Ofrecer la elección de serif con las dos variantes.

- [ ] **Step 2: Iterar.** Cada ronda de cambios pasa por la Tarea 3 (plantilla y build) y la Tarea 4 (capturas y republicación).
  - Si cambian colores, primero se cambia `tokens.json` y se vuelve a ejecutar `node --test scripts/mockup/`.

- [ ] **Step 3: Cerrar con la aprobación explícita del usuario.**
  - Fijar en `tokens.json` la serif elegida (`"serif": "<familia>"`) y los valores finales.
  - Actualizar la sección "Tipografía" del diseño con la familia elegida.
  - Commit:

    ```bash
    git commit -m "mockup 0.3 aprobado: tokens finales" -- docs/mockups/imago-0.3/tokens.json docs/superpowers/specs/2026-12-21-imago-sistema-visual-design.md
    ```

- [ ] **Step 4: Escribir el Plan B** (implementación en Rust y los 9 temas) con la skill writing-plans, tomando `tokens.json` aprobado como fuente de verdad.
