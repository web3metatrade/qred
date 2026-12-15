/**
 * Test linking C directly against Rust-compiled `libqred_core.a`
 */
#include "qred_ffi.h"
#include <assert.h>
#include <stdio.h>
#include <string.h>

int main(int argc, char **argv) {
    const uint8_t msg[] = "QRED-002 by Alex Patrut";
    char b43[128];
    size_t b43_len = 0;
    assert(qred_rs_encode_base43(msg, sizeof(msg) - 1, b43, sizeof(b43), &b43_len) == 0);
    assert(strcmp(b43, ".B639.969K*AVKF5IA-TVWF7+9GYEI73IB") == 0);
    assert(qred_rs_crc16_ccitt(msg, sizeof(msg) - 1) == 0x9250u);

    uint8_t dec[128];
    size_t dec_len = 0;
    assert(qred_rs_decode_base43(b43, b43_len, dec, sizeof(dec), &dec_len) == 0);
    assert(dec_len == sizeof(msg) - 1 && memcmp(dec, msg, dec_len) == 0);

    int urls_ok = 0;
    for (int i = 1; i < argc; i++) {
        QredFfiInfo info;
        assert(qred_rs_inspect_url(argv[i], &info) == 0);
        assert(info.crc_valid == 1);
        assert(strlen(info.doc_hash_hex) == 64);
        urls_ok++;
    }
    printf("✅ C linked against Rust libqred_core.a: QR-B43 + CRC16 + %d QRED-002 URLs PASSED!\n", urls_ok);
    return 0;
}
