// @ref LLP 0049.013.000#revision — shifts and one bin at a time,
// independent of packed masks, lowering and the modeled words.
#include <assert.h>
#include <stdint.h>
#include "hot/entry.h"
#include "plain/entry.h"

static uint64_t bins(unsigned width, uint64_t seed, uint64_t samples) {
    uint64_t mask = (UINT64_C(1) << width) - 1;
    uint64_t pair = (mask << width) | mask;
    uint64_t result = 0;
    for (unsigned i = 0; i < 64; i += 2*width) {
        uint64_t a = (samples >> i) & mask;
        uint64_t b = (samples >> (i+width)) & mask;
        result |= (((seed >> i) + a + b) & pair) << i;
    }
    return result;
}
static void check(uint64_t a, uint64_t b, uint64_t c, uint64_t d) {
    uint64_t x, y;
#define VERIFY(op, want, ...) do { \
    assert(!hot_##op(__VA_ARGS__, &x)); \
    assert(!plain_##op(__VA_ARGS__, &y)); \
    assert(x == (want) && y == x); \
} while (0)
    VERIFY(high8, bins(8,b,d), a,b,c,d);
    VERIFY(high16, bins(16,b,d), a,b,c,d);
    VERIFY(high32, bins(32,b,d), a,b,c,d);
    VERIFY(low8, bins(8,a,a), a,b);
    VERIFY(low16, bins(16,a,a), a,b);
    VERIFY(low32, bins(32,a,a), a,b);
    VERIFY(all32, (a>>32)+(b>>32)+(uint32_t)a+(uint32_t)b, a,b);
    uint64_t sum = 0;
    for (unsigned j = 0; j < 64; j += 8) sum += (uint8_t)(b>>j);
    VERIFY(reduce, sum, a,b);
    uint64_t both = ((a>>32)+(c>>32))<<32 | (uint32_t)(a+c);
    VERIFY(mix, both+c, a,b,c,d);
    VERIFY(addHigh, b+d, a,b,c,d);
    uint64_t half = 0;
    for (unsigned j = 0; j < 64; j += 16) {
        half += (uint16_t)((a>>j)+(c>>j));
        half += (uint16_t)((b>>j)+(d>>j));
    }
    VERIFY(both16, half, a,b,c,d);
}
int main(void) {
    check(0,0,0,0);
    check(UINT64_MAX,UINT64_MAX,UINT64_MAX,UINT64_MAX);
    for (uint64_t i = 0; i <= UINT16_MAX; i++) {
        uint64_t v = i*UINT64_C(6364136223846793005)+1;
        for (unsigned j = 0; j < 64; j += 16) {
            uint64_t input = (v & ~(UINT64_C(65535)<<j)) | (i<<j);
            check(input, ~v, v, input);
            check(~input, UINT64_MAX, v, input);
        }
    }
}
