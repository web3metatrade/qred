"""
SPDX-License-Identifier: LGPL-3.0-or-later
QRED-002 Open Standard Python Reference SDK (v2.3.0)
Author & Creator: Alex Patrut (https://patrut.com · alex@patrut.com)
Specification   : https://docs.qred.dev/QRED-002.md
"""
from __future__ import annotations

import hashlib
import zlib
from dataclasses import dataclass
from typing import List, Optional, Sequence
from urllib.parse import urlparse

ALPHABET_B10 = "0123456789"
ALPHABET_B43 = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ$*+-./:"
ALPHABET_B42 = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ$*+-.: "[:42]

_MAP_B10 = {ch: i for i, ch in enumerate(ALPHABET_B10)}
_MAP_B43 = {ch: i for i, ch in enumerate(ALPHABET_B43)}
_MAP_B42 = {ch: i for i, ch in enumerate(ALPHABET_B42)}

DOC_TYPE_NAMES = (
    "markdown",
    "invoice",
    "table",
    "svg",
    "structured",
    "raw",
    "template",
    "template_def",
)

CODEC_NAMES = (
    "RAW",
    "SP-BPE-AC",
    "PPM-W",
    "DICT-LZ-AC",
    "LZ-PPM-RC",
    "DEFLATE-RAW",
    "BROTLI-11",
)

FLAG_CRC16 = 0x01
FLAG_SIGNED = 0x02
FLAG_ENCRYPTED = 0x04
FLAG_KEY_ID = 0x08

QRED_STANDARD = {
    "protocol": "QRED-002",
    "version": "2.3.0",
    "author": "Alex Patrut",
    "author_url": "https://patrut.com",
    "license": "LGPL-3.0-or-later",
    "docs_url": "https://docs.qred.dev/QRED-002.md",
}


def _encode_radix(data: bytes, alphabet: str) -> str:
    base = len(alphabet)
    val = 1
    for b in data:
        val = (val << 8) | b
    chars: List[str] = []
    while val > 0:
        val, rem = divmod(val, base)
        chars.append(alphabet[rem])
    chars.reverse()
    return "".join(chars)


def _decode_radix(text: str, lookup: dict[str, int], base: int) -> bytes:
    if not text:
        raise ValueError(f"Empty Base{base} payload")
    val = 0
    for idx, ch in enumerate(text):
        digit = lookup.get(ch)
        if digit is None:
            raise ValueError(f"Invalid Base{base} character {ch!r} at index {idx}")
        val = val * base + digit
    if val < 1:
        raise ValueError(f"Missing MSB sentinel in Base{base} payload")
    bit_len = val.bit_length()
    if (bit_len - 1) % 8 != 0:
        raise ValueError(f"Invalid Base{base} sentinel bit length: {bit_len}")
    byte_len = (bit_len - 1) // 8
    raw = val.to_bytes(byte_len + 1, "big")
    if raw[0] != 1:
        raise ValueError("Corrupt sentinel byte")
    return raw[1:]


def is_base10_payload(text: str) -> bool:
    """Return True when text consists exclusively of ASCII digits 0-9 (QR-B10)."""
    return bool(text) and text.isascii() and text.isdigit()


def encode_base10(data: bytes) -> str:
    """Encode bytes into QR-B10 Numeric (99.66% ISO/IEC 18004 QR capacity, up to 2,924 B in V40-L)."""
    return _encode_radix(data, ALPHABET_B10)


def decode_base10(text: str) -> bytes:
    """Decode QR-B10 Numeric string back into exact original bytes."""
    return _decode_radix(text, _MAP_B10, 10)


def encode_base43(data: bytes) -> str:
    """Encode bytes into QR-B43 (98.66% ISO/IEC 18004 Alphanumeric channel efficiency)."""
    return _encode_radix(data, ALPHABET_B43)


def decode_base43(text: str) -> bytes:
    """Decode QR-B43 string back into exact original bytes."""
    return _decode_radix(text, _MAP_B43, 43)


def encode_base42(data: bytes) -> str:
    """Encode bytes into path-safe QR-B42 (excludes '/')."""
    return _encode_radix(data, ALPHABET_B42)


def decode_base42(text: str) -> bytes:
    """Decode path-safe QR-B42 string back into exact original bytes."""
    return _decode_radix(text, _MAP_B42, 42)


def crc16_ccitt(data: bytes) -> int:
    """CRC16-CCITT (init=0xFFFF, poly=0x1021, MSB-first)."""
    crc = 0xFFFF
    for byte in data:
        crc ^= byte << 8
        for _ in range(8):
            if crc & 0x8000:
                crc = ((crc << 1) ^ 0x1021) & 0xFFFF
            else:
                crc = (crc << 1) & 0xFFFF
    return crc


@dataclass(frozen=True)
class QredFrameInfo:
    version: int
    doc_type: int
    doc_type_name: str
    codec: int
    codec_name: str
    theme: int
    flags: int
    has_crc: bool
    crc_valid: Optional[bool]
    is_signed: bool
    is_encrypted: bool
    uses_key_id: bool
    doc_hash_sha256: str
    binary_bytes: int
    payload_bytes: bytes
    raw_text: Optional[str] = None


