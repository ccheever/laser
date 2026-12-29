// The same loops as `scale` and `total` in ../bridge/rows.lsrr, as somebody would write them by hand: nothing is checked, and an address is all that
// goes in. `share.py` builds this with the flags that the library gets, as machine code and as WebAssembly.
#include <stdint.h>
#define OUT __attribute__((visibility("default")))
OUT void plain_scale(float *xs, uint32_t n, float by) {
    for (uint32_t i = 0; i < n; i++) xs[i] = xs[i] * by;
}
OUT double plain_total(const uint32_t *restrict price, const uint32_t *restrict qty, const uint8_t *restrict active, uint32_t n) {
    uint64_t sum = 0;
    for (uint32_t i = 0; i < n; i++)
        if (active[i]) sum += (uint64_t)price[i] * qty[i];
    return (double)sum;
}
// The same with what Laser looks for: does the sum fit?
OUT double careful_total(const uint32_t *restrict price, const uint32_t *restrict qty, const uint8_t *restrict active, uint32_t n) {
    uint64_t sum = 0;
    for (uint32_t i = 0; i < n; i++)
        if (active[i] && __builtin_add_overflow(sum, (uint64_t)price[i] * qty[i], &sum)) __builtin_trap();
    return (double)sum;
}
OUT double plain_divide(uint32_t a, uint32_t b) { return a / b; }
#ifdef __wasm__
OUT unsigned char room[1 << 24] __attribute__((aligned(16)));
#endif
