/* clang -I $OUT 05-slice-i64-driver.c $OUT/05-slice-i64-export.c -o $OUT/driver && $OUT/driver -> status=0 first=251 expected=-5.
   Passes a pointer to i64 elements and an element count, as the generated Rust binding does. */
#include <stdint.h>
#include <stdio.h>
#include "05-slice-i64-export.h"

int main(void) {
    int64_t keys[2] = { -5, 1000 };
    int64_t out = 0;
    LaserSliceU8 s;
    s.ptr = (const uint8_t *)keys;
    s.len = 2u;
    uint32_t status = laser_sk_first(s, &out);
    printf("status=%u first=%lld expected=%lld\n", status, (long long)out, (long long)keys[0]);
    return 0;
}
