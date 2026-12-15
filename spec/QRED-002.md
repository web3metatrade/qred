# QRED-002: Ultra-High-Density Offline Document Protocol & 2D Template Engine

- **Status:** Production Standard (v2.0)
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

**QRED v2** (*QR Encoded Documents*) encapsulates complete, cryptographically verifiable, print-grade documents directly inside a standard HTTPS URL encoded inside a single QR code:

```text
HTTPS://QRED.DEV/#<QR-B43-PAYLOAD>
```

Unlike traditional QR workflows that store only a pointer to a centralized database, a QRED v2 URL **is the document**:

1. **Zero-Knowledge Fragment Transport (`#`)**: The payload lives after `#` (URL fragment), which browsers **never transmit** in HTTP requests or server access logs. Decoding, decryption, formula recomputation, and Ed25519 verification happen 100% locally in the browser or offline PWA.
2. **Maximum Information Density**: Combines **QR-B43** (`98.66%` QR Alphanumeric capacity), a **6-State DP ISO/IEC 18004 multi-segment planner**, a **6-codec zero-header compression tournament**, and **5 semantic pre-processors with Formula Elision**.
3. **2D WYSIWYG Document Templates (`QTID`)**: Uses a CIDR-inspired 6-tier template address space (including RFC-1918 style **Private Vault** IDs `P-0000`..`P-4095` and **Self-Contained Inline** ASTs) so arbitrary A4/Letter/Thermal layouts encode in a handful of bytes.
4. **Cryptographic Integrity & Verifiable Chains**: Supports CRC16-CCITT framing, 4-byte KID Ed25519 digital signatures (`/.well-known/qred-keys.json`), AES-256-GCM passphrase encryption, Multi-QR Structured Append, and opt-in **Zero-Knowledge Hash Chains + RFC-6962 Daily Merkle Anchors**.

---

## 2. Wire Format & Base43 Transport (`QR-B43`)

### 2.1 Why QR-B43 Instead of Base64url?
QR Code ISO/IEC 18004 Alphanumeric mode encodes pairs of characters from a 45-character alphabet in `11` bits (`5.5` bits/char), whereas Byte mode requires `8` bits/char. Standard Base64url uses lowercase letters, forcing the entire QR code into inefficient Byte mode (`+31%` bit overhead).

QRED v2 uses **QR-B43**, a 43-character subset of the 45 QR Alphanumeric symbols (omitting ` ` space and `%` percent-encoding escape):

```text
0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ$*+-./:
```

- **Information Density:** $\log_2(43) = 5.4263$ bits/char vs $5.5$ bits/char theoretical Alphanumeric ceiling (**98.66% efficiency**).
- **1-Bit MSB Sentinel:** Before exact `BigInt` radix-43 conversion, a leading `0x01` sentinel bit is prepended to the byte stream so leading `0x00` bytes are preserved losslessly with zero length header overhead.
- **URL-Path Safe Fallback (`QR-B42`):** Omits `/` (`42` chars, **98.04% efficiency**) for legacy path-based links without fragments.

### 2.2 6-State DP Optimal ISO/IEC 18004 QR Segmentation
Because `#` is not in the QR Alphanumeric character set, naive QR encoders downgrade the entire URL `HTTPS://QRED.DEV/#...` to 8-bit Byte mode.

QRED v2 implements a **6-state Dynamic Programming segment planner** (Numeric / Alphanumeric / Byte × Version buckets) that automatically splits the URL into three optimal segments:

1. `HTTPS://QRED.DEV/` → **Alphanumeric mode** (`5.5` bits/char)
2. `#` → **1-char Byte segment** (`20` bits total including mode + count)
3. `<QR-B43-PAYLOAD>` → **Alphanumeric mode** (`5.5` bits/char)

This recovers **~30% more document capacity** in every QR Version (V1–V40) while preserving zero-knowledge `#` fragment privacy.

---

## 3. Binary Frame Layout

Every QRED v2 binary payload before QR-B43 encoding begins with a compact flag header:

