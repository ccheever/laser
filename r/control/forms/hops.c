// The bytecode loop of chosen.lsrr as functions that jump to each other, step for step with the same checks: does it take a
// word for jumps after all, or is a jump in each arm enough? Rule 3 of LLP 0065.002.006. `ONE` makes one function of them,
// in which every step ends in a computed jump of its own, and `CALLS` calls for each fraction, as R has to.
#include <stdbool.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
typedef uint8_t u8; typedef uint16_t u16; typedef uint32_t u32; typedef uint64_t u64; typedef int64_t i64; typedef int32_t i32;
#define RARE(c) __builtin_expect(!!(c), 0)
#ifdef CALLS
#define MATHS __attribute__((noinline))
#else
#define MATHS inline __attribute__((always_inline))
#endif
static double real(u64 x) { double d; memcpy(&d, &x, 8); return d; }
static u64 bits(double d) { u64 x; memcpy(&x, &d, 8); return d == d ? x : 0x7ff8000000000000u; }
static MATHS u64 plus(u64 a, u64 b) { return bits(real(a) + real(b)); }
static MATHS u64 minus(u64 a, u64 b) { return bits(real(a) - real(b)); }
static MATHS u64 times(u64 a, u64 b) { return bits(real(a) * real(b)); }
static MATHS bool below(u64 a, u64 b) { return real(a) < real(b); }
static MATHS u64 number(i32 x) { return bits(x); }
static bool counts(u64 x) { return x < 0xfff9000000000000u; }
static u32 lowest(u64 x) {
    u32 e = x >> 52 & 2047;
    if (e < 1023 || e > 1075 + 31) return 0;
    u64 m = (x & 0xfffffffffffff) | 0x10000000000000;
    u32 w = e <= 1075 ? m >> (1075 - e) : m << (e - 1075);
    return x >> 63 ? -w : w;
}
static bool whole(u64 x, u64 *k) {
    u32 e = x >> 52;
    if (!x) return *k = 0, 1;
    if (e < 1023 || e >= 1023 + 31) return 0;
    u64 m = (x & 0xfffffffffffff) | 0x10000000000000;
    return *k = m >> (1075 - e), !(m & ((1ull << (1075 - e)) - 1));
}
static bool unpacked(u32 w, u64 *v) {
    if ((w & 7) == 4) return *v = number((i32)w >> 3), 1;
    return *v = 0xfffe000000000000u | w, !(w & 7);
}
#define STATE const u8 *code, u64 n, u64 *regs, u64 many, const u32 *heap, u64 words, const u32 *ics, u64 caches, u64 at, u64 left, u64 *out
#define NOW code, n, regs, many, heap, words, ics, caches, at, left, out
#define AT(p, n, k) (*({ u64 k_ = (k); if (RARE(k_ >= (n))) abort(); &(p)[k_]; }))
#define HAS(k) if (RARE(at + (k) > n)) abort()          // once for all that a step reads of itself
#define R(k) AT(regs, many, code[at + (k)])
#define OVER(status, value) do { out[0] = (value), out[1] = at, out[2] = (u32)left; return (status); } while (0)
#define BOTH(a, b) if (RARE(!counts(a) || !counts(b))) OVER(2, 0)
#define FUEL if (RARE(!(u32)left)) OVER(1, 0)
// Whoever goes back pays for it.
#define JUMP(k) do { i16 f_; memcpy(&f_, code + at + (k), 2); i64 to_ = (i64)at + f_; if (RARE(to_ < 0)) abort(); if (to_ <= (i64)at) { if (RARE(!left)) abort(); left--; } at = to_; FUEL; NEXT; } while (0)
#define CELL(x, kind) ({ u64 x_ = (x), c_ = (u32)x_ / 4; if (RARE(x_ >> 48 != 0xfffe)) OVER(2, 0); if (RARE((AT(heap, words, c_) & 255) != (kind))) OVER(2, 0); c_; })
#define MATH(name, f) STEP(name) { HAS(4); u64 a = R(2), b = R(3); BOTH(a, b); R(1) = f(a, b); at += 4; NEXT; }
typedef int16_t i16;
#define TABLE [0 ... 255] = TO(unknown), [0] = TO(ret), [2] = TO(mov), [8] = TO(load), [0x11] = TO(add), [0x13] = TO(sub), [0x15] = TO(mul), \
    [0x23] = TO(add_imm), [0x24] = TO(and_imm), [0x30] = TO(jmp), [0x35] = TO(jless), [0x39] = TO(inc_jless), [0x42] = TO(get_prop), [0x46] = TO(get_elem)
