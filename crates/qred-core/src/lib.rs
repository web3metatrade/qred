//! SPDX-License-Identifier: LGPL-3.0-or-later
//! QRED-002 Open Standard — Rust Core SDK (`qred-core` v2.3.0)
//! Author & Creator: Alex Patrut (https://patrut.com · alex@patrut.com)
//! Specification   : https://docs.qred.dev/QRED-002.md

use sha2::{Digest, Sha256};

pub const ALPHABET_B10: &[u8; 10] = b"0123456789";
pub const ALPHABET_B43: &[u8; 43] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ$*+-./:";
pub const ALPHABET_B42: &[u8; 42] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ$*+-.:";

pub const FLAG_CRC16: u8 = 0x01;
pub const FLAG_SIGNED: u8 = 0x02;
pub const FLAG_ENCRYPTED: u8 = 0x04;
pub const FLAG_KEY_ID: u8 = 0x08;

pub const DOC_TYPE_NAMES: [&str; 8] = [
    "markdown",
    "invoice",
    "table",
    "svg",
    "structured",
    "raw",
    "template",
    "template_def",
];

pub const CODEC_NAMES: [&str; 7] = [
    "RAW",
    "SP-BPE-AC",
    "PPM-W",
    "DICT-LZ-AC",
    "LZ-PPM-RC",
    "DEFLATE-RAW",
    "BROTLI-11",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QredError {
    EmptyInput,
    InvalidChar { ch: char, pos: usize },
    CorruptSentinel,
    FrameTooShort,
    UnsupportedVersion(u8),
    CrcMismatch { expected: u16, actual: u16 },
    InvalidHex,
}

impl core::fmt::Display for QredError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for QredError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QredFrameInfo {
    pub version: u8,
    pub doc_type: u8,
    pub codec: u8,
    pub theme: u8,
    pub flags: u8,
    pub has_crc: bool,
    pub crc_valid: Option<bool>,
    pub is_signed: bool,
    pub is_encrypted: bool,
    pub uses_key_id: bool,
    pub doc_hash_sha256: String,
    pub binary_len: usize,
    pub binary: Vec<u8>,
}

impl QredFrameInfo {
    pub fn doc_type_name(&self) -> &'static str {
        DOC_TYPE_NAMES.get(self.doc_type as usize).copied().unwrap_or("unknown")
    }
    pub fn codec_name(&self) -> &'static str {
        CODEC_NAMES.get(self.codec as usize).copied().unwrap_or("unknown")
    }
}

fn encode_radix(data: &[u8], alphabet: &[u8]) -> String {
    let base = alphabet.len() as u32;
    let mut num = Vec::with_capacity(data.len() + 1);
    num.push(0x01u8); // 1-bit MSB sentinel preserving exact length & leading zeros
    num.extend_from_slice(data);

    let mut out = Vec::with_capacity(data.len() * 2 + 4);
    let mut start = 0usize;
    while start < num.len() {
        let mut rem = 0u32;
        for b in &mut num[start..] {
            let cur = (rem << 8) | (*b as u32);
            *b = (cur / base) as u8;
            rem = cur % base;
        }
        out.push(alphabet[rem as usize]);
        while start < num.len() && num[start] == 0 {
            start += 1;
        }
    }
    out.reverse();
    String::from_utf8(out).expect("ASCII alphabet")
}

fn decode_radix(input: &str, alphabet: &[u8]) -> Result<Vec<u8>, QredError> {
    if input.is_empty() {
        return Err(QredError::EmptyInput);
    }
    let base = alphabet.len() as u32;
    let mut limbs: Vec<u8> = vec![0]; // little-endian base-256

    for (pos, ch) in input.chars().enumerate() {
        if !ch.is_ascii() {
            return Err(QredError::InvalidChar { ch, pos });
        }
        let digit = alphabet
            .iter()
            .position(|&c| c == ch as u8)
            .ok_or(QredError::InvalidChar { ch, pos })? as u32;

        let mut carry = digit;
        for limb in &mut limbs {
            let val = (*limb as u32) * base + carry;
            *limb = (val & 0xFF) as u8;
            carry = val >> 8;
        }
        while carry > 0 {
            limbs.push((carry & 0xFF) as u8);
            carry >>= 8;
        }
    }

    while limbs.last() == Some(&0) {
        limbs.pop();
    }
    if limbs.pop() != Some(0x01) {
        return Err(QredError::CorruptSentinel);
    }
    limbs.reverse();
    Ok(limbs)
}

