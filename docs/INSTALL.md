# QRED-002 Installation, Configuration & Self-Hosting Guide

> **Standard:** QRED-002 v2.3.0 · **Author & Creator:** [Alex Patrut](https://patrut.com) (`alex@patrut.com`)
> **Official Docs:** [https://docs.qred.dev](https://docs.qred.dev) · **Release Kits & Checksums:** [https://registry.qred.dev/v2/kits/SHA256SUMS.txt](https://registry.qred.dev/v2/kits/SHA256SUMS.txt)
> **License:** Apps & API: `GNU AGPL-3.0-or-later` · SDKs & Libraries: `GNU LGPL-3.0-or-later` · Spec & Vectors: `CC BY-SA 4.0`

This guide covers every integration path — from a 30-second zero-build browser embed to embedded C99 POS terminals, Rust/Python backends, and self-hosting the complete zero-knowledge QRED platform.

---

## Table of Contents

1. [Downloading & Verifying Official Release Kits (SHA-256)](#1-downloading--verifying-official-release-kits-sha-256)
2. [Browser CDN (Zero Build, SRI-Pinned)](#2-browser-cdn-zero-build-sri-pinned)
3. [Node.js & TypeScript (`@qred/core`)](#3-nodejs--typescript-qredcore)
4. [Python 3 (Zero-Dep Pure Python & Native Rust PyO3)](#4-python-3-zero-dep-pure-python--native-rust-pyo3)
5. [C / C++ (Standalone C99 & Rust `libqred_core` FFI)](#5-c--c-standalone-c99--rust-libqred_core-ffi)
6. [Rust Core & Cross-Platform CLI (`qred`)](#6-rust-core--cross-platform-cli-qred)
7. [Complete Configuration Reference (`encodeQredLink` / `decodeQredLink`)](#7-complete-configuration-reference)
8. [Ed25519 Digital Seals, JWKS & Offline Key Caching](#8-ed25519-digital-seals-jwks--offline-key-caching)
9. [Self-Hosting QRED Apps (`qred.dev` PWA & `api.qred.dev`)](#9-self-hosting-qred-apps-qreddev-pwa--apiqreddev)
10. [Troubleshooting & Conformance Verification](#10-troubleshooting--conformance-verification)

---

## 1. Downloading & Verifying Official Release Kits (SHA-256)

Official standalone kits with embedded `LICENSE.MD` and conformance tests are hosted on `registry.qred.dev` (with global CORS) and mirrored on [GitHub Releases](https://github.com/web3metatrade/qred/releases):

```bash
# 1. Download the signed-integrity manifest + desired kit (example: C99 SDK)
curl -fsSLO https://registry.qred.dev/v2/kits/SHA256SUMS.txt
curl -fsSLO https://registry.qred.dev/v2/kits/qred-sdk-c99-2.3.0.tar.gz

# 2. Verify cryptographic SHA-256 integrity (Linux / macOS)
sha256sum --ignore-missing -c SHA256SUMS.txt
# macOS alternative: shasum -a 256 --ignore-missing -c SHA256SUMS.txt
# Windows PowerShell: Get-FileHash .\qred-sdk-c99-2.3.0.tar.gz -Algorithm SHA256

# 3. Extract and run the bundled self-test
tar -xzf qred-sdk-c99-2.3.0.tar.gz
cd qred-sdk-c99-2.3.0 && make test
```

---

## 2. Browser CDN (Zero Build, SRI-Pinned)

No bundler, no npm, zero external dependencies. Works in every modern browser (Chrome, Edge, Safari, Firefox) and inside offline PWAs.

### Basic Usage

```html
<!doctype html>
<html lang="en">
<body>
  <div id="qr"></div>
  <pre id="out"></pre>

  <script type="module">
    import { encodeQredLink, decodeQredLink, DOC_TYPES }
      from 'https://registry.qred.dev/v2/qred.min.js';

    const result = await encodeQredLink({
      docType: DOC_TYPES.INVOICE,
      content: {
        id: 'INV-2026-042',
        status: 'PAID',
        currency: 'EUR',
        issueDate: '2026-12-15',
        issuer: { name: 'Acme Labs SRL', address: 'Bucharest, RO' },
        client: { name: 'Client SA', address: 'Cluj-Napoca, RO' },
        items: [{ desc: 'Consulting', qty: 4, unitPrice: 120, total: 480 }],
        taxRate: 19,
        subtotal: 480,
        taxAmount: 91.2,
        grandTotal: 571.2,
      },
      generateQr: true,
    });

    // Safe SVG rendering (never use innerHTML with untrusted SVG)
    const img = document.createElement('img');
    img.src = 'data:image/svg+xml;base64,' + btoa(result.qrSvg);
    img.width = 240;
    document.getElementById('qr').appendChild(img);

    const decoded = await decodeQredLink(result.url);
    document.getElementById('out').textContent = JSON.stringify(decoded, null, 2);
  </script>
</body>
</html>
```

### Strict Content-Security-Policy (CSP) + SRI Preload

If your site runs a strict CSP (`script-src 'self' https://registry.qred.dev`), preload the CDN bundle with its verified **SRI SHA-384** hash:

```html
<link rel="modulepreload"
      href="https://registry.qred.dev/v2/qred.min.js"
      integrity="sha384-KIVnZ2eCrJDdEvsOB1Tc/sxa3vPclHSX8JIvHOHzAMx1ZasocDzdCxr4t+DByN81"
      crossorigin="anonymous">
```

---

## 3. Node.js & TypeScript (`@qred/core`)

**Requirements:** Node.js `>= 18.0.0` (built-in Web Crypto API + `node:zlib` raw DEFLATE & Brotli-11).

### Install from Release Kit or GitHub

```bash
# Option A: From official verified kit
curl -fsSLO https://registry.qred.dev/v2/kits/qred-sdk-js-2.3.0.tar.gz
tar -xzf qred-sdk-js-2.3.0.tar.gz
cd qred-sdk-js-2.3.0 && node test/conformance.mjs

# Option B: Direct git clone
git clone https://github.com/web3metatrade/qred.git
node qred/packages/js/test/conformance.mjs
```

### Example (ESM / TypeScript)

```ts
import {
  encodeQredLink,
  decodeQredLink,
  DOC_TYPES,
  computeMerkleRoot,
  verifyDecodedChain,
} from './packages/js/dist/qred.min.js';

// Chain two receipts cryptographically (zero-knowledge hash chain)
const r1 = await encodeQredLink({
  docType: DOC_TYPES.RAW,
  content: 'Receipt #1 · EUR 50.00',
  chain: { chainId: 'POS-01', seq: 0, compact: true },
});

const r2 = await encodeQredLink({
  docType: DOC_TYPES.RAW,
  content: 'Receipt #2 · EUR 75.00',
  chain: { chainId: 'POS-01', seq: 1, prevHashHex: r1.docHash, compact: true },
});

const d1 = await decodeQredLink(r1.url);
const d2 = await decodeQredLink(r2.url);

console.log('Chain valid:', verifyDecodedChain([d1, d2]).valid);
console.log('RFC-6962 Merkle Root:', await computeMerkleRoot([d1.docHash, d2.docHash]));
```

---

## 4. Python 3 (Zero-Dep Pure Python & Native Rust PyO3)

### Option A: Zero-Dependency Pure Python (`qred-standard`, Python 3.9+)

```bash
curl -fsSLO https://registry.qred.dev/v2/kits/qred-sdk-python-2.3.0.tar.gz
tar -xzf qred-sdk-python-2.3.0.tar.gz
cd qred-sdk-python-2.3.0
python3 tests/test_conformance.py
pip install .
```

```python
from qred import inspect_qred_link, encode_base43, decode_base43, compute_merkle_root

info = inspect_qred_link("HTTPS://QRED.DEV/#...")
print(info.doc_type_name, info.codec_name, info.crc_valid, info.doc_hash_sha256)
```

### Option B: High-Speed Native Rust Extension (`qred-native` via PyO3 / Maturin)

```bash
git clone https://github.com/web3metatrade/qred.git
cd qred/crates/qred-python
pip install maturin
PYO3_USE_ABI3_FORWARD_COMPATIBILITY=1 maturin develop --release
python3 -c "import qred_native; print(qred_native.encode_base43(b'QRED-002'))"
```

---

## 5. C / C++ (Standalone C99 & Rust `libqred_core` FFI)

### Option A: Zero-Dependency C99 (Ideal for Embedded, STM32, ESP32, POS, ERP)

```bash
curl -fsSLO https://registry.qred.dev/v2/kits/qred-sdk-c99-2.3.0.tar.gz
tar -xzf qred-sdk-c99-2.3.0.tar.gz
cd qred-sdk-c99-2.3.0
make test     # Compiles with -std=c99 -O2 -Wall -Wextra -Werror & runs conformance
make lib      # Produces libqred.a
```

Link into any C or C++ project:

```bash
cc -std=c99 -O2 -Iinclude your_app.c src/qred.c -o your_app
```

### Option B: Linking Directly Against Rust `libqred_core.so` / `libqred_core.a`

The Rust core exports stable C-ABI symbols (`qred_rs_encode_base43`, `qred_rs_decode_base43`, `qred_rs_crc16_ccitt`, `qred_rs_inspect_url` including SHA-256 `docHash`) defined in `crates/qred-core/include/qred_ffi.h`:

```bash
cargo build --release -p qred-core
cc -std=c99 -O2 -Icrates/qred-core/include \
   crates/qred-core/examples/test_c_ffi.c \
   target/release/libqred_core.a -lpthread -ldl -lm -o test_ffi
./test_ffi
```

---

## 6. Rust Core & Cross-Platform CLI (`qred`)

### Build from Source

```bash
git clone https://github.com/web3metatrade/qred.git
cd qred
cargo test -p qred-core -p qred-cli
cargo build --release -p qred-core -p qred-cli
```

Install the `qred` CLI into `~/.cargo/bin`:

```bash
cargo install --path crates/qred-cli
```

### CLI Commands

```bash
# Inspect any QRED-002 URL: verifies CRC16-CCITT, frame version, codec, flags & SHA-256 docHash
qred inspect "HTTPS://QRED.DEV/#..."

# Encode / decode raw stdin/stdout with QR-B43
printf "QRED-002 by Alex Patrut" | qred b43-encode
qred b43-decode ".B639.969K*AVKF5IA-TVWF7+9GYEI73IB"

# Compute RFC-6962 domain-separated Merkle Root for a batch of scanned document hashes
qred merkle <docHash1> <docHash2> <docHash3>
```

---

## 7. Complete Configuration Reference

### `encodeQredLink(options)`

| Option | Type | Default | Description |
| --- | --- | --- | --- |
| `docType` | `0..7` | **required** | `DOC_TYPES`: `0` Markdown, `1` Invoice, `2` Table, `3` SVG, `4` Structured JSON, `5` Raw UTF-8, `6` Template Doc, `7` Template Capsule |
| `content` | `any` | **required** | Document string or structured object matching `docType` |
| `baseUrl` | `string` | `'HTTPS://QRED.DEV/'` | Uppercase URL prefix (uppercase keeps QR Segment 1 in 5.5-bit Alphanumeric mode!) |
| `urlMode` | `'fragment' \| 'path'` | `'fragment'` | `'fragment'` (`#`, QR-B43, zero-knowledge) or `'path'` (`/`, QR-B42, server-visible) |
| `ecc` | `'L' \| 'M' \| 'Q' \| 'H'` | `'L'` | ISO/IEC 18004 QR error correction level (`L`=7%, `M`=15%, `Q`=25%, `H`=30%) |
| `theme` | `0..7 \| string` | `'clean'` | Built-in visual theme (`clean`, `executive`, `dark`, `thermal`, `blueprint`, `academic`, `minimal`, `vivid`) |
| `crc16` | `boolean` | `true` | Appends 2-byte CRC16-CCITT trailer to detect copy/paste URL truncation |
| `passphrase` | `string \| null` | `null` | Enables AES-256-GCM v2 encryption (`210,000` PBKDF2-SHA256 iterations, 16-byte salt, header AAD) |
| `signingKey` | `CryptoKey \| null` | `null` | Ed25519 private key from `generateSigningKeyPair()` |
| `keyId` | `number \| string \| null` | `null` | 4-byte Issuer KID (reduces signature overhead from 96B to 68B when published in JWKS) |
| `chain` | `object \| null` | `null` | `{ chainId, seq, prevHashHex, compact: true }` for v2 verifiable hash chains |
| `generateQr` | `boolean` | `false` | When `true`, returns optimal 6-state DP QR matrix + `qrSvg` |

### `decodeQredLink(urlOrPayload, options)`

| Option | Type | Default | Description |
| --- | --- | --- | --- |
| `passphrase` | `string \| null` | `null` | Required only when `integrity.encrypted === true` |
| `urlMode` | `'auto' \| 'fragment' \| 'path'` | `'auto'` | Auto-detects `#` (QR-B43) vs URL path (QR-B42) |
| `resolveTemplate` | `async (qtidInfo) => tpl` | `null` | Optional resolver for non-inline QTID templates (e.g. IndexedDB Offline Vault or `api.qred.dev`) |
| `resolvePublicKey` | `async (kidHex, kidNum) => keyRec` | `null` | Optional resolver for 4-byte KID Ed25519 keys from `/.well-known/qred-keys.json` |

---

## 8. Ed25519 Digital Seals, JWKS & Offline Key Caching

1. **JWKS Endpoint:** `https://api.qred.dev/.well-known/qred-keys.json` publishes active and revoked Ed25519 public keys keyed by 4-byte hex `kid`.
2. **Offline Verification:** The `qred.dev` Service Worker caches `qred-keys.json` locally so signatures remain verifiable in airplane mode.
3. **Revocation Safety:** If a key record contains `"revoked": true`, `decodeQredLink` flags `integrity.keyRevoked = true` immediately.

---

## 9. Self-Hosting QRED Apps (`qred.dev` PWA & `api.qred.dev`)

Because QRED apps are **GNU AGPL-3.0-or-later**, you are free to self-host them on your own domain (preserving attribution to **Alex Patrut / `patrut.com`** and sharing any modifications back with the community).

### A. Static Frontend (`qred.dev` / `studio.qred.dev` / `docs.qred.dev`)

- **Requirements:** Any HTTPS static web server (Apache, LiteSpeed, Nginx, Cloudflare Pages, Caddy). HTTPS is required for Web Crypto API (`crypto.subtle`), Service Worker offline caching, and Camera QR scanning.
- **Permissions:** `0644` for files, `0755` for directories.
- **Security Headers (`.htaccess` / Nginx):**
  - `Content-Security-Policy: default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; connect-src 'self' https://api.qred.dev https://registry.qred.dev;`
  - `Strict-Transport-Security: max-age=31536000; includeSubDomains`
  - `X-Frame-Options: DENY`
  - `X-Content-Type-Options: nosniff`
- **Important URL Tip:** Use an **ALL-UPPERCASE** `baseUrl` (e.g. `HTTPS://QR.YOURDOMAIN.COM/`) when generating QR codes so Segment 1 stays in 5.5-bit Alphanumeric mode instead of 8-bit Byte mode!

### B. Control-Plane REST API (`api.qred.dev`)

- **Requirements:** PHP `8.1+` with `ext-sodium` (for Ed25519 signing + `sodium_crypto_secretbox` key encryption at rest).
- **Private Data Directory:** Create a `0700` directory **outside your public webroot** (e.g. `/home/<user>/qred-api-data/`) and set `QRED_DATA_DIR` (or let `index.php` auto-initialize it). Never store database files or `.master.key` inside `public_html`.
- **Bootstrap Admin Key:** On first run, `index.php` generates a cryptographically random admin key, stores only its **SHA-256 hash** in `qred-db.json`, and writes the one-time bootstrap key to `0600` `.admin-bootstrap.key`. Read it via SSH/cPanel, store it in your password manager, and delete `.admin-bootstrap.key`.
- **Health Check:** Verify deployment with:
  ```bash
  curl -s https://api.yourdomain.com/v1/health
  ```
  Confirm `"sodiumEd25519": true` and `"authMode": "public-readonly"`.

---

## 10. Troubleshooting & Conformance Verification

- **Building a port in Go, Java, Swift, Kotlin, PHP, C#, or Zig?**
  Download [`https://registry.qred.dev/v2/test-vectors.json`](https://registry.qred.dev/v2/test-vectors.json) and assert exact equality on:
  1. All 5 `radixVectors` (especially `empty`, `single_zero`, `leading_zeros` — verifying the 1-bit MSB sentinel).
  2. All 8 `documentVectors` (`docType`, `codec`, `CRC16-CCITT`, `docHashSha256`).
  3. `encryptedVector` (AES-256-GCM v2 with 210,000 PBKDF2-SHA256 iterations, 16-byte salt, and header AAD).
  4. `chainVector.merkleRootSha256` (RFC-6962 `0x00` leaf / `0x01` internal node domain separation).
- **Common Gotcha — Lowercase URL Fragment:** QR-B43 is **strictly uppercase** (`0-9A-Z$*+-./:`). Never call `.toLowerCase()` on a QRED URL fragment.
- **Common Gotcha — Decompression Bomb Guard:** By specification, compliant decoders enforce a `256 KB` maximum inflated payload limit (`MAX_DECOMPRESSED_BYTES = 262144`).
