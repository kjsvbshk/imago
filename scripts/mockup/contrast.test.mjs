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

test('los 9 temas existentes son copia fiel de theme.rs', () => {
  const rs = readFileSync(root + 'crates/imago-ui/src/theme.rs', 'utf8');
  const re = /t\("([a-z]+)",\s*"[^"]*",\s*"[^"]*",\s*\[([^\]]+)\]\)/g;
  const found = [...rs.matchAll(re)];
  assert.equal(found.length, 9);
  for (const [, id, list] of found) {
    const rsColors = list.split(',').map((s) => '#' + s.trim().slice(2).toUpperCase());
    const t = tokens.themes.find((x) => x.id === id);
    assert.ok(t, id);
    const c = t.colors;
    assert.deepEqual(['bg', 'panel', 'surf', 'line', 'text', 'muted', 'accent', 'ink', 'sel'].map((r) => c[r].toUpperCase()), rsColors, id);
    assert.equal(c.special, c.accent, id);
    assert.equal(c.special_ink, c.ink, id);
  }
});

test('Espécimen y Grabado cumplen el contraste', () => {
  for (const id of ['especimen', 'grabado']) {
    const fails = check(tokens.themes.find((t) => t.id === id)).filter((r) => !r.ok);
    assert.deepEqual(fails, [], id);
  }
});
