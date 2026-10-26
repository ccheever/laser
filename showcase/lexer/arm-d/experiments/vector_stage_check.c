// @ref LLP 0002.003#115-for-ccheever — differential evidence for the experimental words, not a proof.
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "vector-stage-offsets.h"

extern const unsigned char ir_vector_class[];
static int letter(unsigned c) { return (c|32)-97 < 26; }

int main(void) {
    _Alignas(16) unsigned char frames[25904], src[1024+64];
    size_t count = 0;
    uint64_t state = 0x123456789abcdef;
    for (unsigned trial = 0; trial < 1024; ++trial) {
        size_t n = 1+trial%1024;
        for (size_t i = 0; i < n; ++i) {
            state ^= state<<13; state ^= state>>7; state ^= state<<17;
            // Both arbitrary bytes and the scanner's common alphabet.
            const unsigned char alphabet[] = "abZ_09- \t\n\"\\";
            src[i] = trial&1 ? (unsigned char)state : alphabet[state%(sizeof(alphabet)-1)];
        }
        memset(src+n, 10, 64);
        uint64_t base = (uintptr_t)src, length = n+64, invalid = UINT64_MAX;
        memcpy(frames+SRC_OFFSET, &base, 8);
        memcpy(frames+SRC_OFFSET+8, &length, 8);
        memcpy(frames+CACHE_OFFSET, &invalid, 8);
        // Reverse traversals exercise replacement and cache hits separately.
        for (size_t k = 0; k < n; ++k) {
            uint64_t p = trial&2 ? n-k-1 : k;
            memcpy(frames+P_OFFSET, &p, 8);
            register void *frame_reg __asm__("x6") = frames;
            register const void *entry_reg __asm__("x16") = ir_vector_class;
            __asm__ volatile("blr x16" : "+r"(frame_reg), "+r"(entry_reg) : :
                "x0", "x1", "x2", "x3", "x4", "x5", "x8", "x17", "x30",
                "v0", "v1", "v2", "v3", "v4", "v5", "v6", "v7",
                "v16", "v17", "v18", "v19", "v20", "v21", "v22", "v23",
                "v24", "v25", "v26", "v27", "cc", "memory");
            uint64_t expected[5] = {0};
            size_t start = p&~(size_t)15;
            for (size_t i = 0; i < 16; ++i) {
                unsigned c = src[start+i], next = src[start+i+1];
                int d = c-48 < 10;
                int tests[] = {letter(c)||d||c=='_'||(c=='-'&&letter(next)),
                               d, c==' '||c=='\t', c=='"'||c=='\\', c=='\n'};
                for (size_t j = 0; j < 5; ++j) if (tests[j]) expected[j] |= UINT64_C(15)<<(4*i);
            }
            for (size_t j = 0; j < 5; ++j) {
                uint64_t got;
                memcpy(&got, frames+RESULT_OFFSET+8*j, 8);
                if (got != expected[j]) {
                    fprintf(stderr, "trial=%u n=%zu p=%llu mask=%zu: %llx != %llx\n",
                            trial, n, p, j, got, expected[j]);
                    return 1;
                }
            }
            ++count;
        }
    }
    printf("%zu classifier calls / %zu masks equal scalar predicates\n", count, 5*count);
    return 0;
}
