// Genera docs/mockups/imago-0.3/index.html a partir de template.html, tokens.json y el arte ASCII.
// Uso: node scripts/mockup/build.mjs
import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const dir = fileURLToPath(new URL('../../docs/mockups/imago-0.3/', import.meta.url));
const read = (f) => readFileSync(dir + f, 'utf8');
const esc = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
const art = (f) => esc(read(f).replace(/\r\n/g, '\n').trimEnd());

/** Envuelve en <span class="pN"> los tramos de cada región pintada (capa «Pintura de color»). */
function paint(text, regions) {
  return text.replace(/\r\n/g, '\n').trimEnd().split('\n').map((line, r) => {
    const chars = [...line];
    const owner = chars.map((_, c) => regions.find((g) => r >= g.rows[0] && r <= g.rows[1] && c >= g.cols[0] && c <= g.cols[1])?.paint ?? 0);
    let out = '', i = 0;
    while (i < chars.length) {
      let j = i;
      while (j < chars.length && owner[j] === owner[i]) j++;
      const seg = esc(chars.slice(i, j).join(''));
      out += owner[i] ? `<span class="p${owner[i]}">${seg}</span>` : seg;
      i = j;
    }
    return out;
  }).join('\n');
}

export function build() {
  const tokens = JSON.parse(read('tokens.json'));
  const themes = tokens.themes
    .map((t) => `[data-theme="${t.id}"]{${Object.entries(t.colors).map(([k, v]) => `--${k.replace('_', '-')}:${v}`).join(';')}}`)
    .join('\n');
  const ty = tokens.type;
  const type = `:root{--fs-dialog:${ty.serif_dialog}px;--fs-section:${ty.serif_section}px;--fs-ui:${ty.ui}px;--fs-label:${ty.label}px;--fs-data:${ty.data}px;${tokens.space
    .map((s, i) => `--sp-${i + 1}:${s}px`)
    .join(';')}}`;
  const doc = tokens.document;
  const docVars = `:root{--doc-bg:${doc.bg};--doc-ink:${doc.ink};${doc.paint.map((c, i) => `--doc-paint-${i + 1}:${c}`).join(';')}}`;
  const frames = [1, 2, 3].map((i) => `<pre class="frame">${art(`frames/f${i}.txt`)}</pre>`).join('');
  const html = read('template.html')
    .replace('/*@THEMES*/', themes)
    .replace('/*@TYPE*/', type)
    .replace('/*@DOC*/', docVars)
    .replace('<!--@CICADA-->', paint(read('cicada.txt'), doc.regions))
    .replace('<!--@FRAMES-->', frames)
    .replace('<!--@LOGO-->', `<img alt="IMAGO" src="data:image/webp;base64,${readFileSync(new URL('../../brand/assets/cicada-original.webp', import.meta.url)).toString('base64')}">`)
    .replace('/*@TOKENS_JSON*/', `const TOKENS = ${JSON.stringify(tokens)};`);
  writeFileSync(dir + 'index.html', html);
  return html;
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  build();
  console.log('index.html generado');
}
