# IMAGO 0.3 — sistema visual editorial, temas Espécimen y Grabado

Fecha: 2026-12-21 · Aprobado en conversación por el usuario, con ajustes · Sigue a `2026-12-16-imago-v02-design.md`.

## Intención

IMAGO funciona, pero se ve como una aplicación técnica genérica: paneles oscuros uniformes, bordes en todo, botones rectangulares, mono en casi todo el texto y parámetros presentados como formulario. La 0.3 le da una identidad propia de herramienta de arte generativo, tipografía y composición. La dirección es **Scientific Editorial × Creative Software**: edición profesional, diseño editorial suizo y grabado entomológico (la cigarra).

Hay una distinción que el diseño debe respetar: **el tema (colores) y el lenguaje de diseño (estructura, tipografía, espaciado y componentes) son cosas distintas y no se acoplan.** La nueva estética es una sola y la comparten los 11 temas; cada tema solo cambia su identidad cromática.

## Alcance y orden de trabajo

Este documento cubre los pasos 1 a 5. El usuario fijó este orden:

1. Sistema visual: tokens de color, tipografías y espaciados.
2. Mockup HTML completo de la aplicación.
3. Validación visual con el usuario y ajustes. **Puerta:** no se toca Rust hasta que el usuario apruebe el mockup.
4. Implementación del sistema en Rust.
5. Adaptación de los 9 temas existentes, más los dos nuevos.

Fuera de este alcance, cada uno con su propio diseño más adelante:

6. Funciones nuevas: capas que se renombran, bloquean y reordenan; inspector contextual; herramientas nuevas (recorte, mover); command palette; historial; antes y después; paneles redimensionables; atajos configurables.
7. Estudio de ASCII SM LABS (sorrymom.cl/lab, la app de referencia), solo después de aprobar el mockup. Sirve para decidir qué merece incorporarse a IMAGO y cómo, sin perder su identidad. Las ideas candidatas son modos de un clic, scanlines y negrita, y movimiento automático sin claves; ninguna está comprometida todavía.

**Regla del rediseño:** la interfaz nueva funciona con las capacidades actuales. No se añade comportamiento, así no se confunden problemas de diseño con problemas de comportamiento. Si el mockup muestra un control que hoy no existe, se marca como "fase 6" y no se implementa.

## Objetivos

- **Tokens.** Un sistema visual en tokens (color, tipografía, espaciado), definido una sola vez y consumido por los componentes compartidos.
- **Temas nuevos.** **Espécimen** (oscuro) y **Grabado** (claro, papel de grabado antiguo), seleccionables en *Ajustes → Tema* junto a los 9 actuales.
- **Estética transversal.** Se cambian los componentes y estilos compartidos (`imago-ui`) y la composición de cada zona (`imago-app/src/view/`). No se duplica ninguna pantalla ni hay un "modo clásico".
- **Personalidad.**
  - Interfaz oscura, sobria y editorial.
  - Referencias sutiles al grabado entomológico.
  - El lienzo domina la pantalla.
  - Paneles compactos sin tarjetas innecesarias.
  - Controles con jerarquía clara.

## Anti-objetivos

Si aparece alguno de estos, el resultado falla aunque funcione:

- Estética SaaS, dashboard administrativo o "diseño genérico de IA".
- Glassmorphism, o gradientes morados o azules.
- Cada sección convertida en tarjeta, o bordes alrededor de todo.
- Íconos sin etiqueta ni contexto.
- Mayúsculas espaciadas en todos los encabezados.
- Animaciones decorativas.
- Decoración que le quite espacio al lienzo.
- La cigarra como decoración omnipresente.
- Romper la guía de marca: la imagen de la cigarra no se recorta, recolorea ni altera.

## Restricciones

