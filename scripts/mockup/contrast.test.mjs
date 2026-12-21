import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { ratio, check, PAIRS } from './contrast.mjs';

const root = fileURLToPath(new URL('../../', import.meta.url));
const tokens = JSON.parse(readFileSync(root + 'docs/mockups/imago-0.3/tokens.json', 'utf8'));
const ROLES = ['bg', 'panel', 'surf', 'line', 'text', 'muted', 'accent', 'ink', 'sel', 'special', 'special_ink'];
const IDS = ['imago', 'especimen', 'grabado', 'papel', 'grafito', 'fosforo', 'ambar', 'nord', 'dracula', 'solarized', 'gruvbox'];

test('ratio sigue la fórmula de WCAG', () => {
  assert.ok(Math.abs(ratio('#000000', '#FFFFFF') - 21) < 0.01);
  assert.equal(ratio('#777777', '#777777'), 1);
});

test('PAIRS tiene los 9 pares del diseño más muted/sel (M-5)', () => {
  assert.equal(PAIRS.length, 10);
  assert.ok(PAIRS.some(([f, b]) => f === 'muted' && b === 'sel'));
});

test('los 11 temas, en orden', () => {
  assert.deepEqual(tokens.themes.map((t) => t.id), IDS);
});

test('cada tema tiene los 11 roles en hex', () => {
  for (const t of tokens.themes) {
    assert.deepEqual(Object.keys(t.colors).sort(), [...ROLES].sort(), t.id);
    for (const r of ROLES) assert.match(t.colors[r], /^#[0-9A-F]{6}$/i, `${t.id}.${r}`);
  }
});

test('los 11 temas de theme.rs son copia fiel de tokens.json', () => {
  const rs = readFileSync(root + 'crates/imago-ui/src/theme.rs', 'utf8');
  const re = /t\("([a-z]+)",\s*"[^"]*",\s*"[^"]*",\s*\[([^\]]+)\]\)/g;
  const found = [...rs.matchAll(re)];
  assert.deepEqual(found.map(([, id]) => id), IDS);
  for (const [, id, list] of found) {
    const rsColors = list.split(',').map((s) => s.trim()).filter(Boolean).map((s) => '#' + s.slice(2).toUpperCase());
    const c = tokens.themes.find((x) => x.id === id).colors;
    assert.deepEqual(ROLES.map((r) => c[r].toUpperCase()), rsColors, id);
  }
});

test('en los 9 temas de 0.2 el color especial es el de acento', () => {
  for (const t of tokens.themes.filter((x) => !['especimen', 'grabado'].includes(x.id))) {
    assert.equal(t.colors.special, t.colors.accent, t.id);
    assert.equal(t.colors.special_ink, t.colors.ink, t.id);
  }
});

test('Espécimen y Grabado cumplen el contraste', () => {
  for (const id of ['especimen', 'grabado']) {
    const fails = check(tokens.themes.find((t) => t.id === id)).filter((r) => !r.ok);
    assert.deepEqual(fails, [], id);
  }
});
