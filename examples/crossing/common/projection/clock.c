// @ref LLP 0049.017.014#chunk-contracts
#include <stdint.h>
#include <string.h>
#include <time.h>

typedef uint64_t (*Submit)(uint32_t, uint32_t *, uint32_t);
typedef uint64_t (*Rust)(uint32_t *, uint32_t, uint32_t);

static uint64_t now(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC_RAW, &ts);
    return (uint64_t)ts.tv_sec * 1000000000 + ts.tv_nsec;
}

// Charge input copy, exclusive call and consumption of every returned
// word to each supplier. Call through the correct native signature.
#define TRIAL(NAME, FUNC, EXPR) \
uint64_t NAME(FUNC fn, const uint32_t *src, uint32_t *dst, uint32_t n, \
              uint32_t cut, uint32_t loops, uint64_t *sum) { \
    uint64_t total = 0; \
    uint64_t start = now(); \
    for (uint32_t i = 0; i < loops; ++i) { \
        memcpy(dst, src, n * sizeof(*src)); \
        total += EXPR; \
        for (uint32_t j = 0; j < n; ++j) total += dst[j]; \
    } \
    *sum = total; \
    return now() - start; \
}

TRIAL(client, Submit, fn(cut, dst, n))
TRIAL(reference, Rust, fn(dst, n, cut))