/// Return true when a payload consists exclusively of ASCII decimal digits `0-9` (QR-B10).
pub fn is_base10_payload(input: &str) -> bool {
    !input.is_empty() && input.bytes().all(|b| b.is_ascii_digit())
}

/// Encode bytes using QRED-002 QR-B10 Numeric Mode (99.66% QR channel efficiency, up to 2,924 B in V40-L).
pub fn encode_base10(data: &[u8]) -> String {
    encode_radix(data, ALPHABET_B10)
}

/// Decode a QRED-002 QR-B10 Numeric payload back to exact bytes.
pub fn decode_base10(input: &str) -> Result<Vec<u8>, QredError> {
    decode_radix(input, ALPHABET_B10)
}

/// Encode bytes using QRED-002 QR-B43 (98.66% QR Alphanumeric efficiency).
pub fn encode_base43(data: &[u8]) -> String {
    encode_radix(data, ALPHABET_B43)
}

/// Decode a QRED-002 QR-B43 payload back to exact bytes.
pub fn decode_base43(input: &str) -> Result<Vec<u8>, QredError> {
    decode_radix(input, ALPHABET_B43)
}

/// Encode bytes using path-safe QR-B42 (excludes '/').
pub fn encode_base42(data: &[u8]) -> String {
    encode_radix(data, ALPHABET_B42)
}

/// Decode a path-safe QR-B42 payload back to exact bytes.
pub fn decode_base42(input: &str) -> Result<Vec<u8>, QredError> {
    decode_radix(input, ALPHABET_B42)
}

/// CRC16-CCITT (init = 0xFFFF, poly = 0x1021, MSB-first).
pub fn crc16_ccitt(data: &[u8]) -> u16 {
    let mut crc: u16 = 0xFFFF;
    for &byte in data {
        crc ^= (byte as u16) << 8;
        for _ in 0..8 {
            if (crc & 0x8000) != 0 {
                crc = (crc << 1) ^ 0x1021;
            } else {
                crc <<= 1;
            }
        }
    }
    crc
}

fn to_hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        use core::fmt::Write;
        let _ = write!(&mut s, "{b:02x}");
    }
    s
}

fn from_hex(hex: &str) -> Result<Vec<u8>, QredError> {
    if hex.len() % 2 != 0 {
        return Err(QredError::InvalidHex);
    }
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).map_err(|_| QredError::InvalidHex))
        .collect()
}

