// @ref LLP 0049.017.014#chunk-contracts
// Run only on the two audited fixtures. A function is staged privately.
// Check both full destinations *after* the second call, including all tails.
#include "stage.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef uint32_t Stage(LaserSliceU32, LaserMutSliceU32, uint64_t *);
extern Stage wide_stage, split_stage;
static Stage *const variants[] = {portable_stage, wide_stage, split_stage};

static void require(int ok) {
    if (!ok) abort();
}

static void boundaries(Stage *stage) {
    _Alignas(8) uint32_t src[] = {0, 0xffffffff, 1, 0x80000000, 23, 42, 0, 17};
    uint32_t before[8];
    memcpy(before, src, sizeof src);
    for (unsigned n = 0; n <= 6; ++n) {
        for (unsigned cap = 0; cap <= 6; ++cap) {
            _Alignas(8) uint32_t dst[9], expected[9];
            memset(dst, 0x7e, sizeof dst);
            memcpy(expected, dst, sizeof dst);
            int ok = n <= cap && !(n & 1);
            if (ok) memcpy(expected+2, src+2, 4*n);
            uint64_t r = 17;
            require(stage((LaserSliceU32){src+2,n}, (LaserMutSliceU32){dst+2,cap}, &r) == 0);
            require(r == (uint64_t)ok && !memcmp(dst, expected, sizeof dst));
            require(!memcmp(before, src, sizeof src));
        }
    }
}

static void check_pair(uint32_t *src, uint32_t n) {
    size_t size = 4*(size_t)n;
    uint32_t *kept = malloc(2*size);
    uint32_t *left = malloc(size+19);
    uint32_t *right = malloc(size+3);
    require(kept && left && right);
    memcpy(kept, src, 2*size);
    for (unsigned i = 0; i < 3; ++i) {
        for (unsigned j = 0; j < 3; ++j) {
            memset(left, 13, size+19);
            memset(right, 26, size+3);
            uint64_t r = 17;
            require(variants[i]((LaserSliceU32){src,n}, (LaserMutSliceU32){left,n+4}, &r) == 0);
            require(r == 1);
            // A refusal must overwrite the old success in this very slot.
            require(variants[j]((LaserSliceU32){src+n,n}, (LaserMutSliceU32){right,n-1}, &r) == 0);
            require(r == 0 && !memcmp(left, kept, size));
            for (size_t k = 0; k < size+3; ++k) require(((unsigned char *)right)[k] == 26);
            require(variants[j]((LaserSliceU32){src+n,n}, (LaserMutSliceU32){right,n}, &r) == 0);
            require(r == 1);
            require(!memcmp(src, kept, 2*size));
            require(!memcmp(left, kept, size) && !memcmp(right, kept+n, size));
            for (unsigned k = 0; k < 19; ++k) require(((unsigned char *)left)[size+k] == 13);
            for (unsigned k = 0; k < 3; ++k) require(((unsigned char *)right)[size+k] == 26);
            require(fwrite(left, 1, size, stdout) == size);
            require(fwrite(right, 1, size, stdout) == size);
        }
    }
    free(right);
    free(left);
    free(kept);
}

int main(void) {
    for (unsigned i = 0; i < 3; ++i) boundaries(variants[i]);
    for (;;) {
        uint32_t rows;
        require(fread(&rows, sizeof rows, 1, stdin) == 1);
        if (!rows) break;
        require(rows <= 1000000);
        uint32_t *src = malloc(64*rows);
        require(src && fread(src, 64, rows, stdin) == rows);
        check_pair(src, 8*rows);
        free(src);
    }
    require(getchar() == EOF && !ferror(stdin));
    return fflush(stdout) != 0;
}
