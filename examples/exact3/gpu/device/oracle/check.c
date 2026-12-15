#include "device.h"
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static uint32_t words[2000000];
static uint8_t bytes[512000], temp[32768];
static LaserSliceU8 load(const char *file) {
    FILE *f = fopen(file, "rb");
    assert(f && !fseek(f, 0, SEEK_END));
    long n = ftell(f);
    assert(n > 0 && n <= UINT32_MAX);
    rewind(f);
    uint8_t *p = malloc(n);
    assert(p && fread(p, 1, n, f) == (size_t)n);
    fclose(f);
    return (LaserSliceU8){p, n};
}
int main(void) {
    LaserMutSliceU32 w = {words, 2000000};
    LaserMutSliceU8 out = {bytes, sizeof bytes};
    LaserMutSliceU8 buf = {temp, sizeof temp};
    uint32_t result = 0;
    const char *files[] = {"ring/frame-schema.mjs", "ring/reply-schema.mjs", "ring/tests/frame-cases.hex"};
    for (unsigned i = 0; i < 3; i++) {
        LaserSliceU8 expected = load(files[i]);
        assert(!laser_gd_file_bytes(w, buf, out, i+1, &result));
        int differs = result != expected.len || memcmp(expected.ptr, out.ptr, result);
        free((void*)expected.ptr);
        if (differs) {
            printf("%s mismatch\n", files[i]);
            return 3;
        }
    }
    for (unsigned i = 0; i < 2; i++) {
        const char *path = i ? "sessions" : "vectors";
        LaserSliceU8 data = load(path);
        uint32_t trap = i ? laser_gd_sessions(w, out, data, &result)
                          : laser_gd_replay(w, out, data, &result);
        free((void*)data.ptr);
        assert(!trap);
        if (result) {
            printf("%s mismatch at %u\n", path, result);
            return 3;
        }
    }
    LaserSliceU8 sets = load("native-examples");
    uint32_t trap = laser_gd_example_sets(w, buf, sets, &result);
    free((void*)sets.ptr);
    assert(!trap);
    if (result) {
        printf("native-examples mismatch at %u\n", result);
        return 3;
    }
    puts("all vectors, sessions and schemas agree");
    return 0;
}
