// Desenha o ícone do app e o da barra de menus. Desenho próprio, em SVG.
import { execFileSync } from 'node:child_process';
import { mkdtempSync, copyFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import sharp from 'sharp';

const DESTINO = new URL('../src-tauri/icons/', import.meta.url).pathname;
const BARBATANA = 'M17 68 C31 60 37 33 63 17 C57 35 62 55 77 68 Z';

const bandeja = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100">
  <path d="${BARBATANA}" fill="#000"/>
  <path d="M8 82 q10.5 -9 21 0 t21 0 t21 0 t21 0" fill="none" stroke="#000" stroke-width="8" stroke-linecap="round"/>
</svg>`;

const app = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024">
  <defs>
    <linearGradient id="mar" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#2f8fc0"/><stop offset=".45" stop-color="#0b4a78"/><stop offset="1" stop-color="#03101f"/>
    </linearGradient>
    <clipPath id="borda"><rect x="100" y="100" width="824" height="824" rx="186"/></clipPath>
  </defs>
  <g clip-path="url(#borda)">
    <rect width="1024" height="1024" fill="#000"/>
    <path d="M100 640 q103 -62 206 0 t206 0 t206 0 t206 0 V924 H100 Z" fill="url(#mar)"/>
    <path transform="translate(172 128) scale(7.2)" d="${BARBATANA}" fill="#dcecf5"/>
    <path d="M100 640 q103 -62 206 0 t206 0 t206 0 t206 0 V924 H100 Z" fill="url(#mar)" opacity=".94"/>
    <path d="M100 640 q103 -62 206 0 t206 0 t206 0 t206 0" fill="none" stroke="#bfe6f7" stroke-width="10"/>
  </g>
</svg>`;

const LADO_BANDEJA = 44;
await sharp(Buffer.from(bandeja), { density: 300 }).resize(LADO_BANDEJA).png().toFile(join(DESTINO, 'bandeja.png'));

const pasta = mkdtempSync(join(tmpdir(), 'shark-icones-'));
const fonte = join(pasta, 'app.png');
await sharp(Buffer.from(app)).resize(1024).png().toFile(fonte);
execFileSync('npx', ['tauri', 'icon', fonte, '-o', pasta], { stdio: 'inherit' });
for (const nome of ['icon.icns', 'icon.ico', '128x128.png', '32x32.png']) copyFileSync(join(pasta, nome), join(DESTINO, nome));
copyFileSync(fonte, join(DESTINO, 'icone.png'));
rmSync(pasta, { recursive: true });
