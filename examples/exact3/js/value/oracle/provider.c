#include "provider.h"
#include "value.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static uint32_t word(void) {
    uint8_t b[4];
    if (fread(b, 1, 4, stdin) != 4) exit(2);
    return b[0] | (b[1]<<8) | (b[2]<<16) | ((uint32_t)b[3]<<24);
}

static LaserSliceU8 part(void) {
    uint32_t n = word();
    uint8_t *p = malloc(n ? n : 1);
    if (!p || fread(p, 1, n, stdin) != n) exit(2);
    return (LaserSliceU8){p, n};
}

int main(void) {
    bool ok = false;
    if (laser_test_provider_private(&ok) || !ok) return 1;
    unsigned cases = 0;
    for (int op; (op=getchar()) != EOF; ) {
        uint32_t root = word(), n = word(), status = word();
        uint64_t expect = ((uint64_t)status<<32) | n;
        LaserSliceU8 spec = part(), s = part(), want = part();
        if (n != want.len) return 2;
        uint8_t *out = malloc(n+1);
        if (!out) return 2;
        ++cases;
        for (unsigned short_by=0; short_by<=1 && short_by<=n; ++short_by) {
            memset(out, 90, n+1);
            uint64_t got = 0;
            LaserMutSliceU8 dst = {out, n-short_by};
            if (laser_jv_provider(op, root, spec, s, dst, &got) || got != expect ||
                (!short_by && memcmp(out, want.ptr, n))) {
                fprintf(stderr, "provider record %u op %d failed\n", cases, op);
                return 1;
            }
            for (uint32_t i=short_by ? 0 : n; i<=n; ++i)
                if (out[i]!=90) return 1;
        }
        free((void *)spec.ptr);
        free((void *)s.ptr);
        free((void *)want.ptr);
        free(out);
    }
    if (!cases || ferror(stdin)) return 2;
    printf("%u provider vectors\n",cases);
    return 0;
}
