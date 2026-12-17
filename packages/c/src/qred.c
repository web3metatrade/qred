/**
 * SPDX-License-Identifier: LGPL-3.0-or-later
 * QRED-002 Open Standard — C99 Zero-Dependency Implementation (v2.3.0)
 * Author & Creator: Alex Patrut (https://patrut.com · alex@patrut.com)
 */
#include "qred.h"
#include <stdlib.h>
#include <string.h>

static const char ALPHABET_B10[] = "0123456789";
static const char ALPHABET_B43[] = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ$*+-./:";
static const char ALPHABET_B42[] = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ$*+-.:";

static int lookup_char(char c, const char *alphabet, size_t base) {
    for (size_t i = 0; i < base; i++) {
        if (alphabet[i] == c) return (int)i;
    }
    return -1;
}

static qred_status_t encode_radix(
    const uint8_t *in,
    size_t in_len,
    const char *alphabet,
    unsigned int base,
    char *out,
    size_t out_cap,
    size_t *out_len
) {
    if ((!in && in_len > 0) || !out || out_cap == 0) return QRED_ERR_INVALID_ARG;

    /* Big-endian working buffer: [0x01 sentinel] + input bytes */
    size_t num_len = in_len + 1;
    uint8_t *num = (uint8_t *)malloc(num_len);
    if (!num) return QRED_ERR_BUFFER_SMALL;
    num[0] = 0x01;
    if (in_len > 0) memcpy(num + 1, in, in_len);

    /* Worst-case output length: ceil((8*in_len + 1) / log2(10)) <= 2.41*in_len + 2 */
    size_t max_chars = (in_len * 3) + 8;
    char *rev = (char *)malloc(max_chars);
    if (!rev) {
        free(num);
        return QRED_ERR_BUFFER_SMALL;
    }

    size_t pos = 0;
    size_t start = 0;
    while (start < num_len) {
        unsigned int rem = 0;
        for (size_t i = start; i < num_len; i++) {
            unsigned int cur = (rem << 8) | (unsigned int)num[i];
            num[i] = (uint8_t)(cur / base);
            rem = cur % base;
        }
        if (pos >= max_chars) {
            free(rev);
            free(num);
            return QRED_ERR_BUFFER_SMALL;
        }
        rev[pos++] = alphabet[rem];
        while (start < num_len && num[start] == 0) start++;
    }

    free(num);
    if (pos + 1 > out_cap) {
        free(rev);
        return QRED_ERR_BUFFER_SMALL;
    }
    for (size_t i = 0; i < pos; i++) {
        out[i] = rev[pos - 1 - i];
    }
    out[pos] = '\0';
    free(rev);
    if (out_len) *out_len = pos;
    return QRED_OK;
}

static qred_status_t decode_radix(
    const char *in,
    size_t in_len,
    const char *alphabet,
    unsigned int base,
    uint8_t *out,
    size_t out_cap,
    size_t *out_len
) {
    if (!in || in_len == 0 || !out_len) return QRED_ERR_INVALID_ARG;

    /* Upper bound on decoded bytes: in_len + 2 */
    size_t cap = in_len + 2;
    uint8_t *buf = (uint8_t *)calloc(cap, 1);
    if (!buf) return QRED_ERR_BUFFER_SMALL;

    size_t used = 1; /* Little-endian base-256 limbs */
    for (size_t i = 0; i < in_len; i++) {
        int digit = lookup_char(in[i], alphabet, base);
        if (digit < 0) {
            free(buf);
            return QRED_ERR_INVALID_CHAR;
        }
        unsigned int carry = (unsigned int)digit;
        for (size_t j = 0; j < used; j++) {
            unsigned int val = (unsigned int)buf[j] * base + carry;
            buf[j] = (uint8_t)(val & 0xFFu);
            carry = val >> 8;
        }
        while (carry > 0) {
            if (used >= cap) {
                free(buf);
                return QRED_ERR_BUFFER_SMALL;
            }
            buf[used++] = (uint8_t)(carry & 0xFFu);
            carry >>= 8;
        }
    }

    while (used > 0 && buf[used - 1] == 0) used--;
    /* Top byte must be exact 0x01 sentinel (8*N + 1 bits) */
    if (used == 0 || buf[used - 1] != 0x01) {
        free(buf);
        return QRED_ERR_CORRUPT_DATA;
    }

    size_t payload_len = used - 1;
    if (payload_len > out_cap) {
        free(buf);
        return QRED_ERR_BUFFER_SMALL;
    }
    for (size_t i = 0; i < payload_len; i++) {
        out[i] = buf[payload_len - 1 - i];
    }
    free(buf);
    *out_len = payload_len;
    return QRED_OK;
}