/// Inspect a QRED-002 URL (`HTTPS://QRED.DEV/#...` or path mode) and verify header, CRC16, and SHA-256 docHash.
pub fn inspect_link(url_or_payload: &str) -> Result<QredFrameInfo, QredError> {
    let trimmed = url_or_payload.trim();
    let (payload, is_path) = if let Some((_, frag)) = trimmed.split_once('#') {
        (frag, false)
    } else if trimmed.len() >= 8
        && (trimmed[..7].eq_ignore_ascii_case("http://") || trimmed[..8].eq_ignore_ascii_case("https://"))
    {
        let after_scheme = trimmed.split_once("://").map(|x| x.1).unwrap_or(trimmed);
        let path = after_scheme.split_once('/').map(|x| x.1).unwrap_or("");
        (path, true)
    } else {
        (trimmed, false)
    };

    let mut binary: Option<Vec<u8>> = None;
    if is_base10_payload(payload) {
        if let Ok(b10) = decode_base10(payload) {
            if b10.len() >= 2 {
                let ver = (b10[0] >> 5) & 0x07;
                let has_crc10 = (b10[1] & FLAG_CRC16) != 0;
                let crc_ok = !has_crc10
                    || (b10.len() >= 4
                        && u16::from_be_bytes([b10[b10.len() - 2], b10[b10.len() - 1]])
                            == crc16_ccitt(&b10[..b10.len() - 2]));
                if (ver == 1 || ver == 2) && crc_ok {
                    binary = Some(b10);
                }
            }
        }
    }
    let binary = match binary {
        Some(b) => b,
        None if is_path => decode_base42(payload)?,
        None => decode_base43(payload)?,
    };
    if binary.len() < 2 {
        return Err(QredError::FrameTooShort);
    }

    let b0 = binary[0];
    let b1 = binary[1];
    let version = (b0 >> 5) & 0x07;
    if version != 1 && version != 2 {
        return Err(QredError::UnsupportedVersion(version));
    }

    let doc_type = (b0 >> 2) & 0x07;
    let codec = ((b1 >> 7) << 2) | (b0 & 0x03);
    let theme = (b1 >> 4) & 0x07;
    let flags = b1 & 0x0F;

    let has_crc = (flags & FLAG_CRC16) != 0;
    let is_signed = (flags & FLAG_SIGNED) != 0;
    let is_encrypted = (flags & FLAG_ENCRYPTED) != 0;
    let uses_key_id = (flags & FLAG_KEY_ID) != 0;

    let mut end_pos = binary.len();
    let mut crc_valid = None;
    if has_crc {
        if end_pos < 4 {
            return Err(QredError::FrameTooShort);
        }
        let expected = u16::from_be_bytes([binary[end_pos - 2], binary[end_pos - 1]]);
        let actual = crc16_ccitt(&binary[..end_pos - 2]);
        if actual != expected {
            return Err(QredError::CrcMismatch { expected, actual });
        }
        crc_valid = Some(true);
        end_pos -= 2;
    }

    let doc_hash_sha256 = to_hex(&Sha256::digest(&binary[..end_pos]));

    Ok(QredFrameInfo {
        version,
        doc_type,
        codec,
        theme,
        flags,
        has_crc,
        crc_valid,
        is_signed,
        is_encrypted,
        uses_key_id,
        doc_hash_sha256,
        binary_len: binary.len(),
        binary,
    })
}

/// Compute RFC-6962 domain-separated SHA-256 Merkle Root (0x00 leaf, 0x01 internal node).
pub fn compute_merkle_root(doc_hashes_hex: &[&str]) -> Result<Option<String>, QredError> {
    if doc_hashes_hex.is_empty() {
        return Ok(None);
    }
    let mut level: Vec<[u8; 32]> = Vec::with_capacity(doc_hashes_hex.len());
    for h in doc_hashes_hex {
        let raw = from_hex(h)?;
        let mut hasher = Sha256::new();
        hasher.update([0x00u8]);
        hasher.update(&raw);
        level.push(hasher.finalize().into());
    }
    while level.len() > 1 {
        let mut next = Vec::with_capacity(level.len().div_ceil(2));
        for pair in level.chunks(2) {
            let left = pair[0];
            let right = if pair.len() == 2 { pair[1] } else { left };
            let mut hasher = Sha256::new();
            hasher.update([0x01u8]);
            hasher.update(left);
            hasher.update(right);
            next.push(hasher.finalize().into());
        }
        level = next;
    }
    Ok(Some(to_hex(&level[0])))
}

/// Real C/C++ FFI exports compiled directly into `libqred_core.so` / `libqred_core.a`
/// Callable from C, C++, Go (cgo), Swift, Kotlin (JNI), C# (P/Invoke), Ruby, PHP FFI.
pub mod ffi {
    use core::ffi::{c_char, CStr};
    use core::slice;

    #[repr(C)]
    pub struct QredFfiInfo {
        pub version: u8,
        pub doc_type: u8,
        pub codec: u8,
        pub theme: u8,
        pub flags: u8,
        pub crc_valid: i32,
        pub is_signed: i32,
        pub is_encrypted: i32,
        pub binary_len: usize,
        pub doc_hash_hex: [c_char; 65],
    }