- **Interfaz propia.** La UI es de modo inmediato y propia (`imago-ui`, sobre `wgpu`); no hay egui. Todo se dibuja con `DrawList` (rectángulos, texto, íconos) y `fontdue`.
- **Temas.** Hoy un tema tiene 9 colores (`imago-ui/src/theme.rs`: `bg`, `panel`, `surf`, `line`, `text`, `muted`, `accent`, `ink`, `sel`). Los ajustes guardan el `id` del tema y uno desconocido vuelve a `imago`; eso se conserva.
- **Fuentes.** Están incluidas en el binario con `include_bytes!` (`imago-render/src/fonts.rs`, enum `FontId`). Una fuente nueva debe tener licencia OFL o equivalente y su archivo de licencia en `assets/fonts`.
- **Medidas.** Las medidas de las zonas son constantes en `imago-app/src/view/mod.rs` (`TITLE_H 40`, `RAIL_W 56`, `LEFT_W 240`, `RIGHT_W 300`, `STATUS_H 24`). Pueden cambiar.
- **Pruebas.** Las capturas sin ventana (`--screenshot`, con `--theme` y los demás flags) deben seguir funcionando. Son la forma de comparar la implementación con el mockup.
- **Lienzo.** Lo que el usuario dibuja conserva sus propios colores. El tema solo tiñe la interfaz y la "mesa de trabajo" alrededor del lienzo.

## Enfoques considerados

| Enfoque | Qué implica | Decisión |
|---|---|---|
| **A. Estética nueva para todos los temas, en componentes compartidos** | Tokens nuevos en `Theme` y un módulo de estilo; los componentes de `imago-ui` y las zonas de `view/` se rehacen una vez | **Elegido.** Un solo sistema; los temas son solo color |
| B. Estética nueva seleccionable, conviviendo con la actual | Cada zona se dibuja de dos formas | Descartado: duplica el trabajo y mantiene dos sistemas |
| C. Solo un tema de color nuevo | Barato, pero no resuelve la falta de identidad | Descartado: queda corto frente a la intención |

## Sistema visual (paso 1)

### Color: roles

| Rol | Token | Uso |
|---|---|---|
| Superficie de la app | `bg` | Fondo general, barra superior |
| Paneles | `panel` | Riel, capas, inspector, línea de tiempo |
| Mesa de trabajo | `surf` | Alrededor del lienzo; se diferencia del fondo de la app |
| Líneas | `line` | Separadores, siempre de 1 px y con moderación |
| Texto principal | `text` | Contenido y valores importantes |
| Texto secundario | `muted` | Etiquetas, metadatos, números de sección |
| Acento de selección y navegación | `accent` | Herramienta activa, capa activa, foco, pestaña o menú activo |
| Texto sobre el acento | `ink` | |
| Fondo de selección | `sel` | Fila seleccionada, hover |
| **Especial (nuevo)** | `special` | Acciones primarias y énfasis: su uso principal es **RENDERIZAR →**. Se permite en otro estado importante si hay justificación funcional (por ejemplo, "renderizando" en la barra de estado). Nunca en selección ni navegación |
| **Texto sobre especial (nuevo)** | `special_ink` | |

`Theme` pasa de 9 a 11 colores.

**Temas existentes.** Reciben `special` y `special_ink`. Lo predeterminado es `special = accent` y `special_ink = ink`, así su aspecto no cambia salvo donde el mockup lo justifique.

**Temas nuevos.** El orden en la lista es Imago, Espécimen, Grabado, Papel y luego los demás. El tema por defecto sigue siendo `imago`.

| Token | Espécimen (oscuro) | Grabado (claro) |
|---|---|---|
| `bg` | `#171813` carbón | `#EDE6D6` papel |
| `panel` | `#1C1D17` | `#E5DDCB` |
| `surf` (mesa) | `#121310` | `#F5F0E4` |
| `line` | `#292A23` pizarra | `#CFC5AE` |
| `text` | `#E9E2D2` marfil | `#1E1D18` tinta |
| `muted` | `#A69D83` piedra | `#6E6752` |
| `accent` | `#A4A66B` liquen | `#62652F` liquen oscuro |
| `ink` | `#171813` | `#F5F0E4` |
| `sel` | `#2A2B22` | `#DCD3BC` |
| `special` | `#B5704A` cobre apagado | `#9A5534` |
| `special_ink` | `#171813` | `#F5F0E4` |

Estos valores son la propuesta inicial; el mockup (paso 2) los ajusta.

**Contraste (decisión de diseño, no del usuario).** Pares que se comprueban:

