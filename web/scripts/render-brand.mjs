#!/usr/bin/env node
// Rasterizes the official brand SVGs with resvg (no approximate drawing).
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { Resvg } from '@resvg/resvg-js';

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, '../..');
const read = (name) => readFileSync(resolve(root, 'brand', name));

function render(svg, size, destination) {
  const png = new Resvg(svg, { fitTo: { mode: 'width', value: size } }).render().asPng();
  mkdirSync(dirname(destination), { recursive: true });
  writeFileSync(destination, png);
  console.log(`${destination} (${size}px)`);
}

const app = read('icon-app.svg');
const maskable = read('icon-maskable.svg');
for (const size of [192, 512]) {
  render(app, size, resolve(root, 'web', 'public', `icon-${size}.png`));
}
render(app, 180, resolve(root, 'web', 'public', 'apple-touch-icon.png'));
render(maskable, 512, resolve(root, 'web', 'public', 'icon-maskable-512.png'));
render(app, 1024, resolve(root, 'ios', 'App', 'Resources', 'Assets.xcassets', 'AppIcon.appiconset', 'AppIcon-1024.png'));
