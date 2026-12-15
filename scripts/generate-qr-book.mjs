#!/usr/bin/env node
/**
 * SPDX-License-Identifier: LGPL-3.0-or-later
 * QRED-002 Offline QR Book Generator (Print-Ready HTML/PDF + RFC-6962 Merkle Root)
 * Author: Alex Patrut (https://patrut.com)
 *
 * Usage:
 *   node scripts/generate-qr-book.mjs <input.md> [output-book.html] [--title="My QR Book"] [--cols=3]
 *
 * Splits any Markdown book (Wikipedia Vital Articles, King James Bible, handbooks) by `# Chapter Title`,
 * encodes each chapter into a real scannable QRED-002 QR link (auto-splitting oversized chapters into
 * Multi-QR parts), computes the book's RFC-6962 SHA-256 Merkle Root, and writes a print-ready HTML book.
 */
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import {
  DOC_TYPES,
  encodeQredLink,
  qrToSvg,
  splitIntoMultiQr,
  computeMerkleRoot,
} from '../packages/js/dist/qred.min.js';

const args = process.argv.slice(2);
const positional = args.filter((a) => !a.startsWith('--'));
const flags = Object.fromEntries(
  args
    .filter((a) => a.startsWith('--'))
    .map((a) => {
      const [k, ...rest] = a.slice(2).split('=');
      return [k, rest.join('=') || 'true'];
    })
);

if (positional.length < 1) {
  console.error('Usage: node scripts/generate-qr-book.mjs <input.md> [output-book.html] [--title="..."] [--cols=3]');
  process.exit(1);
}

const inputPath = path.resolve(positional[0]);
const outputPath = path.resolve(positional[1] || inputPath.replace(/\.[^.]+$/, '') + '.qred-book.html');
const bookTitle = flags.title || path.basename(inputPath, path.extname(inputPath));
const cols = Math.min(4, Math.max(2, Number(flags.cols || 3)));
const ecc = (flags.ecc || 'L').toUpperCase();

const raw = fs.readFileSync(inputPath, 'utf8');
const chapters = [];
let curTitle = null;
let buf = [];
const flush = () => {
  const body = buf.join('\n').trim();
  if (!body) return;
  chapters.push({
    title: curTitle || `Chapter ${chapters.length + 1}`,
    md: curTitle ? `# ${curTitle}\n${body}` : body,
  });
};
for (const line of raw.split('\n')) {
  if (line.startsWith('# ')) {
    flush();
    curTitle = line.slice(2).trim();
    buf = [];
  } else {
    buf.push(line);
  }
}
flush();

const esc = (s) =>
  String(s ?? '')
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;');

const cards = [];
const hashes = [];
let totalRaw = 0;
let totalBin = 0;
let totalQrCount = 0;

for (let i = 0; i < chapters.length; i++) {
  const ch = chapters[i];
  const res = await encodeQredLink({
    docType: DOC_TYPES.MARKDOWN,
    content: ch.md,
    baseUrl: 'HTTPS://QRED.DEV/',
    urlMode: 'fragment',
    ecc,
    generateQr: true,
  });
  totalRaw += res.metrics.rawBytes;
  totalBin += res.metrics.finalBinaryBytes;
  hashes.push(res.docHash);

  if (res.qr) {
    totalQrCount++;
    const svgB64 = Buffer.from(qrToSvg(res.qr, { quietZone: 3 }), 'utf8').toString('base64');
    cards.push(`<article class="card">
      <div class="hd"><span>CH ${String(i + 1).padStart(2, '0')}</span><span>QR V${res.metrics.qrVersion}-${ecc}</span></div>
      <h3>${esc(ch.title)}</h3>
      <img src="data:image/svg+xml;base64,${svgB64}" alt="${esc(ch.title)}" />
      <div class="meta">${res.metrics.rawBytes}B → ${res.metrics.finalBinaryBytes}B (${res.metrics.winnerCodec}) · sha256:${res.docHash.slice(0, 12)}…</div>
    </article>`);
  } else {
    const multi = splitIntoMultiQr(res.binaryBytes, { ecc, baseUrl: 'HTTPS://QRED.DEV/', maxVersion: 28 });
    for (const part of multi.parts) {
      totalQrCount++;
      const svgB64 = Buffer.from(part.qrSvg, 'utf8').toString('base64');
      cards.push(`<article class="card">
        <div class="hd"><span>CH ${String(i + 1).padStart(2, '0')} · PART ${part.index + 1}/${multi.totalParts}</span><span>QR V${part.version}-${ecc}</span></div>
        <h3>${esc(ch.title)}</h3>
        <img src="data:image/svg+xml;base64,${svgB64}" alt="${esc(ch.title)} part ${part.index + 1}" />
        <div class="meta">Multi-QR ${part.index + 1}/${multi.totalParts} · sha256:${res.docHash.slice(0, 12)}…</div>
      </article>`);
    }
  }
}

const merkleRoot = await computeMerkleRoot(hashes);
const html = `<!doctype html>
<html lang="en"><head><meta charset="utf-8"><title>${esc(bookTitle)} — QRED-002 Offline QR Book</title>
<style>
  body{font-family:-apple-system,system-ui,sans-serif;margin:24px;color:#1d1d1f;background:#fff}
  header{border-bottom:2px solid #1d1d1f;padding-bottom:14px;margin-bottom:20px}
  h1{margin:0 0 6px;font-size:26px}
  .sub{font-size:13px;color:#515154}
  .grid{display:grid;grid-template-columns:repeat(${cols},minmax(0,1fr));gap:14px}
  .card{border:1px solid #d1d5db;border-radius:10px;padding:12px;break-inside:avoid;page-break-inside:avoid;text-align:center}
  .hd{display:flex;justify-content:space-between;font:700 10px ui-monospace,monospace;color:#0071e3;margin-bottom:6px}
  h3{margin:0 0 8px;font-size:13.5px;line-height:1.25}
  img{width:100%;max-width:190px;height:auto;display:block;margin:0 auto 8px}
  .meta{font:10px ui-monospace,monospace;color:#6e6e73;word-break:break-all}
  footer{margin-top:24px;border-top:2px solid #1d1d1f;padding-top:14px;font:12px ui-monospace,monospace;word-break:break-all}
</style></head><body>
<header>
  <h1>${esc(bookTitle)}</h1>
  <div class="sub">QRED-002 Offline QR Book · ${chapters.length} chapters · ${totalQrCount} QR codes · ${(totalRaw / 1024).toFixed(1)} KB → ${(totalBin / 1024).toFixed(1)} KB (${(totalRaw / Math.max(1, totalBin)).toFixed(2)}×) · Created with QRED (Alex Patrut · patrut.com)</div>
</header>
<main class="grid">${cards.join('\n')}</main>
<footer><strong>RFC-6962 SHA-256 Book Merkle Root:</strong> ${merkleRoot}</footer>
</body></html>`;

fs.writeFileSync(outputPath, html, 'utf8');
console.log(`✅ Generated QRED-002 QR Book: ${outputPath}`);
console.log(`   Chapters : ${chapters.length} (${totalQrCount} QR codes)`);
console.log(`   Bytes    : ${totalRaw} B -> ${totalBin} B (${(totalRaw / Math.max(1, totalBin)).toFixed(2)}×)`);
console.log(`   Merkle   : ${merkleRoot}`);
