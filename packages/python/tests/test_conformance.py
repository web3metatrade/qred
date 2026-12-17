"""
SPDX-License-Identifier: LGPL-3.0-or-later
QRED-002 Python Conformance Test Suite
Author: Alex Patrut (https://patrut.com)
"""
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "packages" / "python"))

from qred import (
    QRED_STANDARD,
    compute_merkle_root,
    crc16_ccitt,
    decode_base10,
    decode_base42,
    decode_base43,
    encode_base10,
    encode_base42,
    encode_base43,
    inspect_qred_link,
)

suite = json.loads((ROOT / "test-vectors" / "qred-002-vectors.json").read_text(encoding="utf-8"))

assert QRED_STANDARD["protocol"] == "QRED-002"
assert QRED_STANDARD["author"] == "Alex Patrut"
assert QRED_STANDARD["author_url"] == "https://patrut.com"

# 1. Radix (QR-B10, QR-B43, QR-B42) & CRC16 vectors
for v in suite["radixVectors"]:
    raw = bytes.fromhex(v["inputHex"])
    assert encode_base10(raw) == v["qrB10"], f"QR-B10 encode failed: {v['name']}"
    assert decode_base10(v["qrB10"]).hex() == v["inputHex"], f"QR-B10 decode failed: {v['name']}"
    assert encode_base43(raw) == v["qrB43"], f"QR-B43 encode failed: {v['name']}"
    assert decode_base43(v["qrB43"]).hex() == v["inputHex"], f"QR-B43 decode failed: {v['name']}"
    assert encode_base42(raw) == v["qrB42"], f"QR-B42 encode failed: {v['name']}"
    assert decode_base42(v["qrB42"]).hex() == v["inputHex"], f"QR-B42 decode failed: {v['name']}"
    assert f"{crc16_ccitt(raw):04x}" == v["crc16Hex"], f"CRC16 failed: {v['name']}"

# 2. All 8 Document Type vectors
for v in suite["documentVectors"]:
    info = inspect_qred_link(v["url"])
    assert info.doc_type == v["docType"], f"docType mismatch: {v['id']}"
    assert info.doc_type_name == v["docTypeName"], f"docTypeName mismatch: {v['id']}"
    assert info.codec_name == v["codec"], f"codec mismatch: {v['id']}"
    assert info.crc_valid is True, f"CRC16 invalid: {v['id']}"
    assert info.doc_hash_sha256 == v["docHashSha256"], f"docHash mismatch: {v['id']}"
    assert info.payload_bytes.hex() == v["binaryHex"], f"binary mismatch: {v['id']}"

# 3. Encrypted vector header flags
enc_info = inspect_qred_link(suite["encryptedVector"]["url"])
assert enc_info.is_encrypted is True
assert enc_info.crc_valid is True

# 4. 3-Link Hash Chain + RFC-6962 Merkle Root
hashes = []
for link in suite["chainVector"]["links"]:
    c_info = inspect_qred_link(link["url"])
    assert c_info.version == 2
    assert c_info.crc_valid is True
    assert c_info.doc_hash_sha256 == link["docHash"]
    hashes.append(c_info.doc_hash_sha256)

merkle = compute_merkle_root(hashes)
assert merkle == suite["chainVector"]["merkleRootSha256"], f"Merkle mismatch: {merkle}"

print(
    f"✅ Python (qred-standard) conformance: {len(suite['radixVectors'])} radix + "
    f"{len(suite['documentVectors'])} docs + AES header + 3-link Merkle root PASSED!"
)