| Offset | Field | Size | Description |
| :--- | :--- | :--- | :--- |
| `0` | `Header Byte` | 1 byte | Bits 7–5: `Transform ID` (0–7); Bits 4–2: `Codec ID` (0–7); Bit 1: `HasExtensions`; Bit 0: `HasCRC16` |
| `1..N` | `ExtFlags` *(optional)* | 1 byte | Bit 0: `AES-256-GCM`; Bit 1: `Ed25519 Full (96B)`; Bit 2: `Ed25519 KID (68B)`; Bit 3: `Hash Chain`; Bit 4: `Multi-QR Append` |
| `...` | `Chain Header` *(optional)* | 22–38 B | `chainId` (4B), `seq` (varint), `prevHash` (16B truncated or 32B full SHA-256) |
| `...` | `Compressed Body` | Variable | Output of winning tournament codec |
| `...` | `Crypto Trailer` *(optional)* | 0 / 68 / 96 B | Ed25519 signature (+ 4B KID or 32B public key) |
| `Last 2B` | `CRC16-CCITT` | 2 bytes | Polynomial `0x1021`, init `0xFFFF` |

---

## 4. 6-Codec Zero-Header Compression Tournament

For every document, the encoder runs a **real-time tournament** across 6 independent codecs and picks the smallest byte output (signaled in 3 bits of byte `0` — zero dictionary or codec header bloat):

| Codec ID | Name | Technique | Best For |
| :---: | :--- | :--- | :--- |
| `0` | `RAW` | Uncompressed pass-through | Tiny payloads (< 24 bytes) |
| `1` | `DEFLATE-RAW` | Raw RFC-1951 Deflate (no zlib/gzip wrapper) | General binary / medium payloads |
| `2` | `SP-BPE-AC` | Pretrained subword Viterbi tokenizer + 32-bit adaptive Witten-Neal-Cleary arithmetic coder | Short prose, Markdown, contracts |
| `3` | `PPM-W` | Warm-started Order-3 Prediction by Partial Matching with full symbol exclusion | Medium text, emails, notes |
| `4` | `DICT-LZ-AC` | Domain-pretrained static-dictionary LZ77 + 4 repeat-offset slots + arithmetic coding | Invoices, receipts, JSON, tables |
| `5` | `LZ-PPM-RC` | Hybrid LZ77 + Order-2 PPM residual arithmetic coder | Structured documents & mixed templates |

All arithmetic codecs use exact 32-bit integer math (`BigInt`-free hot path, Fenwick-tree adaptive frequency tables) guaranteeing bit-identical deterministic decoding across browsers, Node.js, and mobile devices.

---

## 5. Semantic Pre-Processors & Formula Elision

Before compression, QRED v2 applies domain-aware lossless semantic transforms:

1. **`MARKDOWN` (ID 1):** Tokenizes headings, lists, bold/italic spans, and common punctuation patterns.
2. **`INVOICE` (ID 2) — Formula Elision:** Stores only atomic inputs (`qty`, `unitPrice`, `taxRate`, `discount`). Derived columns (`lineTotal`, `subtotal`, `taxAmount`, `grandTotal`) are **elided completely** from the wire format and recomputed deterministically in integer cents during decode.
3. **`TABLE` (ID 3) — Auto-Formula Column Elision:** Detects linear/product relationships between numeric columns (`colC = colA * colB`) and stores column-major delta/varint streams instead of repeated strings.
4. **`SVG` (ID 4):** Compact binary vector AST (relative coordinate deltas + path opcode packing).
5. **`STRUCTURED` (ID 5):** JSON key-hoisting and schema dictionary deduplication.
6. **`TEMPLATE` (ID 6):** Encodes `QTID` + positional field values (`{{field}}`) + optional inline 2D AST.

---

## 6. 6-Tier CIDR-Inspired `QTID` Template Space

Inspired by IPv4 CIDR & RFC-1918 private addressing, QRED v2 splits the template namespace into 6 variable-length tiers:

| Tier | Prefix | Wire Size | Address Range | Governance & Purpose |
| :--- | :--- | :---: | :--- | :--- |
| **Canonical** | `C-*` | 1 byte | `C-00` – `C-63` (64) | Built-in standard documents (Invoice, Receipt, Ticket, Certificate) |
| **Global** | `G-*` | 2 bytes | `G-0000` – `G-8191` (8,192) | Public reviewed community templates |
| **Unlisted** | `U-*` | 3 bytes | `U-000000` – `U-262143` (262K) | Open-registration templates (`api.qred.dev`) |
| **Private Vault** | `P-*` | 2 bytes | `P-0000` – `P-4095` (4,096) | **RFC-1918 style local/org templates** — zero approval, zero public registry leak |
| **Inline AST** | `INLINE` | 1 B + AST | Unlimited | Full 2D `(x, y, w, h)` layout embedded inside the QR itself (100% standalone) |
| **Content-Hash** | `H-*` | 9 bytes | $2^{64}$ | Immutable SHA-256 prefix pinned template (tamper-proof layout binding) |

