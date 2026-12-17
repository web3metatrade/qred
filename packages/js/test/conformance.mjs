/**
 * SPDX-License-Identifier: LGPL-3.0-or-later
 * QRED-002 JavaScript Conformance Test Suite (@qred/core)
 * Author: Alex Patrut (https://patrut.com)
 */
import fs from 'node:fs';
import path from 'node:path';
import assert from 'node:assert/strict';
import { fileURLToPath } from 'node:url';
import * as qred from '../dist/qred.min.js';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const vectorsPath = path.resolve(__dirname, '../../../test-vectors/qred-002-vectors.json');
const suite = JSON.parse(fs.readFileSync(vectorsPath, 'utf8'));

const toHex = (u8) => Array.from(u8).map((b) => b.toString(16).padStart(2, '0')).join('');
const fromHex = (hex) => (hex ? new Uint8Array(hex.match(/.{2}/g).map((h) => parseInt(h, 16))) : new Uint8Array(0));

// 1. Metadata & attribution check
assert.equal(qred.QRED_STANDARD.protocol, 'QRED-002');
assert.equal(qred.QRED_STANDARD.author, 'Alex Patrut');
assert.equal(qred.QRED_STANDARD.authorUrl, 'https://patrut.com');

// 2. Radix (QR-B10, QR-B43, QR-B42) & CRC16 vectors
for (const v of suite.radixVectors) {
  const bytes = fromHex(v.inputHex);
  assert.equal(qred.encodeBase10(bytes), v.qrB10, `QR-B10 encode failed: ${v.name}`);
  assert.equal(toHex(qred.decodeBase10(v.qrB10)), v.inputHex, `QR-B10 decode failed: ${v.name}`);
  assert.equal(qred.encodeBase43(bytes), v.qrB43, `QR-B43 encode failed: ${v.name}`);
  assert.equal(toHex(qred.decodeBase43(v.qrB43)), v.inputHex, `QR-B43 decode failed: ${v.name}`);
  assert.equal(qred.encodeBase42(bytes), v.qrB42, `QR-B42 encode failed: ${v.name}`);
  assert.equal(toHex(qred.decodeBase42(v.qrB42)), v.inputHex, `QR-B42 decode failed: ${v.name}`);
  assert.equal(qred.crc16ccitt(bytes).toString(16).padStart(4, '0'), v.crc16Hex, `CRC16 failed: ${v.name}`);
}

// 3. All Document Type vectors (QR-B10 default + BROTLI-11 + QBIN + Custom Dict)
for (const v of suite.documentVectors) {
  const dec = await qred.decodeQredLink(v.url);
  assert.equal(dec.docType, v.docType, `docType mismatch: ${v.id}`);
  assert.equal(dec.integrity.crcValid, true, `CRC16 invalid: ${v.id}`);
  assert.equal(dec.docHash, v.docHashSha256, `docHash mismatch: ${v.id}`);
  const binFromPayload = v.payloadB10 ? qred.decodeBase10(v.payloadB10) : qred.decodeBase43(v.payloadB43);
  assert.equal(toHex(binFromPayload), v.binaryHex, `binary mismatch: ${v.id}`);
}

// 4. Encrypted AES-256-GCM v2 AAD vector
const decEnc = await qred.decodeQredLink(suite.encryptedVector.url, {
  passphrase: suite.encryptedVector.passphrase,
});
assert.equal(decEnc.content, suite.encryptedVector.expectedContent);

// 5. 3-Link Hash Chain + RFC-6962 Merkle Root vector
const decodedLinks = [];
for (const link of suite.chainVector.links) {
  const d = await qred.decodeQredLink(link.url);
  assert.equal(d.docHash, link.docHash);
  assert.equal(d.chain.seq, link.seq);
  decodedLinks.push(d);
}
const report = qred.verifyDecodedChain(decodedLinks);
assert.equal(report.valid, true);
const root = await qred.computeMerkleRoot(decodedLinks.map((d) => d.docHash));
assert.equal(root, suite.chainVector.merkleRootSha256);

console.log(`✅ JS (@qred/core) conformance: ${suite.radixVectors.length} radix + ${suite.documentVectors.length} docs + AES-256-GCM + 3-link Merkle chain PASSED!`);
