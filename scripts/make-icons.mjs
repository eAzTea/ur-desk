// Renders every app icon from the single source apps/desktop/logo.svg.
// Usage: node scripts/make-icons.mjs   (afterwards: npx tauri icon apps/desktop/src-tauri/app-icon.png in apps/desktop)
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { Resvg } from '@resvg/resvg-js';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const svg = readFileSync(resolve(root, 'apps/desktop/logo.svg'), 'utf8');
// iOS applies its own corner mask, so the touch icon must be a full-bleed square.
const square = svg.replace('rx="112"', 'rx="0"');

function render(source, size) {
  return new Resvg(source, { fitTo: { mode: 'width', value: size } }).render().asPng();
}

function write(rel, data) {
  const file = resolve(root, rel);
  mkdirSync(dirname(file), { recursive: true });
  writeFileSync(file, data);
  console.log('wrote', rel);
}

write('apps/mobile/public/icon-192.png', render(svg, 192));
write('apps/mobile/public/icon-512.png', render(svg, 512));
write('apps/mobile/public/apple-touch-icon.png', render(square, 180));
write('apps/desktop/src-tauri/app-icon.png', render(svg, 1024));
