# QRED Open Standard & Copyleft License

**Copyright © 2026 Alex Patrut (Patrut Alexandru) — [https://patrut.com](https://patrut.com) · `alex@patrut.com`**

QRED (**QRED-002**) is an open, royalty-free document standard inspired by the openness of **Linux** (`GPL` + `LGPL`) and the **QR Code** standard. It uses a clean **3-tier open license** so that **every improvement to the platform, codecs, or specification is shared back with the community**, commercial software can adopt QRED QR codes frictionlessly, and **credit to the QRED-002 Standard, Alex Patrut, and `patrut.com` is permanently preserved**.

---

## 1. Web Applications, Studio, Scanner & API Server — GNU AGPL-3.0-or-later

**SPDX-License-Identifier:** `AGPL-3.0-or-later`
**Applies to:** `qred.dev`, `studio.qred.dev`, `api.qred.dev`, and hosted QRED services.
Full official text: https://www.gnu.org/licenses/agpl-3.0.txt

- **Free Worldwide Use:** Anyone may run, study, modify, and redistribute the QRED web platform and API free of charge.
- **Mandatory Community Share-Alike (Copyleft + Network/SaaS):** Any modification or improvement — **including hosted SaaS websites or APIs** — MUST be released to the community under `AGPL-3.0-or-later`.
- **Mandatory Attribution (Section 7(b)):** All copies, forks, UIs, and hosted instances MUST preserve visible attribution referencing **QRED-002 Open Standard**, **Alex Patrut**, and **[https://patrut.com](https://patrut.com)**.

---

## 2. SDKs, Core Libraries & Codecs (`qred-core`, JS/WASM, Rust, C/C++, Python, Swift, Kotlin) — GNU LGPL-3.0-or-later

**SPDX-License-Identifier:** `LGPL-3.0-or-later`
**Applies to:** `@qred/core`, `qred.min.js`, `registry.qred.dev/lib/v2/*`, `registry.qred.dev/v2/*`, `qred-core` (Rust), `libqred` (C/C++), `qred` (Python), and official mobile/CLI SDKs.
Full official text: https://www.gnu.org/licenses/lgpl-3.0.txt

- **Library Improvements Shared Back:** Any improvement, optimization, codec enhancement, or bug fix made to the QRED SDK/core libraries **MUST** be shared back with the community under `LGPL-3.0-or-later`.
- **Frictionless Adoption (Linux `glibc` Model):** Third-party applications (including commercial ERPs, POS terminals, invoicing tools, and mobile apps) may link against or import QRED SDK libraries to encode, verify, and decode QRED-002 QR links **without** having to open-source their own unrelated application code.
- **Mandatory Attribution (Section 7(b)):** Applications and redistributions using QRED SDKs MUST preserve legal notices and credit **QRED-002 Open Standard** and **Alex Patrut ([https://patrut.com](https://patrut.com))** in their documentation, About/Credits screen, or license notices.

---

## 3. QRED-002 Protocol Specification & Documentation — CC BY-SA 4.0

**SPDX-License-Identifier:** `CC-BY-SA-4.0`
**Applies to:** `QRED-002.md`, `docs.qred.dev`, conformance test vectors, schemas, and diagrams.
Full official text: https://creativecommons.org/licenses/by-sa/4.0/legalcode

- **Royalty-Free Open Standard Pledge (QR Code Model):** Anyone may freely generate, print, scan, transmit, and decode QRED-002 compliant QR codes worldwide with zero royalties.
- **Attribution (`BY`):** Any specification derivative, paper, or standard-compliant implementation MUST credit **Alex Patrut ([https://patrut.com](https://patrut.com))** and link to **QRED-002 ([https://docs.qred.dev](https://docs.qred.dev))**.
- **Share-Alike (`SA`):** Any extension or improved draft of the specification MUST be shared back with the community under `CC BY-SA 4.0`.

---

## 4. Standard Attribution Notice

Include the following notice in your UI footer, documentation, README, or Credits/Licenses screen:

```text
Powered by QRED-002 Open Standard — Created by Alex Patrut (https://patrut.com)
Licenses: Apps/API (GNU AGPL-3.0) · SDKs/Libraries (GNU LGPL-3.0) · Spec (CC BY-SA 4.0)
https://docs.qred.dev/LICENSE.MD
```

---

## 5. Disclaimer of Warranty

THIS SOFTWARE, LIBRARIES, AND SPECIFICATION ARE PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE, AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHOR OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES, OR OTHER LIABILITY ARISING FROM THE USE OF THIS SOFTWARE OR SPECIFICATION.