def extract_payload(url_or_payload: str) -> tuple[str, str]:
    """Return (payload_str, mode) where mode is 'fragment' (QR-B43) or 'path' (QR-B42)."""
    s = url_or_payload.strip()
    if "#" in s:
        return s.split("#", 1)[1], "fragment"
    if s.lower().startswith(("http://", "https://")):
        parsed = urlparse(s)
        return parsed.path.lstrip("/"), "path"
    return s, "fragment"


def inspect_qred_link(url_or_payload: str) -> QredFrameInfo:
    """Decode & verify a QRED-002 link header, CRC16-CCITT, SHA-256 docHash, and RAW/DEFLATE text."""
    payload_str, mode = extract_payload(url_or_payload)
    binary: Optional[bytes] = None
    if is_base10_payload(payload_str):
        try:
            b10 = decode_base10(payload_str)
            if len(b10) >= 2:
                ver = (b10[0] >> 5) & 0x07
                has_crc10 = bool(b10[1] & FLAG_CRC16)
                crc_ok = (not has_crc10) or (
                    len(b10) >= 4
                    and ((b10[-2] << 8) | b10[-1]) == crc16_ccitt(b10[:-2])
                )
                if ver in (1, 2) and crc_ok:
                    binary = b10
        except ValueError:
            pass
    if binary is None:
        binary = decode_base42(payload_str) if mode == "path" else decode_base43(payload_str)
    if len(binary) < 2:
        raise ValueError("QRED binary frame too short")

    b0, b1 = binary[0], binary[1]
    version = (b0 >> 5) & 0x07
    if version not in (1, 2):
        raise ValueError(f"Unsupported QRED frame version: {version}")

    doc_type = (b0 >> 2) & 0x07
    codec = ((b1 >> 7) << 2) | (b0 & 0x03)
    theme = (b1 >> 4) & 0x07
    flags = b1 & 0x0F

    has_crc = bool(flags & FLAG_CRC16)
    is_signed = bool(flags & FLAG_SIGNED)
    is_encrypted = bool(flags & FLAG_ENCRYPTED)
    uses_key_id = bool(flags & FLAG_KEY_ID)

    end_pos = len(binary)
    crc_valid: Optional[bool] = None
    if has_crc:
        if end_pos < 4:
            raise ValueError("QRED frame truncated before CRC16")
        expected_crc = (binary[end_pos - 2] << 8) | binary[end_pos - 1]
        actual_crc = crc16_ccitt(binary[: end_pos - 2])
        crc_valid = actual_crc == expected_crc
        if not crc_valid:
            raise ValueError(f"QRED CRC16 mismatch: expected {expected_crc:04x}, got {actual_crc:04x}")
        end_pos -= 2

    doc_hash_sha256 = hashlib.sha256(binary[:end_pos]).hexdigest()

    # For simple unencrypted, unchained, unsigned RAW/DEFLATE_RAW frames, also surface UTF-8 preview
    raw_text: Optional[str] = None
    if version == 1 and not is_encrypted and not is_signed and doc_type == 5:
        body = binary[2:end_pos]
        if codec == 0:
            raw_text = body.decode("utf-8", errors="replace")
        elif codec == 5:
            raw_text = zlib.decompress(body, -zlib.MAX_WBITS).decode("utf-8", errors="replace")

    return QredFrameInfo(
        version=version,
        doc_type=doc_type,
        doc_type_name=DOC_TYPE_NAMES[doc_type] if doc_type < len(DOC_TYPE_NAMES) else f"unknown({doc_type})",
        codec=codec,
        codec_name=CODEC_NAMES[codec] if codec < len(CODEC_NAMES) else f"unknown({codec})",
        theme=theme,
        flags=flags,
        has_crc=has_crc,
        crc_valid=crc_valid,
        is_signed=is_signed,
        is_encrypted=is_encrypted,
        uses_key_id=uses_key_id,
        doc_hash_sha256=doc_hash_sha256,
        binary_bytes=len(binary),
        payload_bytes=binary,
        raw_text=raw_text,
    )


def compute_merkle_root(doc_hashes_hex: Sequence[str]) -> Optional[str]:
    """Compute RFC-6962 domain-separated SHA-256 Merkle Root (0x00 leaf, 0x01 node)."""
    if not doc_hashes_hex:
        return None
    level = [hashlib.sha256(b"\x00" + bytes.fromhex(h)).digest() for h in doc_hashes_hex]
    while len(level) > 1:
        nxt = []
        for i in range(0, len(level), 2):
            left = level[i]
            right = level[i + 1] if i + 1 < len(level) else left
            nxt.append(hashlib.sha256(b"\x01" + left + right).digest())
        level = nxt
    return level[0].hex()


__all__ = [
    "ALPHABET_B10",
    "ALPHABET_B43",
    "ALPHABET_B42",
    "DOC_TYPE_NAMES",
    "CODEC_NAMES",
    "QRED_STANDARD",
    "QredFrameInfo",
    "is_base10_payload",
    "encode_base10",
    "decode_base10",
    "encode_base43",
    "decode_base43",
    "encode_base42",
    "decode_base42",
    "crc16_ccitt",
    "inspect_qred_link",
    "compute_merkle_root",
]