int qred_is_base10_payload(const char *in, size_t in_len) {
    if (!in || in_len == 0) return 0;
    for (size_t i = 0; i < in_len; i++) {
        if (in[i] < '0' || in[i] > '9') return 0;
    }
    return 1;
}

qred_status_t qred_encode_base10(const uint8_t *in, size_t in_len, char *out, size_t out_cap, size_t *out_len) {
    return encode_radix(in, in_len, ALPHABET_B10, 10u, out, out_cap, out_len);
}

qred_status_t qred_decode_base10(const char *in, size_t in_len, uint8_t *out, size_t out_cap, size_t *out_len) {
    return decode_radix(in, in_len, ALPHABET_B10, 10u, out, out_cap, out_len);
}

qred_status_t qred_encode_base43(const uint8_t *in, size_t in_len, char *out, size_t out_cap, size_t *out_len) {
    return encode_radix(in, in_len, ALPHABET_B43, 43u, out, out_cap, out_len);
}

qred_status_t qred_decode_base43(const char *in, size_t in_len, uint8_t *out, size_t out_cap, size_t *out_len) {
    return decode_radix(in, in_len, ALPHABET_B43, 43u, out, out_cap, out_len);
}

qred_status_t qred_encode_base42(const uint8_t *in, size_t in_len, char *out, size_t out_cap, size_t *out_len) {
    return encode_radix(in, in_len, ALPHABET_B42, 42u, out, out_cap, out_len);
}

qred_status_t qred_decode_base42(const char *in, size_t in_len, uint8_t *out, size_t out_cap, size_t *out_len) {
    return decode_radix(in, in_len, ALPHABET_B42, 42u, out, out_cap, out_len);
}

uint16_t qred_crc16_ccitt(const uint8_t *data, size_t len) {
    uint16_t crc = 0xFFFFu;
    for (size_t i = 0; i < len; i++) {
        crc ^= (uint16_t)data[i] << 8;
        for (int b = 0; b < 8; b++) {
            if (crc & 0x8000u) crc = (uint16_t)((crc << 1) ^ 0x1021u);
            else crc = (uint16_t)(crc << 1);
        }
    }
    return crc;
}

