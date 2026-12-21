// Contraste WCAG 2.x de los tokens del mockup 0.3.
// Uso: node scripts/mockup/contrast.mjs  (sale con 1 si falla Espécimen o Grabado)
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const lin = (c) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4);
const lum = (hex) => {
  const n = parseInt(hex.slice(1), 16);
  const [r, g, b] = [n >> 16, (n >> 8) & 255, n & 255].map((v) => lin(v / 255));
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
};

export function ratio(a, b) {
  const [hi, lo] = [lum(a), lum(b)].sort((x, y) => y - x);
  return (hi + 0.05) / (lo + 0.05);
}

/** [primer plano, fondo, mínimo] */
export const PAIRS = [
  ['text', 'bg', 4.5],
  ['text', 'panel', 4.5],
  ['text', 'surf', 4.5],
  ['text', 'sel', 4.5],
  ['muted', 'bg', 4.5],
  ['muted', 'panel', 4.5],
  ['muted', 'sel', 4.5],
  ['ink', 'accent', 4.5],
  ['special_ink', 'special', 4.5],
  ['accent', 'panel', 3.0],
];

export const REQUIRED = ['especimen', 'grabado'];

export function check(theme) {
  return PAIRS.map(([fg, bg, min]) => {
    const r = ratio(theme.colors[fg], theme.colors[bg]);
    return { fg, bg, ratio: Math.round(r * 100) / 100, min, ok: r >= min };
  });
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  const path = fileURLToPath(new URL('../../docs/mockups/imago-0.3/tokens.json', import.meta.url));
  const { themes } = JSON.parse(readFileSync(path, 'utf8'));
  let bad = false;
  for (const t of themes) {
    const req = REQUIRED.includes(t.id);
    console.log(`\n${t.id}${req ? ' (exigido)' : ' (informativo)'}`);
    for (const r of check(t)) {
      const mark = r.ok ? 'ok ' : req ? 'FALLA' : 'aviso';
      console.log(`  ${mark.padEnd(5)} ${(r.fg + '/' + r.bg).padEnd(20)} ${r.ratio.toFixed(2).padStart(5)} (mín ${r.min})`);
      if (!r.ok && req) bad = true;
    }
  }
  process.exit(bad ? 1 : 0);
}
