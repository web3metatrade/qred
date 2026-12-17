/**
 * SPDX-License-Identifier: LGPL-3.0-or-later
 * QRED-002 C99 Conformance Test Runner
 * Author: Alex Patrut (https://patrut.com)
 */
#include "qred.h"
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static int hex_val(char c) {
    if (c >= '0' && c <= '9') return c - '0';
    if (c >= 'a' && c <= 'f') return c - 'a' + 10;
    if (c >= 'A' && c <= 'F') return c - 'A' + 10;
    return -1;
}

static size_t from_hex(const char *hex, uint8_t *out) {
    size_t len = strlen(hex);
    assert(len % 2 == 0);
    for (size_t i = 0; i < len / 2; i++) {
        int hi = hex_val(hex[2 * i]);
        int lo = hex_val(hex[2 * i + 1]);
        assert(hi >= 0 && lo >= 0);
        out[i] = (uint8_t)((hi << 4) | lo);
    }
    return len / 2;
}

static void check_radix(const char *name, const char *hex, const char *exp_b10, const char *exp_b43, const char *exp_b42, uint16_t exp_crc) {
    uint8_t raw[256];
    size_t raw_len = from_hex(hex, raw);

    char b10[768], b43[512], b42[512];
    size_t b10_len = 0, b43_len = 0, b42_len = 0;
    assert(qred_encode_base10(raw, raw_len, b10, sizeof(b10), &b10_len) == QRED_OK);
    assert(strcmp(b10, exp_b10) == 0);
    assert(qred_is_base10_payload(b10, b10_len) == 1);

    assert(qred_encode_base43(raw, raw_len, b43, sizeof(b43), &b43_len) == QRED_OK);
    assert(strcmp(b43, exp_b43) == 0);

    assert(qred_encode_base42(raw, raw_len, b42, sizeof(b42), &b42_len) == QRED_OK);
    assert(strcmp(b42, exp_b42) == 0);

    uint8_t dec[256];
    size_t dec_len = 0;
    assert(qred_decode_base10(b10, b10_len, dec, sizeof(dec), &dec_len) == QRED_OK);
    assert(dec_len == raw_len && (raw_len == 0 || memcmp(dec, raw, raw_len) == 0));

    assert(qred_decode_base43(b43, b43_len, dec, sizeof(dec), &dec_len) == QRED_OK);
    assert(dec_len == raw_len && (raw_len == 0 || memcmp(dec, raw, raw_len) == 0));

    assert(qred_decode_base42(b42, b42_len, dec, sizeof(dec), &dec_len) == QRED_OK);
    assert(dec_len == raw_len && (raw_len == 0 || memcmp(dec, raw, raw_len) == 0));

    assert(qred_crc16_ccitt(raw, raw_len) == exp_crc);
    (void)name;
}

int main(int argc, char **argv) {
    /* 1. Verify all 5 radix (QR-B10, QR-B43, QR-B42) & CRC16 vectors */
    check_radix("empty", "", "1", "1", "1", 0xFFFFu);
    check_radix("single_zero", "00", "256", "5/", "64", 0xE1F0u);
    check_radix("leading_zeros", "000001ff", "4294967807", "T9B:ZB", "W$B70B", 0xA901u);
    check_radix("ascii_qred", "515245442d30303220627920416c657820506174727574",
                "32308968404690713965395825013173742617240823884007241076",
                ".B639.969K*AVKF5IA-TVWF7+9GYEI73IB", "23LVILBEU3UEA0LI2C07VH23M-HKG22ML8W", 0x9250u);
    check_radix("all_ff", "ffffffffffffffff", "36893488147419103231", "-U5E/F9LB-L+", "19I0Q$SJGHHIV", 0x97DFu);

    /* 2. Verify any full QRED-002 URLs passed on CLI (fed from qred-002-vectors.json!) */
    int checked_urls = 0;
    for (int i = 1; i < argc; i++) {
        uint8_t frame[8192];
        size_t flen = 0;
        qred_frame_info_t info;
        qred_status_t st = qred_inspect_url(argv[i], frame, sizeof(frame), &flen, &info);
        if (st != QRED_OK) {
            fprintf(stderr, "FAIL: URL #%d status=%d\n", i, (int)st);
            return 1;
        }
        assert(info.crc_valid == 1);
        checked_urls++;
    }

    printf("✅ C99 (qred.h / qred.c) conformance: radix + CRC16 + %d QRED-002 URL frames PASSED! (%s by %s)\n",
           checked_urls, QRED_STANDARD_PROTOCOL, QRED_STANDARD_AUTHOR);
    return 0;
}
