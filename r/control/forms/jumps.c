// The interpreter of best.lsrr as functions that jump to each other, with the same checks. What a program needs all the
// time stays in registers, because Clang hands it over in the same ones every time: LLP 0065.002.006.
#include <stdbool.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
typedef uint8_t u8; typedef uint32_t u32; typedef uint64_t u64; typedef int64_t i64;
#define STATE const u32 *code, u64 n, i64 *memory, u64 m, i64 *r, u64 at, u64 w
#define NOW code, n, memory, m, r, at, w
typedef __attribute__((preserve_none)) i64 Step(STATE);
static Step *const steps[256];
#define NEXT do { if (__builtin_expect(at >= n, 0)) return -1; w = code[at++]; __attribute__((musttail)) return steps[w & 255](NOW); } while (0)
#define STEP(name) static __attribute__((preserve_none)) i64 name(STATE)
// The processor shall guess this one. Clang would work out both ways and choose, and then the next step has to wait for it.
#define GUESS(c) ({ bool c_ = (c); __asm__ volatile("" : "+r"(at)); c_; })
#define A r[w >> 8 & 255]
#define B r[w >> 16 & 255]
#define C r[w >> 24]
STEP(halt) { return A; }
STEP(number) { A = w >> 16; NEXT; }
STEP(move) { A = B; NEXT; }
STEP(add) { A = (u64)B + (u64)C; NEXT; }
STEP(sub) { A = (u64)B - (u64)C; NEXT; }
STEP(mul) { A = (u64)B * (u64)C; NEXT; }
STEP(rem_) { if (C <= 0) return -2; A = B % C; NEXT; }
STEP(half) { A = B >> (w >> 24 & 63); NEXT; }
STEP(less) { if (!GUESS(A < B)) NEXT; at = (u32)(at + (i64)(int8_t)(w >> 24)); NEXT; }
STEP(same) { if (!GUESS(A == B)) NEXT; at = (u32)(at + (i64)(int8_t)(w >> 24)); NEXT; }
STEP(jump) { at = w >> 16; NEXT; }
STEP(load) { u64 k = B; if (k >= m) return -3; A = memory[k]; NEXT; }
STEP(store) { u64 k = B; if (k >= m) return -3; memory[k] = A; NEXT; }
static __attribute__((noinline)) bool put(i64 *memory, u64 m, i64 from, i64 to, i64 x) {
    if (from < 0 || to < from || to > (i64)m) return 0;
    for (i64 i = from; i < to; i++) memory[i] = x;
    return 1;
}
STEP(fill) { if (!put(memory, m, A, B, C)) return -3; NEXT; }
STEP(none) { return -4; }
static Step *const steps[256] = { halt, number, move, add, sub, mul, rem_, half, less, same, jump, load, store, fill, [14 ... 255] = none };
i64 machine(const u32 *code, u32 n_, i64 *memory, u32 m) {
    i64 r[256]; u64 at = 0, w = 0, n = n_;
    memset(r, 0, sizeof r);
    if (!n) return -1;
    w = code[at++];
    return steps[w & 255](NOW);
}
