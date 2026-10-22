// Generates the app icon rasters (no dependencies): a station price totem —
// navy pylon, amber LPG tab, and a payback track of lit cells.
// Run: node scripts/make-icons.mjs
import { writeFileSync } from 'node:fs';
import { deflateSync } from 'node:zlib';

const NAVY = [0x0e, 0x17, 0x26, 255];
const PANEL = [0x16, 0x23, 0x3a, 255];
const SEAM = [0x23, 0x32, 0x4c, 255];
const AMBER = [0xf5, 0xb7, 0x00, 255];
const WHITE = [0xf4, 0xf6, 0xf8, 255];
const CLEAR = [0, 0, 0, 0];

function canvas(size, bg) {
  const px = new Uint8Array(size * size * 4);
  for (let i = 0; i < size * size; i++) px.set(bg, i * 4);
  return { size, px };
}

// Rounded rectangle with 4x4 supersampled edges.
function rect(cv, x, y, w, h, r, color) {
  const { size, px } = cv;
  for (let j = Math.max(0, Math.floor(y)); j < Math.min(size, Math.ceil(y + h)); j++) {
    for (let i = Math.max(0, Math.floor(x)); i < Math.min(size, Math.ceil(x + w)); i++) {
      let hit = 0;
      for (let sy = 0; sy < 4; sy++) {
        for (let sx = 0; sx < 4; sx++) {
          const fx = i + (sx + 0.5) / 4;
          const fy = j + (sy + 0.5) / 4;
          if (fx < x || fy < y || fx > x + w || fy > y + h) continue;
          const cx = Math.min(Math.max(fx, x + r), x + w - r);
          const cy = Math.min(Math.max(fy, y + r), y + h - r);
          if ((fx - cx) ** 2 + (fy - cy) ** 2 <= r * r) hit++;
        }
      }
      if (!hit) continue;
      const a = (hit / 16) * (color[3] / 255);
      const o = (j * size + i) * 4;
      const da = px[o + 3] / 255;
      const outA = a + da * (1 - a);
      for (let k = 0; k < 3; k++) px[o + k] = Math.round((color[k] * a + px[o + k] * da * (1 - a)) / (outA || 1));
      px[o + 3] = Math.round(outA * 255);
    }
  }
}

function crc32(buf) {
  let c;
  const table = crc32.t || (crc32.t = Array.from({ length: 256 }, (_, n) => {
    c = n;
    for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    return c >>> 0;
  }));
  let crc = 0xffffffff;
  for (const b of buf) crc = table[(crc ^ b) & 0xff] ^ (crc >>> 8);
  return (crc ^ 0xffffffff) >>> 0;
}

function png(cv) {
  const { size, px } = cv;
  const raw = Buffer.alloc((size * 4 + 1) * size);
  for (let y = 0; y < size; y++) {
    raw[y * (size * 4 + 1)] = 0;
    Buffer.from(px.buffer, y * size * 4, size * 4).copy(raw, y * (size * 4 + 1) + 1);
  }
  const chunk = (type, data) => {
    const len = Buffer.alloc(4);
    len.writeUInt32BE(data.length);
    const td = Buffer.concat([Buffer.from(type), data]);
    const crc = Buffer.alloc(4);
    crc.writeUInt32BE(crc32(td));
    return Buffer.concat([len, td, crc]);
  };
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(size, 0);
  ihdr.writeUInt32BE(size, 4);
  ihdr[8] = 8;
  ihdr[9] = 6;
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk('IHDR', ihdr), chunk('IDAT', deflateSync(raw, { level: 9 })), chunk('IEND', Buffer.alloc(0))]);
}

/** The totem mark inside a box of `s` px at (ox, oy). */
function totem(cv, ox, oy, s, { mono = false } = {}) {
  const ink = (c) => (mono ? WHITE : c);
  const u = s / 100;
  // LPG tab
  rect(cv, ox + 22 * u, oy + 16 * u, 30 * u, 13 * u, 2.5 * u, ink(AMBER));
  // price panel line ("figures")
  rect(cv, ox + 22 * u, oy + 36 * u, 56 * u, 8 * u, 2 * u, ink(WHITE));
  rect(cv, ox + 22 * u, oy + 49 * u, 38 * u, 8 * u, 2 * u, mono ? [255, 255, 255, 150] : SEAM);
  // payback track: 7 cells, 4 lit
  const cells = 7;
  const gap = 2.4 * u;
  const cw = (56 * u - gap * (cells - 1)) / cells;
  for (let i = 0; i < cells; i++) {
    const lit = i < 4;
    const h = (i + 1) % 7 === 0 ? 20 * u : 17 * u;
    rect(cv, ox + 22 * u + i * (cw + gap), oy + 84 * u - h, cw, h, 1.5 * u, lit ? ink(AMBER) : mono ? [255, 255, 255, 90] : SEAM);
  }
}

// Full icon (iOS / legacy): navy pylon panel on navy.
{
  const cv = canvas(1024, NAVY);
  rect(cv, 160, 160, 704, 704, 64, PANEL);
  totem(cv, 160, 160, 704);
  writeFileSync('assets/images/icon.png', png(cv));
}
// Android adaptive foreground (safe zone ~66%), transparent.
{
  const cv = canvas(1024, CLEAR);
  rect(cv, 232, 232, 560, 560, 48, PANEL);
  totem(cv, 232, 232, 560);
  writeFileSync('assets/images/android-icon-foreground.png', png(cv));
}
{
  const cv = canvas(1024, NAVY);
  writeFileSync('assets/images/android-icon-background.png', png(cv));
}
{
  const cv = canvas(1024, CLEAR);
  totem(cv, 232, 232, 560, { mono: true });
  writeFileSync('assets/images/android-icon-monochrome.png', png(cv));
}
// Splash mark and favicon.
{
  const cv = canvas(512, CLEAR);
  rect(cv, 0, 0, 512, 512, 56, NAVY);
  rect(cv, 32, 32, 448, 448, 40, PANEL);
  totem(cv, 32, 32, 448);
  writeFileSync('assets/images/splash-icon.png', png(cv));
}
{
  const cv = canvas(48, NAVY);
  totem(cv, 0, 0, 48);
  writeFileSync('assets/images/favicon.png', png(cv));
}
console.log('icons written');
