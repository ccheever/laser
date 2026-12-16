// Drive the generated projection ABI over one raw Cargo.lock.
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
    uint8_t *raw = malloc(n), *text = calloc(n, 1), *dst = malloc(4 * n);
    uint32_t *e = calloc(words, sizeof(*e));
    assert(raw && text && dst && e && fread(raw, 1, n, f) == n);
    fclose(f);
    LaserMutSliceU32 events = {e, words};
    LaserSliceU8 strings = {text, n};
    int64_t used = 0;
    assert(!laser_base_toml_sorted((LaserSliceU8){raw, n}, events,
                                   (LaserMutSliceU8){text, n}, &used));
    assert(used > 0 && used <= words);
    events.len = (uint32_t)used;
    uint32_t packages = 0;
    assert(!laser_at_lock_project_common(events, strings, &packages));
    assert(packages && packages + 10 < events.len);
    uint32_t node = 0, remaining = e[packages + 8];
    do {
        if (node) {
            AtLockRecord record;
            assert(remaining && node + 11 < events.len);
            --remaining;
            assert(!laser_at_lock_project_package(events, strings, node, &record));
            assert(record.status == 0 && record.name && record.version);
        }
        int64_t length = 0;
        assert(!laser_at_lock_document((LaserSliceU32){e, events.len}, strings,
                                       node, (LaserMutSliceU8){dst, 4 * n}, &length));
        assert(length >= 0 && length <= 4 * n);
        for (unsigned shift = 0; shift < 32; shift += 8)
            assert(putchar((int)((length >> shift) & 255)) != EOF);
        assert(fwrite(dst, 1, (size_t)length, stdout) == (size_t)length);
        node = node ? e[node + 11] : e[packages + 10];
    } while (node);
    assert(!remaining);
    free(raw);
    free(text);
    free(dst);
    free(e);
    return 0;
}
