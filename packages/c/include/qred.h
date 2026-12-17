/**
 * SPDX-License-Identifier: LGPL-3.0-or-later
 * QRED-002 Open Standard — C99 Zero-Dependency Reference Header (v2.3.0)
 * Author & Creator: Alex Patrut (https://patrut.com · alex@patrut.com)
 * Specification   : https://docs.qred.dev/QRED-002.md
 * License         : GNU LGPL-3.0-or-later (see LICENSE.MD)
 */
#ifndef QRED_H
#define QRED_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define QRED_STANDARD_PROTOCOL "QRED-002"
#define QRED_STANDARD_VERSION  "2.3.0"
#define QRED_STANDARD_AUTHOR   "Alex Patrut"
#define QRED_STANDARD_URL      "https://patrut.com"

#define QRED_FLAG_CRC16     0x01
#define QRED_FLAG_SIGNED    0x02
#define QRED_FLAG_ENCRYPTED 0x04
#define QRED_FLAG_KEY_ID    0x08

typedef enum {
    QRED_OK               = 0,
    QRED_ERR_INVALID_ARG  = -1,
    QRED_ERR_BUFFER_SMALL = -2,
    QRED_ERR_INVALID_CHAR = -3,
    QRED_ERR_CORRUPT_DATA = -4,
    QRED_ERR_BAD_VERSION  = -5,
    QRED_ERR_CRC_MISMATCH = -6
} qred_status_t;

typedef struct {
    uint8_t  version;
    uint8_t  doc_type;
    uint8_t  codec;
    uint8_t  theme;
    uint8_t  flags;
    int      has_crc;
    int      crc_valid;
    int      is_signed;
    int      is_encrypted;
    int      uses_key_id;
    size_t   binary_len;
    size_t   pre_crc_len;
} qred_frame_info_t;

/** Return non-zero if string consists exclusively of ASCII digits 0-9 (QR-B10). */
int qred_is_base10_payload(const char *in, size_t in_len);

/** Encode binary buffer into QR-B10 Numeric string (99.66% QR efficiency, null-terminated). */
qred_status_t qred_encode_base10(const uint8_t *in, size_t in_len, char *out, size_t out_cap, size_t *out_len);

/** Decode QR-B10 Numeric string into exact binary buffer. */
qred_status_t qred_decode_base10(const char *in, size_t in_len, uint8_t *out, size_t out_cap, size_t *out_len);

/** Encode binary buffer into QR-B43 string (null-terminated). */
qred_status_t qred_encode_base43(const uint8_t *in, size_t in_len, char *out, size_t out_cap, size_t *out_len);

/** Decode QR-B43 string into exact binary buffer. */
qred_status_t qred_decode_base43(const char *in, size_t in_len, uint8_t *out, size_t out_cap, size_t *out_len);

/** Encode binary buffer into path-safe QR-B42 string (null-terminated). */
qred_status_t qred_encode_base42(const uint8_t *in, size_t in_len, char *out, size_t out_cap, size_t *out_len);

/** Decode path-safe QR-B42 string into exact binary buffer. */
qred_status_t qred_decode_base42(const char *in, size_t in_len, uint8_t *out, size_t out_cap, size_t *out_len);

/** Compute CRC16-CCITT (init 0xFFFF, poly 0x1021, MSB-first). */
uint16_t qred_crc16_ccitt(const uint8_t *data, size_t len);

/** Decode a full QRED-002 URL (fragment #... or path /...) and validate header + CRC16. */
qred_status_t qred_inspect_url(
    const char *url_or_payload,
    uint8_t *frame_buf,
    size_t frame_cap,
    size_t *frame_len,
    qred_frame_info_t *info
);

/** Human-readable name helpers. */
const char *qred_doc_type_name(uint8_t doc_type);
const char *qred_codec_name(uint8_t codec);

#ifdef __cplusplus
}
#endif

#endif /* QRED_H */