qred_status_t qred_inspect_url(
    const char *url_or_payload,
    uint8_t *frame_buf,
    size_t frame_cap,
    size_t *frame_len,
    qred_frame_info_t *info
) {
    if (!url_or_payload || !frame_buf || !frame_len || !info) return QRED_ERR_INVALID_ARG;

    const char *hash = strchr(url_or_payload, '#');
    const char *payload = NULL;
    int is_path = 0;

    if (hash) {
        payload = hash + 1;
        is_path = 0;
    } else if (strncmp(url_or_payload, "http://", 7) == 0 || strncmp(url_or_payload, "https://", 8) == 0 ||
               strncmp(url_or_payload, "HTTP://", 7) == 0 || strncmp(url_or_payload, "HTTPS://", 8) == 0) {
        const char *scheme = strstr(url_or_payload, "://");
        const char *slash = scheme ? strchr(scheme + 3, '/') : NULL;
        payload = slash ? slash + 1 : url_or_payload;
        is_path = 1;
    } else {
        payload = url_or_payload;
        is_path = 0;
    }

    size_t plen = strlen(payload);
    qred_status_t st = QRED_ERR_CORRUPT_DATA;
    int decoded_b10 = 0;
    if (qred_is_base10_payload(payload, plen)) {
        size_t b10_len = 0;
        if (qred_decode_base10(payload, plen, frame_buf, frame_cap, &b10_len) == QRED_OK && b10_len >= 2) {
            uint8_t ver = (uint8_t)((frame_buf[0] >> 5) & 0x07u);
            int has_crc10 = (frame_buf[1] & QRED_FLAG_CRC16) != 0;
            int crc_ok = 1;
            if (has_crc10) {
                if (b10_len < 4) {
                    crc_ok = 0;
                } else {
                    size_t pre = b10_len - 2;
                    uint16_t exp = (uint16_t)(((uint16_t)frame_buf[pre] << 8) | frame_buf[pre + 1]);
                    crc_ok = (qred_crc16_ccitt(frame_buf, pre) == exp);
                }
            }
            if ((ver == 1 || ver == 2) && crc_ok) {
                *frame_len = b10_len;
                st = QRED_OK;
                decoded_b10 = 1;
            }
        }
    }
    if (!decoded_b10) {
        st = is_path
            ? qred_decode_base42(payload, plen, frame_buf, frame_cap, frame_len)
            : qred_decode_base43(payload, plen, frame_buf, frame_cap, frame_len);
    }
    if (st != QRED_OK) return st;

    if (*frame_len < 2) return QRED_ERR_CORRUPT_DATA;

    uint8_t b0 = frame_buf[0];
    uint8_t b1 = frame_buf[1];
    uint8_t version = (uint8_t)((b0 >> 5) & 0x07u);
    if (version != 1 && version != 2) return QRED_ERR_BAD_VERSION;

    memset(info, 0, sizeof(*info));
    info->version      = version;
    info->doc_type     = (uint8_t)((b0 >> 2) & 0x07u);
    info->codec        = (uint8_t)(((b1 >> 7) << 2) | (b0 & 0x03u));
    info->theme        = (uint8_t)((b1 >> 4) & 0x07u);
    info->flags        = (uint8_t)(b1 & 0x0Fu);
    info->has_crc      = (info->flags & QRED_FLAG_CRC16) != 0;
    info->is_signed    = (info->flags & QRED_FLAG_SIGNED) != 0;
    info->is_encrypted = (info->flags & QRED_FLAG_ENCRYPTED) != 0;
    info->uses_key_id  = (info->flags & QRED_FLAG_KEY_ID) != 0;
    info->binary_len   = *frame_len;
    info->pre_crc_len  = *frame_len;

    if (info->has_crc) {
        if (*frame_len < 4) return QRED_ERR_CORRUPT_DATA;
        size_t pre = *frame_len - 2;
        uint16_t expected = (uint16_t)(((uint16_t)frame_buf[pre] << 8) | frame_buf[pre + 1]);
        uint16_t actual = qred_crc16_ccitt(frame_buf, pre);
        info->crc_valid = (actual == expected) ? 1 : 0;
        info->pre_crc_len = pre;
        if (!info->crc_valid) return QRED_ERR_CRC_MISMATCH;
    }

    return QRED_OK;
}

const char *qred_doc_type_name(uint8_t doc_type) {
    static const char *names[8] = {
        "markdown", "invoice", "table", "svg", "structured", "raw", "template", "template_def"
    };
    return doc_type < 8 ? names[doc_type] : "unknown";
}

const char *qred_codec_name(uint8_t codec) {
    static const char *names[7] = {
        "RAW", "SP-BPE-AC", "PPM-W", "DICT-LZ-AC", "LZ-PPM-RC", "DEFLATE-RAW", "BROTLI-11"
    };
    return codec < 7 ? names[codec] : "unknown";
}
