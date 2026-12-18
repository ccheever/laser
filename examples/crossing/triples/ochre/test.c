#include <assert.h>
#include <stdio.h>
#include <native/patch.h>
#include <native/client.h>
#include <basic/patch.h>
#include <basic/client.h>
#include <fixed/patch.h>
#include <fixed/client.h>

static void check(LaserSliceU32 a, LaserSliceU32 b) {
    uint64_t status = a.len != b.len || a.len % 3 != 0 ? 4 : 0;
    __uint128_t sum = 0, score = 0;
    if (!status) {
        for (uint32_t i = 0; i < a.len; ++i) {
            __uint128_t v = (__uint128_t)a.ptr[i] * b.ptr[i];
            sum += v;
            score += (i < 3 ? 4 : 1) * v;
        }
    }
#define CHECK(prefix, fn, expected) do { \
    prefix##_k_pair_##fn got = prefix##_value_##fn(a, b); \
    assert(got.status == status && got.value == (uint64_t)(expected)); \
} while (0)
    CHECK(ochre, plain, sum);
    CHECK(ochre, score, score);
    CHECK(basic, plain, sum);
    CHECK(basic, score, score);
    CHECK(fixed, plain, sum);
    CHECK(fixed, score, score);
#undef CHECK
}

int main(void) {
    enum { capacity = 32768 * 3 + 3 };
    uint32_t a[capacity], b[capacity], left[capacity], right[capacity];
    for (uint32_t i = 0; i < capacity; ++i) {
        left[i] = a[i] = i < 3 ? UINT32_MAX : 0xde9bc461u * i;
        right[i] = b[i] = i < 3 ? UINT32_MAX : 0x817af24du * ~i;
    }
    check((LaserSliceU32){0}, (LaserSliceU32){0});
    for (uint32_t n = 0; n <= 1024; ++n) {
        LaserSliceU32 x = {n ? a : NULL, n};
        check(x, (LaserSliceU32){b, n});
        check(x, x);
        check(x, (LaserSliceU32){a+1, n});
        check((LaserSliceU32){a+2, n}, x);
        check(x, (LaserSliceU32){b, n+1});
        check((LaserSliceU32){b, n+3}, x);
    }
    const uint32_t triples[] = {1, 17, 341, 4096, 32768};
    for (unsigned i = 0; i < sizeof(triples)/sizeof(*triples); ++i) {
        uint32_t n = triples[i] * 3;
        check((LaserSliceU32){a+3,n}, (LaserSliceU32){b+3,n});
        check((LaserSliceU32){a+3,n}, (LaserSliceU32){a,n});
    }
    for (uint32_t i = 0; i < capacity; ++i)
        assert(left[i] == a[i] && right[i] == b[i]);
    puts("6161 slice pairs passed for both exports of all three variants");
}