| Par | Mínimo |
|---|---|
| `text` sobre `bg`, `panel`, `surf` y `sel` | 4.5:1 |
| `muted` sobre `bg`, `panel` y `sel` | 4.5:1 |
| `ink` sobre `accent` | 4.5:1 |
| `special_ink` sobre `special` | 4.5:1 |
| `accent` sobre `panel` (indicador de selección) | 3:1 |

`sel` contra `panel` **no** se comprueba: los rellenos de hover y selección son tenues a propósito.

**Alcance de la prueba automática.**
- **Los dos temas nuevos:** la prueba de `theme.rs` exige estos pares.
- **Los 9 temas existentes:** la prueba solo informa (no falla). Sus colores se cambian únicamente si en el paso 5 algo queda ilegible a ojo, porque el usuario ya los usa.

### Tipografía

| Uso | Familia |
|---|---|
| Marca IMAGO | JetBrains Mono, espaciada |
| Títulos de sección y encabezados importantes (títulos de diálogos, nombre de la sección del inspector, tutorial) | **Serif editorial nueva** |
| Menús, etiquetas, botones, nombres de capa, texto corriente | Inter (tipografía principal de la interfaz) |
| Coordenadas, dimensiones, valores numéricos, barra de estado, números de sección (`01`, `02`…) | JetBrains Mono, pequeña |
| Caracteres del arte | Mono configurable (sin cambios en esta fase) |

**La serif no es decorativa:** no va en cada panel ni en las etiquetas, solo en títulos de sección y encabezados importantes. Las mayúsculas espaciadas quedan solo para la marca y, como mucho, los metadatos técnicos.

**Familia serif: Source Serif 4** (OFL), elegida por el usuario el 2026-12-21 en la revisión del mockup. Se añade como `FontId::Serif`, en peso 400. Descargar el archivo de la fuente requiere permiso del usuario.

### Espaciado y forma

- **Retícula base de 4 px.** Pasos: 4, 8, 12, 16, 24, 32. Las medidas de zona y los rellenos salen de esos pasos.
- **Esquinas rectas.** Solo los controles pequeños (deslizador, casilla) pueden llevar un radio de 2 px.
- **Bordes como excepción.** La agrupación sale del espaciado y de los cambios de superficie (`bg`, `panel` o `surf`), no de recuadros.
- **Jerarquía de controles.** Hay tres niveles:
  - acción primaria (`special`, sólida);
  - acción normal (texto con subrayado o un relleno `sel` suave);
  - acción terciaria (solo texto `muted`).
- **Escala de tipo** en px lógicos (a validar en el mockup):

  | Uso | Familia y tamaño |
  |---|---|
  | Título de diálogo | serif 20 |
  | Título de sección | serif 15 |
  | Texto de la interfaz | Inter 12–13 |
  | Etiquetas | Inter 11 |
  | Datos | mono 10–11 |

### Detalles de identidad (sutiles)

- **Etiquetas de espécimen.** Numeración `01 / 02 / 03` en mono `muted` junto a los títulos de sección, y metadatos tipo lámina en la barra de estado y en las esquinas de la mesa de trabajo: dimensiones en columnas × filas, zoom, coordenadas de la celda bajo el cursor.
- **Lienzo como lámina.** Una marca de registro fina (`+` o esquineras de 1 px en `line`) en las esquinas, y la mesa de trabajo en `surf`.
- **La cigarra** se conserva en la barra superior, como en la 0.2.1: la imagen original, sin alterar, en su caja Carbon junto a la palabra IMAGO (decisión del usuario del 2026-12-21). También sigue en la pantalla de carga y en Acerca de. No se usa como fondo ni como marca de agua.

## Estructura de la pantalla (paso 2, para el mockup)

Se conservan las tres zonas (herramientas y capas, lienzo, inspector). Solo cambian la composición y el estilo, nunca las funciones.