#define RUN u32 run(const u8 *code, u32 n, u64 *regs, u32 many, const u32 *heap, u32 words, const u32 *ics, u32 caches, u32 fuel, u64 *out, u32 three)
#ifdef ONE
#define TO(name) &&name
#define STEP(name) name:
// Without a mark of its own in each step, Clang makes one jump of them all.
#define NEXT_(k) do { u64 w_ = AT(code, n, at); __asm__ volatile("; " #k : "+r"(w_)); goto *steps[w_]; } while (0)
#define NEXT__(k) NEXT_(k)
#define NEXT NEXT__(__COUNTER__)
RUN {
    static const void *const steps[256] = { TABLE };
    u64 at = 0, left = fuel;
    if (three < 3) abort();
    NEXT;
#else
#define TO(name) name
#define STEP(name) static __attribute__((preserve_none)) u32 name(STATE)
typedef __attribute__((preserve_none)) u32 Step(STATE);
static Step *const steps[256];
#define NEXT __attribute__((musttail)) return steps[AT(code, n, at)](NOW)
#endif
STEP(ret) { HAS(2); OVER(0, R(1)); }
STEP(mov) { HAS(3); R(1) = R(2); at += 3; NEXT; }
STEP(load) { HAS(3); R(1) = number((int8_t)code[at + 2]); at += 3; NEXT; }
MATH(add, plus) MATH(sub, minus) MATH(mul, times)
STEP(add_imm) { HAS(4); u64 a = R(2); BOTH(a, 0); R(1) = plus(a, number((int8_t)code[at + 3])); at += 4; NEXT; }
STEP(and_imm) { HAS(4); u64 a = R(2); BOTH(a, 0); R(1) = number((i32)(lowest(a) & (u32)(int8_t)code[at + 3])); at += 4; NEXT; }
STEP(jmp) { HAS(3); JUMP(1); }
STEP(jless) { HAS(3); u64 a = R(1), b = R(2); BOTH(a, b); if (below(a, b)) { HAS(5); JUMP(3); } at += 5; FUEL; NEXT; }
STEP(inc_jless) { HAS(3); u64 a = R(1), b = R(2); BOTH(a, b); a = R(1) = plus(a, number(1)); if (below(a, b)) { HAS(5); JUMP(3); } at += 5; FUEL; NEXT; }
STEP(get_prop) {
    HAS(6);
    u64 o = CELL(R(2), 2), e = 16 * code[at + 5], end = e + 16, v; u32 shape = AT(heap, words, o + 1);
    while (AT(ics, caches, e) != shape) if (RARE((e += 4) == end)) OVER(2, 0);
    u32 slot = AT(ics, caches, e + 2);
    if (RARE((AT(ics, caches, e + 3) & 255) != 1 || slot >= heap[o] >> 16)) OVER(2, 0);
    if (RARE(!unpacked(AT(heap, words, o + 4 + slot), &v))) OVER(2, 0);
    R(1) = v; at += 6; NEXT;
}
STEP(get_elem) {
    HAS(4);
    u64 o = CELL(R(2), 5), index = R(3), k, v;
    if (RARE(heap[o] >> 16 == 0 || !counts(index) || !whole(index, &k))) OVER(2, 0);
    u64 store = AT(heap, words, o + 3) / 4;
    if (RARE(k >= AT(heap, words, o + 1) || k >= AT(heap, words, store + 2))) OVER(2, 0);
    if (RARE(!unpacked(AT(heap, words, store + 4 + k), &v))) OVER(2, 0);
    R(1) = v; at += 4; NEXT;
}
STEP(unknown) { OVER(3, 0); }
#ifdef ONE
}
#else
static Step *const steps[256] = { TABLE };
RUN {
    if (!n || three < 3) abort();
    return steps[code[0]](code, n, regs, many, heap, words, ics, caches, 0, fuel, out);
}
#endif