    #[no_mangle]
    pub unsafe extern "C" fn qred_rs_crc16_ccitt(data: *const u8, len: usize) -> u16 {
        if data.is_null() && len > 0 {
            return 0;
        }
        let s = if len == 0 { &[] } else { slice::from_raw_parts(data, len) };
        super::crc16_ccitt(s)
    }

    #[no_mangle]
    pub unsafe extern "C" fn qred_rs_encode_base10(
        in_ptr: *const u8,
        in_len: usize,
        out_ptr: *mut c_char,
        out_cap: usize,
        out_len: *mut usize,
    ) -> i32 {
        if (in_ptr.is_null() && in_len > 0) || out_ptr.is_null() || out_cap == 0 {
            return -1;
        }
        let input = if in_len == 0 { &[] } else { slice::from_raw_parts(in_ptr, in_len) };
        let encoded = super::encode_base10(input);
        let bytes = encoded.as_bytes();
        if bytes.len() + 1 > out_cap {
            return -2;
        }
        core::ptr::copy_nonoverlapping(bytes.as_ptr() as *const c_char, out_ptr, bytes.len());
        *out_ptr.add(bytes.len()) = 0;
        if !out_len.is_null() {
            *out_len = bytes.len();
        }
        0
    }

    #[no_mangle]
    pub unsafe extern "C" fn qred_rs_decode_base10(
        in_ptr: *const c_char,
        in_len: usize,
        out_ptr: *mut u8,
        out_cap: usize,
        out_len: *mut usize,
    ) -> i32 {
        if in_ptr.is_null() || in_len == 0 || out_len.is_null() {
            return -1;
        }
        let raw = slice::from_raw_parts(in_ptr as *const u8, in_len);
        let Ok(text) = core::str::from_utf8(raw) else { return -3 };
        let Ok(decoded) = super::decode_base10(text) else { return -4 };
        if decoded.len() > out_cap {
            return -2;
        }
        if !decoded.is_empty() && !out_ptr.is_null() {
            core::ptr::copy_nonoverlapping(decoded.as_ptr(), out_ptr, decoded.len());
        }
        *out_len = decoded.len();
        0
    }

    #[no_mangle]
    pub unsafe extern "C" fn qred_rs_encode_base43(
        in_ptr: *const u8,
        in_len: usize,
        out_ptr: *mut c_char,
        out_cap: usize,
        out_len: *mut usize,
    ) -> i32 {
        if (in_ptr.is_null() && in_len > 0) || out_ptr.is_null() || out_cap == 0 {
            return -1;
        }
        let input = if in_len == 0 { &[] } else { slice::from_raw_parts(in_ptr, in_len) };
        let encoded = super::encode_base43(input);
        let bytes = encoded.as_bytes();
        if bytes.len() + 1 > out_cap {
            return -2;
        }
        core::ptr::copy_nonoverlapping(bytes.as_ptr() as *const c_char, out_ptr, bytes.len());
        *out_ptr.add(bytes.len()) = 0;
        if !out_len.is_null() {
            *out_len = bytes.len();
        }
        0
    }

    #[no_mangle]
    pub unsafe extern "C" fn qred_rs_decode_base43(
        in_ptr: *const c_char,
        in_len: usize,
        out_ptr: *mut u8,
        out_cap: usize,
        out_len: *mut usize,
    ) -> i32 {
        if in_ptr.is_null() || in_len == 0 || out_len.is_null() {
            return -1;
        }
        let raw = slice::from_raw_parts(in_ptr as *const u8, in_len);
        let Ok(text) = core::str::from_utf8(raw) else { return -3 };
        let Ok(decoded) = super::decode_base43(text) else { return -4 };
        if decoded.len() > out_cap {
            return -2;
        }
        if !decoded.is_empty() && !out_ptr.is_null() {
            core::ptr::copy_nonoverlapping(decoded.as_ptr(), out_ptr, decoded.len());
        }
        *out_len = decoded.len();
        0
    }