```
┌ IMAGO   Archivo Editar Capa Vista Exportar Ayuda      sin-título.imago ●      motor · ⚙ ┐
├────┬──────────────┬──────────────────────────────────────────┬────────────────────────┤
│ ▢  │ 01  Capas    │ +                                     +  │ 01  Parámetros · Dibujo │
│ ▢  │  ▸ Dibujo    │        ┌──────── lienzo ────────┐        │   Columnas      120     │
│ ▢  │    Fondo     │        │                        │        │   Gamma         1.00    │
│ ── │              │        │        (lámina)        │        │   …                     │
│ ▢  │ 02  Charset  │        └────────────────────────┘        │ 02  Exportar            │
│ ▢  │  .:-=+*#%@   │ +                     120×68 · 100 %  +  │   [ RENDERIZAR → ]      │
├────┴──────────────┴──────────────────────────────────────────┴────────────────────────┤
│ IMAGEN · 120×68 · celda 34,12 · listo                                     wgpu · 16 ms │
└───────────────────────────────────────────────────────────────────────────────────────┘
```

- **Barra superior.**
  - Izquierda: la marca IMAGO; los menús van en un segundo nivel visual (Inter, `muted` hasta el hover).
  - Centro: el nombre del documento y un indicador de cambios sin guardar.
  - Derecha: el estado y el acceso a Ajustes.
  - Los indicadores no tienen todos la misma importancia.
- **Riel de herramientas.** Agrupado por función, con separadores por espacio:
  - navegar (mover, selección);
  - dibujar (pincel, borrador, relleno, texto);
  - color (pintar, cuentagotas).

  La herramienta activa se marca con `accent`. El tooltip muestra el nombre y el atajo.
- **Panel izquierdo.** Capas arriba y charset abajo, con títulos serif numerados. Las filas de capa conservan lo que ya hacen (ícono, descripción, opacidad, ojo, **+**, papelera), con menos bordes.
- **Lienzo.**
  - La mesa de trabajo (`surf`) se distingue del fondo de la app.
  - Lleva marcas de registro y metadatos discretos en las esquinas.
  - Zoom y paneo como hoy.
  - No se agregan cuadrícula, reglas ni guías: son fase 6, salvo que ya existan.
- **Panel derecho.** Mismo contenido por capa activa que hoy, presentado como inspector: título serif con la capa, grupos separados por espacio y valores en mono alineados a la derecha. La sección Exportar termina con la acción primaria en `special`.
- **Línea de tiempo (video).** El mismo lenguaje: pistas sobre `panel`, claves en `accent` y cabezal en `text`.
- **Barra de estado.** Mono pequeña `muted`: tipo de documento, dimensiones, celda bajo el cursor, estado (en `special` solo mientras renderiza) y motor y tiempo de cuadro, si ya están disponibles.
- **Diálogos.** Nuevo, Ajustes, Atajos y Tutorial siguen el mismo sistema: título serif, sin tarjeta dentro de tarjeta, y acción primaria en `special`.

## Mockup HTML (pasos 2 y 3)

- **Qué es.** Un solo archivo HTML estático en `docs/mockups/imago-0.3/`. Muestra la ventana completa a 1440×900 en el editor de imagen y en el de video, con contenido realista: arte ASCII de la cigarra generado por IMAGO. El usuario autorizó el 2026-12-21 que la cigarra se convierta a ASCII para el mockup; la imagen original de marca sigue sin alterarse en la pantalla de carga y en Acerca de.
- **Selector de tema.** Permite cambiar entre los 11 temas, para validar que la estructura es la misma y solo cambia el color.
- **Diálogo.** Incluye al menos uno abierto (Ajustes, con la lista de temas).
- **Se publica** como artefacto privado para que el usuario lo revise.
- **Validación.** El usuario lo revisa y se itera hasta su aprobación explícita. Los valores finales de color, tipo y espaciado del mockup pasan a ser la fuente de verdad del paso 4.

## Mockup aprobado (2026-12-21)

El usuario aprobó el mockup en su segunda iteración. Es la fuente de verdad del paso 4:

- `docs/mockups/imago-0.3/tokens.json`: los valores finales.
  - Los 11 temas.
  - La escala tipográfica y el espaciado.
  - `serif`.
  - `document`, los colores del documento de ejemplo, que no son del tema.
