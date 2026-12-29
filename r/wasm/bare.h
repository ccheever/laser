// The end of a library for `--target wasm32`: nobody is there who would have these. Nothing of it is seen from outside, and what isn't used is left out.
#define JS_ONE static
#pragma clang attribute push(__attribute__((visibility("hidden"))), apply_to = function)
#include "wasm_own.h"
void *realloc(void *p, size_t bytes) { return js_realloc_(p, bytes); }
void *malloc(size_t bytes) { return js_realloc_(0, bytes); }
void free(void *p) { if (p) js_back_((JsFree *)p - 2); }

// What is left of |a| when |b| is taken away as often as it fits: bit by bit, so nothing is rounded.
static f64 rem_(f64 a, f64 b) {
    u64 x, y, sign, top = 1ull << 52;
    memcpy(&x, &a, 8), memcpy(&y, &b, 8);
    sign = x >> 63 << 63, x ^= sign, y &= ~0ull >> 1;
    if (!y || x >= 0x7ffull << 52 || y > 0x7ffull << 52) return (a * b) / (a * b);
    if (x < y) return a;
    int i = (int)(x >> 52), k = (int)(y >> 52);
    if (i) x = x & (top - 1) | top; else for (i = 1; !(x & top); i--) x <<= 1;
    if (k) y = y & (top - 1) | top; else for (k = 1; !(y & top); k--) y <<= 1;
    for (; i > k; i--) x = (x >= y ? x - y : x) << 1;
    if (x >= y) x -= y;
    if (!x) return sign ? -0.0 : 0.0;
    for (; !(x & top); i--) x <<= 1;
    x = i > 0 ? x - top | (u64)i << 52 : x >> (1 - i);
    x |= sign;
    memcpy(&a, &x, 8);
    return a;
}
f64 fmod(f64 a, f64 b) { return rem_(a, b); }
f32 fmodf(f32 a, f32 b) { return (f32)rem_(a, b); }         // which is exact: what is left of an f32 by an f32 is one again. Of `(f32)fmod(a, b)` clang would make a call to `fmodf`
#pragma clang attribute pop
