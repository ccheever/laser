// `lookup` of best.lsrr in C, with the same sixteen at once, and each step asks early for the place that the next one reads.
#include "../forms.h"
static u32 place(const u64 *keys, u32 n, u64 key) {
    u32 at = 0;
    if (!n) return 0;
    while (n > 1) { u32 half = n / 2; at = keys[at + half - 1] < key ? at + half : at; n -= half; }
    return at + (keys[at] < key);
}
u64 lookup(const u64 *keys, u32 keys_len, const u64 *wanted, u32 wanted_len) {
    u64 sum = 0; u32 from = 0;
    for (; keys_len && wanted_len - from >= 16; from += 16) {
        const u64 *some = wanted + from; u32 at[16] = {0}, n = keys_len;
        while (n > 1) {
            u32 half = n / 2; n -= half;
            for (u32 k = 0; k < 16; k++) {
                u32 j = at[k] + half - 1; if (j >= keys_len) abort();
                at[k] = keys[j] < some[k] ? at[k] + half : at[k];
                if (n > 1) __builtin_prefetch(&keys[at[k] + n / 2 - 1]);
            }
        }
        for (u32 k = 0; k < 16; k++) { if (at[k] >= keys_len) abort(); sum += at[k] + (keys[at[k]] < some[k]); }
    }
    for (; from < wanted_len; from++) sum += place(keys, keys_len, wanted[from]);
    return sum;
}
