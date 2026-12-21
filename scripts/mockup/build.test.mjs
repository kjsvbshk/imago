import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { build } from './build.mjs';

const dir = fileURLToPath(new URL('../../docs/mockups/imago-0.3/', import.meta.url));
const tokens = JSON.parse(readFileSync(dir + 'tokens.json', 'utf8'));
const tpl = readFileSync(dir + 'template.html', 'utf8');
const html = build();
const esc = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');

test('no quedan marcadores', () => {
  for (const m of ['@THEMES', '@TYPE', '@CICADA', '@FRAMES', '@TOKENS_JSON']) assert.ok(!html.includes(m), m);
});

test('un bloque CSS por tema', () => {
  for (const t of tokens.themes) assert.ok(html.includes(`[data-theme="${t.id}"]`), t.id);
});

test('incluye la cigarra escapada', () => {
  const first = readFileSync(dir + 'cicada.txt', 'utf8').split(/\r?\n/)[0];
  assert.ok(html.includes(esc(first)));
});

test('la plantilla no tiene colores fijos: todo sale de variables', () => {
  const body = tpl.replace(/\/\*@[A-Z_]+\*\//g, '');
  assert.deepEqual(body.match(/#[0-9a-fA-F]{3,8}\b|rgba?\(/g) ?? [], []);
});

test('el arte desactiva las ligaduras', () => {
  assert.match(tpl, /font-variant-ligatures:\s*none/);
});

test('sin gradientes ni vidrio (anti-objetivos)', () => {
  assert.doesNotMatch(tpl, /linear-gradient|radial-gradient|backdrop-filter/);
});