- `docs/mockups/imago-0.3/template.html`: la composición.
- `docs/mockups/imago-0.3/capturas/`: la referencia visual a 1440×900.
- Artefacto: https://claude.ai/artifact/NF9MSVY1cGqTdcakoyhsqy

Cambios de valores frente a la propuesta inicial:
- `muted` de Grabado pasa a `#5F5947`, para cumplir `muted` sobre `sel` (par añadido a la lista de contraste).
- La lámina usa los colores del documento y lleva un filete de 1 px en `line`.
- El contenido de cada zona replica la 0.2.1:
  - el inspector por capa;
  - las pistas de la línea de tiempo;
  - las 6 pestañas de Ajustes;
  - el menú Video;
  - la barra de estado;
  - los presets del charset.

## Implementación en Rust (pasos 4 y 5)

- **`imago-ui/theme.rs`.**
  - `Theme` con `special` y `special_ink`.
  - `THEMES` con 11 entradas en el orden indicado.
  - Pruebas: los ids son únicos y hay contraste mínimo en los 11 temas.
- **Tokens de estilo.** Espaciado y escala tipográfica en un módulo de `imago-ui` (por ejemplo `style.rs`). Los números mágicos de `view/` se reemplazan por esos tokens a medida que se tocan las zonas.
- **`imago-render/fonts.rs`.** `FontId::Serif`, con su archivo y su licencia en `assets/fonts`.
- **Componentes de `imago-ui/ui.rs`.**
  - `section` pasa a título serif con número mono.
  - Los botones tienen tres niveles (primario, normal, terciario).
  - El deslizador, el menú, el desplegable y el campo de texto se rediseñan con menos bordes.
  - Las firmas pueden cambiar; las zonas se adaptan.
- **Zonas de `view/`.** Se reescribe su composición según el mockup aprobado, una zona por vez y comparando con capturas `--screenshot`:
  1. barra superior;
  2. riel y panel izquierdo;
  3. inspector;
  4. lienzo y barra de estado;
  5. línea de tiempo;
  6. diálogos.
- **Ajustes.** El selector de tema muestra los 11 con nombre, descripción y una muestra de color.
- **Paso 5.** Se revisa cada uno de los 9 temas existentes con el nuevo sistema (capturas con `--theme`). Se ajustan sus valores, `special` incluido, solo si algún rol queda ilegible o sin jerarquía.

**Revisión durante la implementación (decisión de diseño).** No hay comparación automática por píxeles: el navegador y `fontdue` rasterizan distinto.
- Cada grupo de zonas termina con capturas `--screenshot` (Espécimen, Grabado e Imago), que el usuario revisa antes de seguir con el siguiente grupo. Los grupos son:
  1. barra superior, riel y panel izquierdo;
  2. inspector, lienzo y barra de estado;
  3. línea de tiempo y diálogos;
  4. los 9 temas.
- Se aceptan las diferencias propias del motor de fuentes (suavizado, ajuste de píxel). Las de composición, color o jerarquía se corrigen en la app, no en el mockup.

## Criterios de terminado

- El usuario aprobó el mockup HTML.
- La app con cada uno de los 11 temas coincide con el mockup. Se comprueba con capturas `--screenshot` de los dos editores y del diálogo de Ajustes.
- Las funciones de la 0.2.1 siguen igual:
  - `cargo test --workspace` pasa;
  - `cargo clippy --workspace --all-targets -- -D warnings` queda limpio;
  - el tutorial sigue apuntando a zonas que existen.
- Un archivo de ajustes viejo con un tema actual se abre con ese tema. Uno con un tema desconocido cae en `imago`.
- La guía de marca (`brand/BRAND-GUIDELINES.md`) suma una sección que documenta Espécimen, Grabado y el rol del color especial como extensión de la interfaz. El monocromo sigue siendo la identidad principal de la marca.

## Lo que queda al constructor

- La serif final, entre Source Serif 4 y Newsreader, en el mockup.
- Los valores exactos de color (dentro de los roles y el requisito de contraste), de espaciado y de escala tipográfica, fijados en el mockup.
- La forma de organizar los tokens de estilo en el código.
- Cuántas zonas se rehacen por fase de implementación.
