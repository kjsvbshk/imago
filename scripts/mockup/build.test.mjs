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

// ---- Fidelidad con IMAGO 0.2.1 (revisión final) ----

test('I-1: el inspector de la capa ASCII tiene sus parámetros reales', () => {
  for (const s of ['Contraste local · CLAHE', 'Dithering', 'Floyd–Steinberg', 'Fuente al exportar']) assert.ok(tpl.includes(s), s);
  assert.doesNotMatch(tpl, /\['(Luz|Grano)'/);
});

test('I-2: las pistas de la línea de tiempo son Gamma, Contraste y Saturación', () => {
  const lanes = [...tpl.matchAll(/<div class="lane-name">([^<]+)</g)].map((m) => m[1]);
  assert.deepEqual(lanes, ['Cuadros', 'Gamma', 'Contraste', 'Saturación']);
});

test('I-3: la lámina usa los colores del documento, no los del tema', () => {
  assert.ok(tokens.document && tokens.document.bg === '#101110', 'tokens.document.bg = Carbon');
  assert.match(html, /:root\{[^}]*--doc-bg:#101110/);
  assert.match(tpl, /\.plate\{[^}]*background:var\(--doc-bg\)/);
  assert.match(tpl, /\.plate pre\{[^}]*color:var\(--doc-ink\)/);
});

test('I-3: el documento de ejemplo tiene pintura de varios colores', () => {
  const n = new Set([...html.matchAll(/class="p(\d)"/g)].map((m) => m[1]));
  assert.ok(n.size >= 3, `colores de pintura: ${n.size}`);
});

test('I-4: Ajustes muestra las 6 pestañas de la app', () => {
  for (const s of ['Apariencia', 'Lienzo', 'Video', 'Atajos de teclado', 'Rendimiento · GPU', 'Exportación']) assert.ok(tpl.includes(`<span${s === 'Apariencia' ? ' class="on"' : ''}>${s}</span>`), s);
  for (const s of ['Fuente de interfaz', 'Fuente artística', 'El lienzo conserva sus propios colores.']) assert.ok(tpl.includes(s), s);
});

test('M-2: capas con los nombres y descripciones de la app', () => {
  for (const s of ["'Imagen fuente'", "'ASCII'", "'Dibujo a mano'", "'Fondo'", "'Fuente convertida a ASCII'", "'Imagen o video original'"]) assert.ok(tpl.includes(s), s);
});

test('M-3: el menú Video solo aparece en el editor de video', () => {
  assert.match(tpl, /'Video'/);
  assert.doesNotMatch(tpl, /<span>Vista<\/span><span>Exportar<\/span>/);
});

test('M-4: la barra de estado conserva render, glifos, tema y versión', () => {
  for (const s of ['render ', ' glifos', 'tema: ', 'IMAGO 0.2.1 · Rust']) assert.ok(tpl.includes(s), s);
});

test('M-8: los 4 presets del charset son botones', () => {
  for (const s of ['clásico', 'bloques', 'binario', 'denso']) assert.match(tpl, new RegExp(`<button[^>]*>${s}</button>`), s);
});

test('M-6: todas las líneas del arte tienen el mismo largo', () => {
  const lines = readFileSync(dir + 'cicada.txt', 'utf8').replace(/\r\n/g, '\n').trimEnd().split('\n');
  assert.deepEqual([...new Set(lines.map((l) => [...l].length))], [140]);
  assert.equal(lines.length, 27);
});

test('serif fijada: Source Serif 4', () => {
  assert.equal(tokens.serif, 'Source Serif 4');
  assert.ok(!tpl.includes('id="serif"'));
});

test('la cigarra original va en la barra superior, sin alterar', () => {
  const b64 = readFileSync(fileURLToPath(new URL('../../brand/assets/cicada-original.webp', import.meta.url))).toString('base64');
  assert.ok(html.includes(`src="data:image/webp;base64,${b64}"`));
  assert.match(tpl, /\.logo img\{[^}]*object-fit:contain/);
});
