# IMAGO — Brand Identity Exploration 001

## Locked direction
- Brand: IMAGO
- Master symbol: the exact original cicada image supplied by the user.
- Treatment: preserve the source image unchanged.
- Tagline: THE ART OF TRANSFORMATION.
- Style: industrial editorial / entomological / analog monochrome.

## Important image-integrity rule
The supplied cicada artwork is embedded as-is. It is not redrawn, traced, vectorized, recolored, filtered, distorted, or cropped. SVG logo compositions embed the original WEBP image and change only the surrounding layout and typography.

## Six logo compositions
1. Primary specimen — master lockup on carbon.
2. Editorial plate — warm-paper scientific plate.
3. Industrial label — framed specimen label.
4. Vertical signature — centered launch-screen composition.
5. Horizontal signature — side-by-side emblem and wordmark.
6. Digital workshop header — wide header composition.

## Palette
- Carbon: #101110
- Warm white: #F5F4ED
- Industrial grey: #4A4A4A
- Ash: #B8B8AE

No accent color is required in the primary identity. Monochrome remains the core system.

## Typography
Use a monospaced display family such as IBM Plex Mono or JetBrains Mono. These are recommendations; the logo SVGs use a generic monospace fallback so they remain portable.

## Interfaz 0.3

The app interface follows the 0.3 visual system (spec: `docs/superpowers/specs/2026-12-21-imago-sistema-visual-design.md`, tokens: `docs/mockups/imago-0.3/tokens.json`). Monochrome (theme **Imago**) remains the primary identity and the default theme. The canvas always keeps the document's own colors; themes only change the interface.

Two themes were added in 0.3:

| Role | Espécimen (dark) | Grabado (light) |
|---|---|---|
| bg | #171813 | #EDE6D6 |
| panel | #1C1D17 | #E5DDCB |
| surf | #121310 | #F5F0E4 |
| line | #292A23 | #CFC5AE |
| text | #E9E2D2 | #1E1D18 |
| muted | #A69D83 | #5F5947 |
| accent | #A4A66B | #62652F |
| ink | #171813 | #F5F0E4 |
| sel | #2A2B22 | #DCD3BC |
| special | #B5704A | #9A5534 |
| special_ink | #171813 | #F5F0E4 |

- **accent** (lichen in Espécimen) marks selection and navigation only: active tool, layer, tab, preset, ink, timeline keys.
- **special** (copper in Espécimen) marks primary actions only: RENDERIZAR → and Cerrar. In the nine 0.2 themes special equals accent.
- **Source Serif 4** (OFL) is used only for section and dialog titles. Inter stays the interface font; JetBrains Mono carries data, section numbers and the wordmark.
- The cicada keeps its place in the title bar, unaltered, inside its Carbon box.

## Tagline
THE ART OF TRANSFORMATION.

## Usage rules
- Preserve the full image aspect ratio.
- Do not crop the cicada or remove the original scanline texture.
- Keep the artwork visually dominant; the wordmark is secondary.
- Use the dark composition as the default desktop identity.
- Use the warm-white plate for editorial and print-like applications.
- Any additional scanline effects belong outside the source artwork.

## Deliverables
- Six editable SVG composition files (original WEBP embedded).
- Original cicada WEBP asset.
- Responsive interactive HTML identity showcase.
- This brand guideline document.

## Scope note
The SVG files are vector compositions containing the exact original raster artwork. The cicada itself is not a vector path, intentionally, to preserve the image exactly as requested.
