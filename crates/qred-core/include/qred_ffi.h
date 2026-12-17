/**
 * SPDX-License-Identifier: LGPL-3.0-or-later
 * QRED-002 Rust Core C/C++ FFI Header (`libqred_core.so` / `libqred_core.a`)
 * Author & Creator: Alex Patrut (https://patrut.com · alex@patrut.com)
 */
#ifndef QRED_RS_FFI_H
#define QRED_RS_FFI_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct {
    uint8_t version;
    uint8_t doc_type;
    uint8_t codec;
    uint8_t theme;
    uint8_t flags;
    int32_t crc_valid;
    int32_t is_signed;
    int32_t is_encrypted;
    size_t  binary_len;
    char    doc_hash_hex[65];
} QredFfiInfo;

uint16_t qred_rs_crc16_ccitt(const uint8_t *data, size_t len);
int32_t  qred_rs_encode_base10(const uint8_t *in_ptr, size_t in_len, char *out_ptr, size_t out_cap, size_t *out_len);
int32_t  qred_rs_decode_base10(const char *in_ptr, size_t in_len, uint8_t *out_ptr, size_t out_cap, size_t *out_len);
int32_t  qred_rs_encode_base43(const uint8_t *in_ptr, size_t in_len, char *out_ptr, size_t out_cap, size_t *out_len);
int32_t  qred_rs_decode_base43(const char *in_ptr, size_t in_len, uint8_t *out_ptr, size_t out_cap, size_t *out_len);
int32_t  qred_rs_inspect_url(const char *url_cstr, QredFfiInfo *out_info);

#ifdef __cplusplus
}
#endif

#endif /* QRED_RS_FFI_H */
