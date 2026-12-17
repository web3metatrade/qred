//! SPDX-License-Identifier: LGPL-3.0-or-later
//! QRED-002 PyO3 Native Python Module
//! Author: Alex Patrut (https://patrut.com)

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyDict;

#[pyfunction]
fn encode_base10(data: &[u8]) -> String {
    qred_core::encode_base10(data)
}

#[pyfunction]
fn decode_base10(input: &str) -> PyResult<Vec<u8>> {
    qred_core::decode_base10(input).map_err(|e| PyValueError::new_err(e.to_string()))
}

#[pyfunction]
fn encode_base43(data: &[u8]) -> String {
    qred_core::encode_base43(data)
}

#[pyfunction]
fn decode_base43(input: &str) -> PyResult<Vec<u8>> {
    qred_core::decode_base43(input).map_err(|e| PyValueError::new_err(e.to_string()))
}

#[pyfunction]
fn crc16_ccitt(data: &[u8]) -> u16 {
    qred_core::crc16_ccitt(data)
}

#[pyfunction]
fn inspect_link<'py>(py: Python<'py>, url: &str) -> PyResult<Bound<'py, PyDict>> {
    let info = qred_core::inspect_link(url).map_err(|e| PyValueError::new_err(e.to_string()))?;
    let dict = PyDict::new_bound(py);
    dict.set_item("version", info.version)?;
    dict.set_item("doc_type", info.doc_type)?;
    dict.set_item("doc_type_name", info.doc_type_name())?;
    dict.set_item("codec", info.codec)?;
    dict.set_item("codec_name", info.codec_name())?;
    dict.set_item("crc_valid", info.crc_valid)?;
    dict.set_item("is_signed", info.is_signed)?;
    dict.set_item("is_encrypted", info.is_encrypted)?;
    dict.set_item("doc_hash_sha256", info.doc_hash_sha256)?;
    dict.set_item("binary_len", info.binary_len)?;
    Ok(dict)
}

#[pymodule]
fn qred_native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(encode_base10, m)?)?;
    m.add_function(wrap_pyfunction!(decode_base10, m)?)?;
    m.add_function(wrap_pyfunction!(encode_base43, m)?)?;
    m.add_function(wrap_pyfunction!(decode_base43, m)?)?;
    m.add_function(wrap_pyfunction!(crc16_ccitt, m)?)?;
    m.add_function(wrap_pyfunction!(inspect_link, m)?)?;
    Ok(())
}
