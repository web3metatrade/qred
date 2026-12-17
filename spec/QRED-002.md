# QRED-002: Ultra-High-Density Offline QR Embedded Data Protocol (v2.3)

- **Status:** Production Standard (v2.3.0)
- **Author & Creator:** Alex Patrut ([https://patrut.com](https://patrut.com) · `alex@patrut.com`)
- **License:** Apps & API: **GNU AGPL-3.0-or-later** · SDK Libraries: **GNU LGPL-3.0-or-later** · Specification: **CC BY-SA 4.0** ([LICENSE.MD](./LICENSE.MD))
- **Supersedes:** [QRED-001](./QRED-001.md) *(preserved for full backwards compatibility)*
- **Canonical Viewer:** `https://qred.dev/`
- **Template Designer:** `https://studio.qred.dev/`
- **Control Plane API:** `https://api.qred.dev/`
- **Registry & Modules:** `https://registry.qred.dev/`
- **Date:** December 2026

---

## 1. Abstract & Design Philosophy

**QRED v2.3** (*QR Embedded Data*) encapsulates complete, cryptographically verifiable, offline-first payloads — structured documents, 2D print layouts, sandboxed HTML, PDFs, WebP/AVIF photos, animated GIFs, 16 kHz Opus voice clips, polyphonic music, playable QRED-8 arcade cartridges, and bootable x86 OS disks — directly inside standard clickable HTTPS QR links:

```text
HTTPS://QRED.DEV/#<QR-B10-DIGITS>   (Default: Max QR Density · 99.66%)
HTTPS://QRED.DEV/#<QR-B43-PAYLOAD>  (Optional: Max Link Density · 98.66%)
```

Unlike traditional QR workflows that store only a pointer to a centralized database, a QRED v2 URL **is the data**:

1. **Zero-Knowledge Fragment Transport (`#`)**: The payload lives after `#` (URL fragment), which browsers **never transmit** in HTTP requests or server access logs (RFC 3986). Decoding, decryption, formula recomputation, and Ed25519 verification happen 100% locally in the browser or offline PWA.
2. **Maximum Information Density**: Combines **QR-B10 Numeric** (`99.66%` QR capacity, up to `2,924 B` in V40-L) and **QR-B43 Alphanumeric** (`98.66%`, shortest URL), a **6-State DP ISO/IEC 18004 multi-segment planner**, a **7-codec zero-header compression tournament (including RFC 7932 `BROTLI-11`)**, **`QBIN` (`\0<kind>`) binary framing**, and **Per-Template Custom Dictionaries (`0xFE`)**.
3. **2D WYSIWYG Document Templates (`QTID`)**: Uses a CIDR-inspired 6-tier template address space (including RFC-1918 style **Private Vault** IDs `P-0000`..`P-4095` and **Self-Contained Inline** ASTs) with optional per-template phrase dictionaries (`0 B` in doc QRs).
4. **Executable Cartridges & Multi-Disk OS Boot (`0xE8`)**: Supports in-browser **QRED-8** bytecode compilation/VM (`QARC`), genuine 512-byte x86 real-mode MBR **QRED-DOS** disks (`QOS`), and extended Multi-QR addressing up to **65,535 QR disks** (`~185 MB` max).
5. **Cryptographic Integrity & Verifiable Chains**: Supports CRC16-CCITT framing, 4-byte KID Ed25519 digital signatures (`/.well-known/qred-keys.json`), AES-256-GCM passphrase encryption (210,000 PBKDF2-SHA256 + AAD), and opt-in **Zero-Knowledge Hash Chains + RFC-6962 Daily Merkle Anchors**.

---

## 2. Dual Wire Transports: `QR-B10` (99.66%) & `QR-B43` (98.66%)

### 2.1 Why `QR-B10` and `QR-B43` Instead of Base64url?
Standard Base64url uses lowercase letters, forcing the entire QR code into 8-bit Byte mode (`75.0%` efficiency, max `2,200 B` in V40-L). QRED v2.3 provides two whole-payload `BigInt` transports — **auto-detected on decode with zero extra header bytes** (`^[0-9]+$` ⇒ `QR-B10`, otherwise `QR-B43`):

1. **`QR-B10` — Max QR Density (Default · `99.66%` efficiency):**
   - Alphabet: `0123456789` (ISO/IEC 18004 **Numeric Mode**: 3 digits → 10 bits = `3.333` bits/char).
   - Density: $\log_2(10) = 3.32193$ bits/digit vs $3.33333$ bits/digit theoretical Numeric ceiling (**99.66% efficiency**, up to **`2,924 B`** in a single V40-L clickable link, `+29 B` over `QR-B43`, zero chat-breaking punctuation).
2. **`QR-B43` — Max Link Density (`98.66%` efficiency):**
   - Alphabet: `0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ$*+-./:` (43 of 45 QR Alphanumeric symbols, omitting space and `%`).
   - Density: $\log_2(43) = 5.4263$ bits/char vs $5.5$ bits/char Alphanumeric ceiling (**98.66% efficiency**, shortest human-copyable URL string, up to `2,895 B` in V40-L).
3. **`QR-B42` — URL-Path Safe Fallback (`98.04%` efficiency):** Omits `/` (`42` chars) for legacy path-based links without `#`.
4. **1-Bit MSB Sentinel:** Before exact `BigInt` radix-10 / radix-43 conversion, a leading `0x01` sentinel byte is prepended so leading `0x00` bytes and exact byte lengths are preserved losslessly with zero length header overhead.

### 2.2 6-State DP Optimal ISO/IEC 18004 QR Segmentation
Because `#` is not in the QR Alphanumeric or Numeric character sets, naive QR encoders downgrade the entire URL `HTTPS://QRED.DEV/#...` to 8-bit Byte mode.

QRED v2 implements a **6-state Dynamic Programming segment planner** (Numeric / Alphanumeric / Byte × Version buckets) that automatically splits the URL into three optimal segments:

1. `HTTPS://QRED.DEV/` → **Alphanumeric mode** (`5.5` bits/char)
2. `#` → **1-char Byte segment** (`20` bits total including mode + count)
3. `<QR-B10-DIGITS>` → **Numeric mode** (`3.333` bits/char, **99.66%**), OR `<QR-B43-PAYLOAD>` → **Alphanumeric mode** (`5.5` bits/char, **98.66%**)

Because the DP planner switches modes cleanly around `#`, adding `HTTPS://QRED.DEV/#` costs only **~16 bytes** total, while the entire payload (compressed or encrypted) stays at `99.66%` channel efficiency!

---

## 3. Binary Frame Layout

Every QRED v2 binary payload before `QR-B10`/`QR-B43` encoding begins with a compact 1-byte header:

| Offset | Field | Size | Description |
| :--- | :--- | :--- | :--- |
| `0` | `Header Byte` | 1 byte | Bits 7–5: `DocType / Transform ID` (0–7); Bits 4–2: `Codec ID` (0–6); Bit 1: `HasExtensions`; Bit 0: `HasCRC16` |
| `1..N` | `ExtFlags` *(optional)* | 1 byte | Bit 0: `AES-256-GCM`; Bit 1: `Ed25519 Full (96B)`; Bit 2: `Ed25519 KID (68B)`; Bit 3: `Hash Chain`; Bit 4: `Multi-QR Append` |
| `...` | `Chain Header` *(optional)* | 22–38 B | `chainId` (4B), `seq` (varint), `prevHash` (16B truncated or 32B full SHA-256) |
| `...` | `Compressed Body` | Variable | Output of winning tournament codec |
| `...` | `Crypto Trailer` *(optional)* | 0 / 68 / 96 B | Ed25519 signature (+ 4B KID or 32B public key) |
| `Last 2B` | `CRC16-CCITT` | 2 bytes | Polynomial `0x1021`, init `0xFFFF` |

---

## 4. 7-Codec Zero-Header Compression Tournament

For every payload, the encoder runs a **real-time tournament** across 7 independent codecs and picks the smallest byte output (signaled in 3 bits of byte `0` — zero codec header bloat):

| Codec ID | Name | Technique | Best For |
| :---: | :--- | :--- | :--- |
| `0` | `RAW` | Uncompressed pass-through | Pre-compressed WebP/AVIF photos, Raw-Opus voice, micro payloads (< 24 B) |
| `1` | `SP-BPE-AC` | Pretrained subword Viterbi tokenizer + 32-bit adaptive arithmetic coder | Short prose, compact notes |
| `2` | `PPM-W` | Warm-started Order-3 Prediction by Partial Matching with full symbol exclusion | QHTM HTML, Delta-MIDI music, short text (< 300 B) |
| `3` | `DICT-LZ-AC` | Domain-pretrained static-dictionary LZ77 + 4 repeat-offset slots + arithmetic coding | Tables, SVG ASTs, QRED-ANIM XOR sprites, templates |
| `4` | `LZ-PPM-RC` | Hybrid LZ77 + Order-2 PPM residual arithmetic coder | Structured documents & mixed buffers |
| `5` | `DEFLATE-RAW` | Headerless RFC-1951 Deflate | General binary & 1-bit Atkinson XOR images |
| `6` | `BROTLI-11` | RFC 7932 Brotli quality 11 (122 KB static dict + 121 transforms, chunked 256 KB decompression-bomb guard) | Wikipedia, Bible, Markdown, JSON, Invoices, long text (+28% capacity) |

All arithmetic codecs use exact 32-bit integer math (`BigInt`-free hot path, Fenwick-tree adaptive frequency tables) guaranteeing bit-identical deterministic decoding across browsers, Node.js, Rust, C, and Python.

---

## 5. Semantic Pre-Processors, `QBIN` Framing & Dual-Mode Race

Before compression, QRED v2.3 applies domain-aware lossless semantic transforms:

1. **`RAW_TEXT` (ID 0) + `QBIN` (`\0<kind>`) Zero-Base64 Binary Framing:**
   - Binary media, HTML, Arcade cartridges, and OS Disks use a 2-byte `\0<kind>` header (zero Base64 `+33%` penalty):
     - `kind = 1` (`QIMG`): Raw WebP/AVIF/JPEG/PNG/QRED-ANIM XOR animation or 1-bit Atkinson vertical XOR image.
     - `kind = 2` (`QVOX`): 16 kHz WebCodecs Raw-Opus or µ-law ADPCM voice frames.
     - `kind = 3` (`QMUS`): Binary Delta-MIDI polyphonic synthesizer track (e.g., *Für Elise* `181 B → 89 B`, V5-L).
     - `kind = 4` (`QFILE`): Compact binary file/PDF attachment with MIME enum.
     - `kind = 5` (`QHTM`): Sandboxed HTML+CSS 1-byte DP phrase tokenizer (`<!qred-html>\n`).
     - `kind = 6` (`QARC`): **QRED-8 Fantasy Console** arcade game cartridge (compiled in browser to bytecode, zero `eval()`, 60 fps sandboxed VM).
     - `kind = 7` (`QOS`): **QRED-DOS** bootable disk image (genuine 512-byte x86 real-mode MBR `0x7C00`/`0x55AA` + disk manifest/files).
2. **`MARKDOWN` (ID 1) & `STRUCTURED` (ID 5) — Dual-Mode Race:** Races both semantic IR AND untouched UTF-8 into `BROTLI-11` so compressed size is mathematically guaranteed `<= Brotli-11`.
3. **`INVOICE` (ID 2) — Formula Elision:** Stores only atomic inputs (`qty`, `unitPrice`, `taxRate`, `discount`). Derived columns (`lineTotal`, `subtotal`, `taxAmount`, `grandTotal`) are elided and recomputed deterministically in integer cents on decode.
4. **`TABLE` (ID 3) — Auto-Formula Column Elision:** Detects linear/product relationships (`colC = colA * colB`) and stores column-major delta/varint streams.
5. **`SVG` (ID 4):** Compact binary vector AST (relative coordinate deltas + path opcode packing).
6. **`TEMPLATE` (ID 6) & `TEMPLATE_DEF` (ID 7):** Encodes `QTID` + positional fields + optional inline 2D AST + optional **Per-Template Custom Dictionary (`0xFE` AST trailer)**.

---

## 6. 6-Tier CIDR-Inspired `QTID` Template Space & Custom Dictionaries

Inspired by IPv4 CIDR & RFC-1918 private addressing, QRED v2 splits the template namespace into 6 variable-length tiers:

| Tier | Prefix | Wire Size | Address Range | Governance & Purpose |
| :--- | :--- | :---: | :--- | :--- |
| **Canonical** | `C-*` | 1 byte | `C-00` – `C-63` (64) | Built-in standard documents (Invoice, Receipt, Ticket, Certificate) |
| **Global** | `G-*` | 2 bytes | `G-0000` – `G-8191` (8,192) | Public reviewed community templates |
| **Unlisted** | `U-*` | 3 bytes | `U-000000` – `U-262143` (262K) | Open-registration templates (`api.qred.dev`) |
| **Private Vault** | `P-*` | 2 bytes | `P-0000` – `P-4095` (4,096) | **RFC-1918 style local/org templates** — zero approval, zero public registry leak |
| **Inline AST** | `INLINE` | 1 B + AST | Unlimited | Full 2D `(x, y, w, h)` layout embedded inside the QR itself (100% standalone) |
| **Content-Hash** | `H-*` | 9 bytes | $2^{64}$ | Immutable SHA-256 prefix pinned template (tamper-proof layout binding) |

### Per-Template Custom Dictionary (`0xFE` AST Trailer — `0 B` in Document QRs)
Templates may attach up to 120 domain-specific repeated phrases in `template.dict` (stored inside the template AST trailer `0xFE <count> <len><utf8>...`). When encoding a Document QR referencing that template, DP shortest-path tokenization replaces matching phrases with 1-byte tokens (`0x80..0xF7`), achieving up to **-62% smaller Vault QRs** with **0 bytes of dictionary overhead** in the Document QR.

### Offline Template Capsules (`DOC_TYPES.TEMPLATE_DEF = 7`) & Dual-QR Print Mode
- **Template Capsule QR (`DOC_TYPES.TEMPLATE_DEF = 7`):** Packs a template's `QTID`, optional author, 2D AST, and custom dictionary into a compact standalone QR (`~94–200 B`). Scanning it runs the Zero-XSS linter and installs it permanently into IndexedDB Offline Vault (`navigator.storage.persist()`).
- **Dual-QR Printed Documents:** Printed pages can stamp both a Template Capsule QR and a tiny Document Data QR (~V3–V5). `qred.dev/scanner.html` supports **order-independent pairing** 100% offline.

---

## 7. Cryptographic Signing, Encryption & 65,535-Disk Multi-QR

### 7.1 Ed25519 Digital Signatures & 4-Byte KID
- **Self-Contained Mode (`96 bytes`):** Embeds 32-byte Ed25519 public key + 64-byte signature.
- **4-Byte KID Mode (`68 bytes`):** Embeds 4-byte Key ID (`KID`) + 64-byte signature, resolved and cached offline from `GET https://api.qred.dev/.well-known/qred-keys.json`. Revoked keys carry `"status": "revoked"` and are flagged immediately.

### 7.2 AES-256-GCM Passphrase Encryption
Encrypts the compressed body before `QR-B10`/`QR-B43` encoding using **PBKDF2-SHA256** (`210,000` iterations, 16-byte random salt, 12-byte random IV, 16-byte auth tag) with the unencrypted frame + chain header bound as **Additional Authenticated Data (AAD)**.

### 7.3 Multi-QR Structured Append & 65,535-Disk Optical Stream (`0xE8`)
- **Compact Header (`0xE0`, 4 bytes):** Up to 255 QR parts (`[0xE0, sessionId, idx, total]`).
- **Extended Disk Header (`0xE8`, 6 bytes):** Up to **65,535 QR Disks** (`[0xE8, sessionId, idxHi, idxLo, totalHi, totalLo]`), supporting **~185 MB** of air-gapped data, books, or bootable OS disk images, transmittable via printed sheets or animated **Optical QR Stream** and reassembled out-of-order in `qred.dev/scanner.html`.

---

## 8. Zero-Knowledge Hash Chains & RFC-6962 Merkle Anchors

1. **Client-Side Chaining:** Document $k$ embeds `chainId`, `seq = k`, and `prevHash = SHA256(frame_{k-1})` (16-byte compact or 32-byte full mode).
2. **Offline Chain Audit:** `qred.dev/scanner.html` verifies mathematical continuity (`seq` order, zero gaps, zero tampering) **without any server**.
3. **Zero-Knowledge Merkle Anchoring:** Optionally submit *only* `docHash` to `POST https://api.qred.dev/v1/chains/{chainId}/commit` for daily signed **RFC-6962 SHA-256 Merkle Tree** inclusion proofs.

---

## 9. Control Plane REST API (`api.qred.dev`)

| Endpoint | Method | Purpose |
| :--- | :---: | :--- |
| `/v1/health` | `GET` | Service health, PHP 8 + `ext-sodium` Ed25519 status |
| `/.well-known/qred-keys.json` | `GET` | Public Ed25519 JWKS keyset (4-byte KIDs + revocation status) |
| `/v1/templates` | `GET` / `POST` | List or register validated 2D templates (runs anti-XSS linter) |
| `/v1/templates/{qtid}` | `GET` | Fetch template AST by QTID (`P-*`, `U-*`, `G-*`, `C-*`, `H-*`) |
| `/v1/templates/{qtid}/schema` | `GET` | Auto-generated **JSON Schema 2020-12** |
| `/v1/templates/{qtid}/openapi.json` | `GET` | Auto-generated **OpenAPI 3.1.0** specification |
| `/v1/orgs` & `/v1/orgs/keys` | `POST` | Multi-tenant organization & scoped API key provisioning |
| `/v1/keys` & `/v1/keys/{kid}/revoke` | `POST` | Provision or revoke managed Ed25519 signing keys |
| `/v1/chains/{chainId}/commit` | `POST` | Commit zero-knowledge `docHash` to append-only chain |
| `/v1/chains/{chainId}/anchor` | `POST` | Sign daily RFC-6962 Merkle Root checkpoint with Ed25519 |
| `/v1/chains/{chainId}/proof/{seq}` | `GET` | Retrieve RFC-6962 Merkle inclusion proof + daily root |
| `/v1/audit` | `GET` | Zero-knowledge operational audit trail |

---

## 10. Empirical Performance vs QRED v1 & Gzip + Base64url

Measured across real-world payloads encoded as full scannable `HTTPS://QRED.DEV/#...` QR links at ECC-L:

| Payload Class | Raw Input | Gzip + Base64url | **QRED v2.3 (`QR-B10` + 7-Codec)** | QR Version |
| :--- | :---: | :---: | :---: | :--- |
| Commercial Invoice (6 items, Formula Elision) | 1,420 B | ~810 chars (Byte) | **369 B (`BROTLI-11`)** | **V12-L** |
| Sandboxed HTML + CSS (`QHTM`) | 1,040 B | ~620 chars (Byte) | **287 B (`PPM-W`)** | **V11-L** |
| Polyphonic Synth Music (*Für Elise*, `QMUS`) | 181 B (JSON) | ~210 chars (Byte) | **89 B (`PPM-W`)** | **V5-L** |
| 80s Dance Animation (`QRED-ANIM` XOR) | 4,096 B | > 1,800 B | **508 B (`DICT-LZ-AC`)** | **V16-L** |
| Playable Arcade Game (*Snake* / *Breakout*, `QARC`) | 1,180 B src | ~720 B | **358–381 B (`BROTLI-11`)** | **V13-L** |
| Vault Template QR + Custom Dict (`0xFE`) | 310 B | ~290 chars (Byte) | **63 B (`-62%`)** | **V5-L** |

---

## 11. Backwards Compatibility with QRED v1 & v2.0–v2.2

`qred.dev` remains **100% backwards-compatible** with every printed QRED QR code:
- Links with `#<QR-B10>` (digits-only) and `#<QR-B43>` (alphanumeric) auto-detect and decode identically with zero version flags.
- Legacy path-based QRED v1 links (`https://qred.dev/<v1-payload>`) automatically fall back to `https://registry.qred.dev/lib/qred-core.js` and the preserved `001` / `HTL` / `MD1` schemas.

---

## 12. Open Standard License & Mandatory Attribution

QRED-002 is an open, royalty-free standard created by **Alex Patrut** ([https://patrut.com](https://patrut.com)):

- **Web Apps, Designer & API (`AGPL-3.0-or-later`):** Free to use and modify worldwide; all modifications (including hosted/SaaS instances) **must be shared back with the community** under GNU AGPL-3.0-or-later, preserving attribution under Section 7(b).
- **Core SDK Libraries & Codecs (`LGPL-3.0-or-later`):** Improvements to QRED libraries/codecs **must be shared back with the community**, while commercial or open-source apps may link and read/write QRED-002 QR codes freely (Linux `glibc` model) while crediting **Alex Patrut (`https://patrut.com`)**.
- **Protocol Specification & Test Vectors (`CC BY-SA 4.0`):** Free to adopt royalty-free like the QR Code standard; extensions must be shared under CC BY-SA 4.0 and must credit **QRED-002**, **Alex Patrut**, and **[https://patrut.com](https://patrut.com)**.
- **Full License Terms:** See [`LICENSE.MD`](./LICENSE.MD).
