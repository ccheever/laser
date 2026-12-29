// The interpreter of guess.lsrr as one function in which every step ends in a computed jump of its own. The control for
// jumps.c, as the panel asked: does it take functions that jump, or is this enough? LLP 0065.002.006.
#include <stdbool.h>
#include <stdint.h>
#include <string.h>
typedef uint8_t u8; typedef uint32_t u32; typedef uint64_t u64; typedef int64_t i64;
// Without a mark of its own in each step, Clang makes one jump of them all.
#define NEXT_(k) do { if (__builtin_expect(at >= n, 0)) return -1; w = code[at++]; __asm__ volatile("; " #k : "+r"(w)); goto *steps[w & 255]; } while (0)
#define NEXT__(k) NEXT_(k)
#define NEXT NEXT__(__COUNTER__)
#define GUESS(c) ({ bool c_ = (c); __asm__ volatile("" : "+r"(at)); c_; })
#define A r[w >> 8 & 255]
#define B r[w >> 16 & 255]
#define C r[w >> 24]
static __attribute__((noinline)) bool put(i64 *memory, u64 m, i64 from, i64 to, i64 x) {
    if (from < 0 || to < from || to > (i64)m) return 0;
    for (i64 i = from; i < to; i++) memory[i] = x;
    return 1;
}
i64 machine(const u32 *code, u32 n_, i64 *memory, u32 m) {
    static const void *const steps[256] = { &&halt, &&number, &&move, &&add, &&sub, &&mul, &&rem, &&half, &&less, &&same, &&jump, &&load, &&store, &&fill, [14 ... 255] = &&none };
    i64 r[256]; u64 at = 0, n = n_; u32 w;
    memset(r, 0, sizeof r);
    NEXT;
halt: return A;
number: A = w >> 16; NEXT;
move: A = B; NEXT;
add: A = (u64)B + (u64)C; NEXT;
sub: A = (u64)B - (u64)C; NEXT;
mul: A = (u64)B * (u64)C; NEXT;
rem: if (C <= 0) return -2; A = B % C; NEXT;
half: A = B >> (w >> 24 & 63); NEXT;
less: if (!GUESS(A < B)) NEXT; at = (u32)(at + (i64)(int8_t)(w >> 24)); NEXT;
same: if (!GUESS(A == B)) NEXT; at = (u32)(at + (i64)(int8_t)(w >> 24)); NEXT;
jump: at = w >> 16; NEXT;
load: { u64 k = B; if (k >= m) return -3; A = memory[k]; NEXT; }
store: { u64 k = B; if (k >= m) return -3; memory[k] = A; NEXT; }
fill: if (!put(memory, m, A, B, C)) return -3; NEXT;
none: return -4;
}