### 2D Canvas Layout AST & Anti-XSS Guarantees
Every template created in **`studio.qred.dev`** compiles to a strict declarative JSON AST (page format `A4` / `Letter` / `A5` / `Thermal` / `Card`, orientation, 2D millimeter coordinates `x, y, w, h`, typography, tables, and live `qr_seal` verification badges).

Templates pass a strict **anti-XSS linter** forbidding `<script>`, inline event handlers (`on*`), `javascript:` URIs, external `<iframe>`/`<object>` embeds, and unsafe CSS expressions. Rendering escapes all untrusted field values as pure DOM text nodes.

### Offline Template Capsules (`DOC_TYPES.TEMPLATE_DEF = 7`) & Dual-QR Print Mode
To support **100% air-gapped environments** where neither `qred.dev` nor `api.qred.dev` is reachable:
- **Template Capsule QR (`DOC_TYPES.TEMPLATE_DEF = 7`):** Packs a template's `QTID`, optional author, and binary 2D AST into a compact standalone QR (`~94–200 B`, V6–V8). Scanning it on any offline device runs the Zero-XSS linter and installs it permanently into the browser's **IndexedDB Offline Vault** (`navigator.storage.persist()`).
- **Portable `.qredtpl.json` Sideloading:** Any cached public or private template can be exported/shared offline via QR Capsule or `.qredtpl.json` file between devices.
- **Dual-QR Printed Documents:** Printed pages can stamp **both** a Template Capsule QR and a compact Document Data QR (~V3–V5). `qred.dev/scanner.html` supports **order-independent pairing**: scanning the Document QR first holds the payload pending until the Template QR is scanned, then auto-decodes immediately offline.

---

## 7. Cryptographic Signing, Encryption & Multi-QR

### 7.1 Ed25519 Digital Signatures & 4-Byte KID
- **Self-Contained Mode (`96 bytes`):** Embeds the 32-byte Ed25519 public key + 64-byte signature directly inside the QR payload.
- **4-Byte KID Mode (`68 bytes`):** Embeds a 4-byte Key ID (`KID`) + 64-byte signature, saving 28 bytes (critical for compact QR codes). Offline verifiers resolve and cache the issuer's public key from:
  ```text
  GET https://api.qred.dev/.well-known/qred-keys.json
  ```
- **Revocation:** Revoked keys carry `"status": "revoked"` and `"revokedAt"` in the JWKS endpoint; the offline scanner immediately flags revoked issuers.

### 7.2 AES-256-GCM Passphrase Encryption
When enabled, the compressed document is encrypted with **AES-256-GCM** using a key derived via **PBKDF2-SHA256** (`210,000` iterations, 16-byte random salt, 12-byte random IV, 16-byte auth tag) with the unencrypted frame + chain header bound as **Additional Authenticated Data (AAD)**. Without the passphrase, even a scanned QR reveals nothing.

### 7.3 Multi-QR Structured Append
Documents exceeding a single QR symbol capacity (e.g., multi-page contracts or dense tables) automatically split into ordered chunks (`1/N .. N/N`) that `qred.dev/scanner.html` reassembles out-of-order via `MultiQrAssembler`.

---

## 8. Zero-Knowledge Hash Chains & RFC-6962 Merkle Anchors

QRED v2 adds an opt-in **append-only cryptographic chain** for sequential documents (invoices, receipts, batch logs, compliance certificates):

1. **Client-Side Chaining:** Document $k$ embeds `chainId`, `seq = k`, and `prevHash = SHA256(frame_{k-1})` (16-byte compact or 32-byte full mode).
2. **Offline Chain Audit:** Scanning documents in `qred.dev/scanner.html` verifies mathematical continuity (`seq` order, zero gaps, zero silent alteration of historical records) **without any server**.
3. **Zero-Knowledge Merkle Anchoring:** Organizations optionally submit *only* `docHash` (never document contents) to `POST https://api.qred.dev/v1/chains/{chainId}/commit`. The API groups daily commitments into an **RFC-6962 SHA-256 Merkle Tree** and returns a compact verifiable inclusion proof.

---

## 9. Control Plane REST API (`api.qred.dev`)

All API endpoints return JSON with CORS enabled for `qred.dev`, `studio.qred.dev`, and SDK clients.

