# Security & Abuse Reporting Policy (QRED-002)

QRED (`QRED-002`) is an independent personal open-source research, academic, and proof-of-concept (PoC) standard created by **Alex Patrut** ([https://patrut.com](https://patrut.com)).

## Reporting a Security Vulnerability

If you discover a security issue in any QRED SDK (`qred-core`, C99 `qred.h`, Python `qred`, JS `@qred/core`), compression/decompression guard, HTML/SVG/template sanitizer, or hosted reference endpoint (`*.qred.dev`), please report it privately before public disclosure:

- **Email:** `alex@patrut.com`
- **Subject:** `[QRED SECURITY] <short summary>`
- **Include:** Affected component/version, minimal reproduction steps or proof-of-concept payload, and impact assessment.

## Zero-Knowledge Architecture & Third-Party QR Abuse

- **Client-Side `#` Fragment Payloads:** Per RFC 3986, payloads placed after `#` in `HTTPS://QRED.DEV/#...` URLs are **never transmitted to, received by, or stored on** `qred.dev` servers. The operator has zero technical ability to read, block, modify, or delete a third-party printed QR code or fragment link.
- **Hosted Reference API (`api.qred.dev`):** Write endpoints are authentication-locked (`public-readonly` by default). To report abusive public templates, compromised/abusive JWKS keys, or DMCA / EU DSA takedown requests regarding data stored on `api.qred.dev`, email `alex@patrut.com` with subject `[QRED ABUSE / TAKEDOWN]`.

## Scope & Disclaimer

Hosted endpoints under `*.qred.dev` are experimental reference implementations provided **"AS IS"** without warranty or SLA. See the full [Terms of Use & PoC Disclaimer](https://qred.dev/terms) and [Privacy Policy (GDPR)](https://qred.dev/privacy).