    #[no_mangle]
    pub unsafe extern "C" fn qred_rs_inspect_url(
        url_cstr: *const c_char,
        out_info: *mut QredFfiInfo,
    ) -> i32 {
        if url_cstr.is_null() || out_info.is_null() {
            return -1;
        }
        let Ok(url) = CStr::from_ptr(url_cstr).to_str() else { return -3 };
        let Ok(info) = super::inspect_link(url) else { return -4 };
        let mut hash_buf = [0 as c_char; 65];
        for (i, b) in info.doc_hash_sha256.as_bytes().iter().take(64).enumerate() {
            hash_buf[i] = *b as c_char;
        }
        *out_info = QredFfiInfo {
            version: info.version,
            doc_type: info.doc_type,
            codec: info.codec,
            theme: info.theme,
            flags: info.flags,
            crc_valid: if info.crc_valid == Some(true) { 1 } else { 0 },
            is_signed: if info.is_signed { 1 } else { 0 },
            is_encrypted: if info.is_encrypted { 1 } else { 0 },
            binary_len: info.binary_len,
            doc_hash_hex: hash_buf,
        };
        0
    }
}

#[cfg(feature = "wasm")]
pub mod wasm {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen]
    pub fn wasm_encode_base10(data: &[u8]) -> String {
        super::encode_base10(data)
    }

    #[wasm_bindgen]
    pub fn wasm_decode_base10(input: &str) -> Result<Vec<u8>, JsValue> {
        super::decode_base10(input).map_err(|e| JsValue::from_str(&e.to_string()))
    }

    #[wasm_bindgen]
    pub fn wasm_encode_base43(data: &[u8]) -> String {
        super::encode_base43(data)
    }

    #[wasm_bindgen]
    pub fn wasm_decode_base43(input: &str) -> Result<Vec<u8>, JsValue> {
        super::decode_base43(input).map_err(|e| JsValue::from_str(&e.to_string()))
    }

    #[wasm_bindgen]
    pub fn wasm_crc16_ccitt(data: &[u8]) -> u16 {
        super::crc16_ccitt(data)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conformance_vectors_match_spec() {
        let raw = include_str!("../../../test-vectors/qred-002-vectors.json");
        let suite: serde_json::Value = serde_json::from_str(raw).unwrap();

        for v in suite["radixVectors"].as_array().unwrap() {
            let bytes = from_hex(v["inputHex"].as_str().unwrap()).unwrap();
            assert_eq!(encode_base10(&bytes), v["qrB10"].as_str().unwrap());
            assert_eq!(decode_base10(v["qrB10"].as_str().unwrap()).unwrap(), bytes);
            assert_eq!(encode_base43(&bytes), v["qrB43"].as_str().unwrap());
            assert_eq!(decode_base43(v["qrB43"].as_str().unwrap()).unwrap(), bytes);
            assert_eq!(encode_base42(&bytes), v["qrB42"].as_str().unwrap());
            assert_eq!(decode_base42(v["qrB42"].as_str().unwrap()).unwrap(), bytes);
            assert_eq!(format!("{:04x}", crc16_ccitt(&bytes)), v["crc16Hex"].as_str().unwrap());
        }

        for v in suite["documentVectors"].as_array().unwrap() {
            let info = inspect_link(v["url"].as_str().unwrap()).unwrap();
            assert_eq!(info.doc_type as u64, v["docType"].as_u64().unwrap());
            assert_eq!(info.doc_type_name(), v["docTypeName"].as_str().unwrap());
            assert_eq!(info.codec_name(), v["codec"].as_str().unwrap());
            assert_eq!(info.crc_valid, Some(true));
            assert_eq!(info.doc_hash_sha256, v["docHashSha256"].as_str().unwrap());
        }

        let links: Vec<String> = suite["chainVector"]["links"]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| inspect_link(l["url"].as_str().unwrap()).unwrap().doc_hash_sha256)
            .collect();
        let refs: Vec<&str> = links.iter().map(|s| s.as_str()).collect();
        assert_eq!(
            compute_merkle_root(&refs).unwrap().unwrap(),
            suite["chainVector"]["merkleRootSha256"].as_str().unwrap()
        );
    }
}
