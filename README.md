# QRED-002 Open Standard — Multi-Language SDK & Reference Ecosystem

[![Standard](https://img.shields.io/badge/Standard-QRED--002-0071e3)](https://docs.qred.dev/QRED-002.md)
[![SDK License](https://img.shields.io/badge/SDK%20License-GNU%20LGPL--3.0--or--later-28a745)](./LICENSE.MD)
[![App License](https://img.shields.io/badge/Apps%20%26%20API-GNU%20AGPL--3.0--or--later-0a84ff)](./LICENSE.MD)
[![Spec License](https://img.shields.io/badge/Spec%20%26%20Vectors-CC%20BY--SA%204.0-ff9500)](./LICENSE.MD)

> **Created by [Alex Patrut](https://patrut.com)** (`alex@patrut.com`) · Official Docs: [docs.qred.dev](https://docs.qred.dev) · **[Full Install & Config Guide](./docs/INSTALL.md)** · **[Verified Download Kits + SHA-256](https://registry.qred.dev/v2/kits/SHA256SUMS.txt)** · Live App: [qred.dev](https://qred.dev) · Studio: [studio.qred.dev](https://studio.qred.dev)

**QRED-002** is an open, zero-knowledge, high-density standard for encapsulating rich offline documents (Markdown, Invoices, Tables, SVG, JSON, Templates, Merkle-Chained & Ed25519-Signed documents) inside clickable QR web links at **99.66% of the ISO/IEC 18004 QR Numeric physical channel limit** (`QR-B10`, up to `2,924 B` in V40-L) or `98.66%` (`QR-B43` shortest URL), powered by a **7-codec BROTLI-11 tournament**, `QBIN` binary framing, per-template custom dictionaries (`0xFE`), and up to **65,535-disk Multi-QR (`0xE8`)**.

---

## Quickstart by Language

### 1. Browser CDN (Zero Build, Zero Dependencies, SRI-Pinned)

```html
<script type="module">
  import { encodeQredLink, decodeQredLink } from 'https://registry.qred.dev/v2/qred.min.js';

  const { url, qrSvg, metrics } = await encodeQredLink({
    docType: 0, // Markdown
    content: '# Receipt #42\nVerified offline with **QRED-002**.',
    generateQr: true,
  });

  const decoded = await decodeQredLink(url);
  console.log(decoded.content, decoded.docHash, metrics);
</script>
```

> **SRI Integrity (`sha384`):**
> `sha384-KIVnZ2eCrJDdEvsOB1Tc/sxa3vPclHSX8JIvHOHzAMx1ZasocDzdCxr4t+DByN81`

### 2. Node.js / TypeScript (`@qred/core`)

```bash
npm install @qred/core
```

```ts
import { encodeQredLink, decodeQredLink, DOC_TYPES } from '@qred/core';

const { url } = await encodeQredLink({
  docType: DOC_TYPES.STRUCTURED,
  content: { order: 'ORD-99', total: 149.95, currency: 'EUR' },
});
const doc = await decodeQredLink(url);
```

### 3. Python (`packages/python` zero-dep + `crates/qred-python` PyO3 native)

```python
from qred import decode_base43, encode_base43, inspect_qred_link, compute_merkle_root

info = inspect_qred_link("HTTPS://QRED.DEV/#...")
print(info.doc_type_name, info.codec_name, info.crc_valid, info.doc_hash_sha256)
```

### 4. C / C++ (`packages/c/include/qred.h` — C99 zero-dependency)

```c
#include "qred.h"

uint8_t frame[4096];
size_t frame_len = 0;
qred_frame_info_t info;
if (qred_inspect_url(url, frame, sizeof(frame), &frame_len, &info) == QRED_OK) {
    printf("docType=%u codec=%u crc_valid=%d\n", info.doc_type, info.codec, info.crc_valid);
}
```

### 5. Rust Core & CLI (`crates/qred-core` + `crates/qred-cli`)

```rust
use qred_core::{inspect_link, encode_base43, decode_base43};

let info = inspect_link("HTTPS://QRED.DEV/#...")?;
println!("QRED v{} type={} codec={} crc_ok={}", info.version, info.doc_type_name(), info.codec_name(), info.crc_valid);
```

```bash
qred inspect "HTTPS://QRED.DEV/#..."
```

---

## Repository Layout

| Path | Description | License |
| --- | --- | --- |
| `spec/QRED-002.md` | Authoritative QRED-002 wire format specification | CC BY-SA 4.0 |
| `test-vectors/qred-002-vectors.json` | Official cross-language conformance test suite | CC BY-SA 4.0 |
| `packages/js/` | `@qred/core` Zero-dependency ESM + TypeScript `.d.ts` | GNU LGPL-3.0-or-later |
| `packages/python/` | Zero-dependency Python 3.9+ `qred` decoder & inspector | GNU LGPL-3.0-or-later |
| `packages/c/` | Zero-dependency C99 `qred.h` + `qred.c` embedded/POS decoder | GNU LGPL-3.0-or-later |
| `crates/qred-core/` | Rust core library (`no_std`-friendly, WASM & C-FFI ready) | GNU LGPL-3.0-or-later |
| `crates/qred-python/` | PyO3 / Maturin native Rust extension for Python | GNU LGPL-3.0-or-later |
| `crates/qred-cli/` | Cross-platform command-line utility (`qred`) | GNU LGPL-3.0-or-later |

---

## Running Cross-Language Conformance Tests

Every SDK in this repository is validated against the single source of truth in [`test-vectors/qred-002-vectors.json`](./test-vectors/qred-002-vectors.json):

```bash
# 1. JavaScript / Node.js (@qred/core)
node packages/js/test/conformance.mjs

# 2. Python 3
python3 packages/python/tests/test_conformance.py

# 3. C99 (gcc -Wall -Wextra -Werror)
gcc -std=c99 -O2 -Wall -Wextra -Werror -Ipackages/c/include packages/c/src/qred.c packages/c/test/test_conformance.c -o /tmp/qred_c_test && /tmp/qred_c_test

# 4. Rust (when cargo is installed)
cargo test --workspace
```

---

## License & Mandatory Attribution

QRED-002 uses a **3-Tier Open Standard License** designed so every improvement to the standard and libraries flows back to the community while commercial apps, ERPs, POS terminals, and browsers can freely adopt QRED-002:

1. **Web Apps & Reference Server (`qred.dev`, `studio.qred.dev`, `api.qred.dev`)** — `GNU AGPL-3.0-or-later` + Section 7(b) Attribution
2. **SDK Libraries & Codecs (this repository)** — `GNU LGPL-3.0-or-later` + Section 7(b) Attribution
3. **Specification & Test Vectors (`spec/`, `test-vectors/`)** — `CC BY-SA 4.0` + Royalty-Free Standard Pledge

All distributions, forks, and integrations **must preserve attribution** to the **QRED-002 Open Standard**, its creator **Alex Patrut**, and **`https://patrut.com`**. See [`LICENSE.MD`](./LICENSE.MD) for full terms.

---

## Experimental PoC Disclaimer, Acceptable Use & Security

- **Personal / Academic / PoC Status:** QRED (`*.qred.dev`) is an independent personal open-source project created for research, education, and technical proof-of-concept demonstration. It is provided **"AS IS" and "AS AVAILABLE"** without warranty or SLA — **self-host** under your own domain for any production or commercial deployment.
- **Not a Qualified Trust Service:** QRED is **not** an eIDAS QTSP, certificate authority, fiscal/tax platform, or medical system, and must not be used in life-safety or regulated critical infrastructure without independent certification.
- **Third-Party Content (`#`):** Links beginning with `HTTPS://QRED.DEV/#...` are decoded 100% locally in the user's browser and are **not hosted, verified, or endorsed** by `qred.dev` or Alex Patrut.
- **Legal, Privacy & Abuse:** Full [Terms of Use & Acceptable Use Policy](https://qred.dev/terms) · [Zero-Knowledge Privacy Policy (GDPR)](https://qred.dev/privacy) · [Security & Abuse Reporting (`SECURITY.md`)](./SECURITY.md).
