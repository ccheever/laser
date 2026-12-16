// Drive the generated root manifest ABI on bytes from the reference checkout.
#include "apple_join.h"
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>

int main(int argc, char **argv) {
    assert(argc == 2);
    FILE *f = fopen(argv[1], "rb");
    assert(f && !fseek(f, 0, SEEK_END));
    long size = ftell(f);
    assert(size > 0 && size < (UINT32_MAX / 16) - 2);
    rewind(f);
    uint32_t n = (uint32_t)size, words = 16 * (n + 2);
    uint8_t *raw = malloc(n), *text = calloc(n + 512, 1), *dst = malloc(4 * n + 512);
    uint32_t *e = calloc(words, sizeof(*e));
    assert(raw && text && dst && e && fread(raw, 1, n, f) == n);
    fclose(f);
    int64_t length = 0;
    assert(!laser_at_catalogue_manifest((LaserSliceU8){raw, n},
                                       (LaserMutSliceU32){e, words},
                                       (LaserMutSliceU8){text, n + 512},
                                       (LaserMutSliceU8){dst, 4 * n + 512}, &length));
    size_t used = (size_t)llabs(length);
    assert(used <= 4 * n + 512);
    assert(putchar(length < 0) != EOF);
    assert(fwrite(dst, 1, used, stdout) == used);
    free(dst);
    free(e);
    free(text);
    free(raw);
    return 0;
}