| Endpoint | Method | Purpose |
| :--- | :---: | :--- |
| `/v1/health` | `GET` | Service health, PHP 8 + `ext-sodium` Ed25519 status, uptime |
| `/.well-known/qred-keys.json` | `GET` | Public Ed25519 JWKS keyset (4-byte KIDs + revocation status) |
| `/v1/templates` | `GET` / `POST` | List or register validated 2D templates (runs anti-XSS linter) |
| `/v1/templates/{qtid}` | `GET` | Fetch template AST by QTID (`P-*`, `U-*`, `G-*`, `C-*`, `H-*`) |
| `/v1/templates/{qtid}/schema` | `GET` | Auto-generated **JSON Schema 2020-12** for template fields |
| `/v1/templates/{qtid}/openapi.json` | `GET` | Auto-generated **OpenAPI 3.1.0** specification for that template |
| `/v1/orgs` & `/v1/orgs/keys` | `POST` | Multi-tenant organization & scoped API key provisioning |
| `/v1/keys` | `POST` | Provision managed Ed25519 signing keypair (returns 4-byte KID) |
| `/v1/keys/{kid}/revoke` | `POST` | Revoke an Ed25519 key in JWKS immediately |
| `/v1/chains/{chainId}/commit` | `POST` | Commit zero-knowledge `docHash` to append-only chain |
| `/v1/chains/{chainId}/anchor` | `POST` | Sign daily RFC-6962 Merkle Root checkpoint with Ed25519 |
| `/v1/chains/{chainId}/proof/{seq}` | `GET` | Retrieve RFC-6962 Merkle inclusion proof + daily root |
| `/v1/audit` | `GET` | Zero-knowledge operational audit trail |

---

## 10. Empirical Performance vs QRED v1 & Standard Compressors

Measured across real-world test payloads (invoices, markdown briefs, receipts, tables, SVGs) encoded as full scannable `HTTPS://QRED.DEV/#...` QR links at ECC-L:

| Document Class | Raw UTF-8 | Gzip + Base64url | QRED v1 (Legacy) | **QRED v2 (`QR-B43`)** | QR Version Gain |
| :--- | :---: | :---: | :---: | :---: | :--- |
| Commercial Invoice (6 line items) | 1,420 B | ~810 chars (Byte) | ~520 chars | **~248 chars (Alnum)** | **V14 → V7** |
| Markdown Engineering Brief | 1,180 B | ~740 chars (Byte) | ~590 chars | **~412 chars (Alnum)** | **V13 → V9** |
| 10-Row Financial Table (Formula) | 960 B | ~540 chars (Byte) | ~410 chars | **~164 chars (Alnum)** | **V11 → V5** |
| Event Ticket (`C-02` Template) | 380 B | ~290 chars (Byte) | ~185 chars | **~68 chars (Alnum)** | **V7 → V3** |

---

## 11. Backwards Compatibility with QRED v1

`qred.dev` remains **100% backwards-compatible** with printed QRED v1 QR codes:
- Links with fragment `#<QR-B43>` decode natively via QRED v2.
- Legacy path-based QRED v1 links (`https://qred.dev/<v1-payload>`) automatically fall back to `https://registry.qred.dev/lib/qred-core.js` and the preserved `001` / `HTL` / `MD1` schemas and dictionaries.
- The original v1 specification remains archived at [`QRED-001.md`](./QRED-001.md).

---

## 12. Open Standard License & Mandatory Attribution

QRED-002 is an open, royalty-free standard created by **Alex Patrut** ([https://patrut.com](https://patrut.com)):

- **Web Apps, Designer & API (`AGPL-3.0-or-later`):** Free to use and modify worldwide; all modifications (including hosted/SaaS instances) **must be shared back with the community** under GNU AGPL-3.0-or-later, preserving attribution under Section 7(b).
- **Core SDK Libraries & Codecs (`LGPL-3.0-or-later`):** Improvements to QRED libraries/codecs **must be shared back with the community**, while commercial or open-source apps may link and read/write QRED-002 QR codes freely (Linux `glibc` model) while crediting **Alex Patrut (`https://patrut.com`)**.
- **Protocol Specification & Test Vectors (`CC BY-SA 4.0`):** Free to adopt royalty-free like the QR Code standard; extensions must be shared under CC BY-SA 4.0 and must credit **QRED-002**, **Alex Patrut**, and **[https://patrut.com](https://patrut.com)**.
- **Full License Terms:** See [`LICENSE.MD`](./LICENSE.MD).
