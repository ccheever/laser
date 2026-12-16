// Only transport. Length-prefixed Rust inputs and the byte representation
// already checked against those Rust answers are produced by compare.py.
#ifdef PACKED
#include "packed.h"
#define REGION (LaserMutSliceU8){(uint8_t *)words,16*cap}
#else
#include "route.h"
#define REGION (LaserMutSliceU32){words,4*cap}
#endif
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

int main(void) {
#if defined(PRIVATE_TESTS) || defined(SHARED_TESTS)
    bool ok;
#define TEST(name) if (laser_test_route_##name(&ok) || !ok) return 4
#endif
#ifdef SHARED_TESTS
    TEST(typed_check);
    TEST(typed_refused);
    TEST(typed_short_error);
    TEST(text_header);
    TEST(shared_index);
    TEST(shared_unchecked);
    TEST(shared_prefix);
#ifdef FAST
    return 0;
#endif
#endif
#ifdef PRIVATE_TESTS
    TEST(crease);
    TEST(latched_refusal);
    TEST(unpublished);
    TEST(observer);
    TEST(json_depth);
    TEST(read_depth);
    TEST(bad_image);
    TEST(short_location);
    TEST(capacity);
    TEST(value_guards);
    TEST(location_store);
    TEST(parse_refusals);
    TEST(json_edges);
    TEST(utf8_edges);
    TEST(invalid_root);
    TEST(owner_counter);
    TEST(empty_columns);
#endif
    const uint32_t cap = 1u << 21;
    uint8_t *src = malloc(cap), *dst = malloc(cap), *want = malloc(cap);
    uint32_t *words = calloc(4 * cap, sizeof(uint32_t));
    if (!src || !dst || !want || !words) return 2;
    uint32_t lens[2], count = 0;
    while (fread(lens, sizeof(uint32_t), 2, stdin) == 2) {
        if (lens[0] > cap || lens[1] > cap ||
            fread(src, 1, lens[0], stdin) != lens[0] ||
            fread(want, 1, lens[1], stdin) != lens[1]) return 3;
        uint32_t n = 0;
        uint32_t st = laser_route_run((LaserSliceU8){src,lens[0]},
            (LaserMutSliceU8){dst,cap}, REGION, &n);
        if (st || n != lens[1] || memcmp(dst, want, n)) {
            fprintf(stderr,"mismatch vector %u, status %u\n", count, st);
            return 1;
        }
        count++;
    }
    free(src);
    free(dst);
    free(want);
    free(words);
    #ifdef PACKED
    printf("%u packed responses matched\n", count);
#else
    printf("%u forced responses matched\n", count);
#endif
    return !count;
}
