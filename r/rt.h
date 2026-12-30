// What every program stands on: words, the checks on them, and `stops`.
#ifdef __clang__
#pragma clang fp contract(off)                             // who compiles this C may not say it, and each operation is rounded by itself
#endif
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#ifndef REALS
#define REALS                                                // the numbers with a fraction that a program has in its text
#endif
typedef uint8_t u8; typedef uint16_t u16; typedef uint32_t u32; typedef uint64_t u64;
typedef int8_t i8; typedef int16_t i16; typedef int32_t i32; typedef int64_t i64;
typedef float f32; typedef double f64;
// The same words where they need not be where C wants them.
#define ANYWHERE(t) typedef t __attribute__((aligned(1), may_alias)) t##_;
ANYWHERE(u8) ANYWHERE(u16) ANYWHERE(u32) ANYWHERE(u64) ANYWHERE(i8) ANYWHERE(i16) ANYWHERE(i32) ANYWHERE(i64) ANYWHERE(f32) ANYWHERE(f64)
#define WHY(t, x) ((__typeof__(((t *)0)->why))(x).why)       // why x failed, for a result of this type. That is a u64 where it has a register of its own, and then nothing is cut off
typedef struct { u32 spent; } Luck;
#define DONE 0xffffffffu
#ifdef NOTES                                                // `build --notes`: what `note` says goes where messages go
static int era, showing = 1;
#define printf(...) fprintf(stderr, __VA_ARGS__)
#undef putchar
#define putchar(c) fputc(c, stderr)
#else
#ifdef LOOK_LEADS                                            // leads.py asks what a library does, and that never shows anything
static int era; enum { showing };
#else
static int era, showing;                                    // era: how deep we are in the version before this one
#endif
#endif
#define PLACE "%s:%d"
#ifdef LONG                                                 // a file with more than 65,536 lines has several numbers in a row, and all but the first name begin with a 1
#define PLACE_OF(at) &files[(at) >> 16 & 255][files[(at) >> 16 & 255][0] == 1], ({ u32 at_ = (at), k_ = at_ >> 16 & 255, l_ = at_ & 65535; while (files[k_][0] == 1) k_--, l_ += 65536; l_; })
#else
#define PLACE_OF(at) files[(at) >> 16 & 255], (at) & 65535
#endif
#ifdef TRIED                                                // `build --tried`: `poison` closes
#include "tried.h"
#else
#define TOLD() ((void)0)
#endif
static __attribute__((unused)) u64 salt_;                   // `same_items` compares sums of hashes. Nobody can make two lists for a number that is another one in each process
#ifdef PROVE
u64 nondet_u64(void);
static inline void stops(int code) { __CPROVER_assert(era > 0, "a check"); __CPROVER_assume(0); }
#elif defined SHIP
// What a check says. One at a door also says which of the things it was handed, see EIGHT in names.py: DOORS has the names of up to eight for each door.
#define WHY_OF(code) kinds[(code) >> 24 < 64 ? (code) >> 24 : (code) >> 24 < 72 ? 22 : 23]
#ifndef STOPPED                                             // js.h goes back to JavaScript instead
#ifdef DOORS
static const struct { int at; const char *name, *has[8]; } doors_[] = {DOORS};
static __attribute__((cold, noinline)) void which_(int code) {
    int k = code >> 24, i = k - 64, j = 0;
    if (i > 7) for (j = k - 72, i = 1; j >= i;) j -= i++;
    for (u32 n = 0; i >= 0 && n < sizeof doors_ / sizeof *doors_; n++) if (doors_[n].at == (code & 0xffffff))
        fprintf(stderr, k < 72 ? ": `%s` of %s" : ": `%s` and `%s` of %s", doors_[n].has[k < 72 ? i : j], k < 72 ? doors_[n].name : doors_[n].has[i], doors_[n].name);
}
#else
#define which_(code) (void)0
#endif
#define STOPPED(code) (fprintf(stderr, "stopped: %s, " PLACE, WHY_OF(code), PLACE_OF(code)), which_(code), fprintf(stderr, "\n"), TOLD(), abort())
#endif
#if defined ONCE && !defined __wasm__ && !(defined UNIT && UNIT != 0)                                                 // a turn that runs at once with others stops where it was handed out: see once.h
static _Thread_local struct Catch_ *catch_;
_Noreturn static void caught_(int code);
#define CAUGHT(code) if (catch_) caught_(code)
#else
#define CAUGHT(code)
#endif
#if defined UNIT                                            // one of several C files of a program: see units.py
#define HIDDEN __attribute__((visibility("hidden")))
_Noreturn HIDDEN void stops_(u32 unit, int code);
#endif
#ifndef LOOKED                                              // `, used` if somebody looks at the machine code for what a check says: see promised.py
#define LOOKED
#endif
#if defined UNIT && UNIT != 0
_Noreturn __attribute__((cold, noinline LOOKED)) static void stops(int code) { stops_(UNIT, code); }
#else
_Noreturn __attribute__((cold, noinline LOOKED)) static void stops(int code) { CAUGHT(code); STOPPED(code); }
#endif
#else
_Noreturn static void stops(int code);
_Noreturn static void slow(int at);
static const int spots[];
static u32 hits[BLOCKS]; static u64 steps;
static struct { u32 n; int at; } trail[256]; static u32 deep;
#define HIT(n) (hits[n]++, ++steps > 1u << 26 ? slow(spots[n]) : (void)0)
#define CALL(name, line) (trail[deep & 255].n = name, trail[deep & 255].at = line, ++deep > 1u << 14 ? slow(line) : (void)0)
#define BACK() (deep--)
#endif
#ifndef HIT
#define HIT(n)
#define CALL(name, line)
#define BACK()
#endif
#if defined PROVE || defined SAME
#define copy_ memmove
#define append_(a, b, n, room) memmove(a, b, n)
#define alike_(a, b, n) (!memcmp(a, b, n))
#else                                                       // like those two, but most pieces are short, and then a call costs more than the bytes
#define TWICE(T) { T x, y; memcpy(&x, b, sizeof(T)); memcpy(&y, b + n - sizeof(T), sizeof(T)); memcpy(a, &x, sizeof(T)); memcpy(a + n - sizeof(T), &y, sizeof(T)); return; }
static inline void copy_(void *to, const void *from, u64 n) {
    u8 *a = to; const u8 *b = from;
    if (n > 32) { memmove(a, b, n); return; }
    if (n >= 16) TWICE(unsigned __int128)
    if (n >= 8) TWICE(u64)
    if (n >= 4) TWICE(u32)
    if (n) { u8 x = b[0], y = b[n / 2], z = b[n - 1]; a[0] = x, a[n / 2] = y, a[n - 1] = z; }
}
// To a place where there is room for so many more. 16 bytes at once need no look at how many it are. What is behind the piece may be anything, but it has to be on the same page.
static inline void append_(void *to, const void *from, u64 n, u64 room) {
#ifdef __aarch64__
    if (n - 1 <= 15 && room >= 16 && ((u64)from & 4095) <= 4080) {
        unsigned __int128 x __attribute__((mode(TI)));
        __asm__("ldr %q0, [%1]" : "=w"(x) : "r"(from), "m"(*(const u8(*)[n])from));
        memcpy(to, &x, 16);
        return;
    }
#endif
    copy_(to, from, n);
}
#define UNLIKE(T) { T x, y, v, w; memcpy(&x, a, sizeof(T)); memcpy(&y, b, sizeof(T)); memcpy(&v, a + n - sizeof(T), sizeof(T)); memcpy(&w, b + n - sizeof(T), sizeof(T)); return !((x ^ y) | (v ^ w)); }
static inline bool alike_(const void *p, const void *q, u64 n) {
    const u8 *a = p, *b = q;
    if (n > 16) return !memcmp(a, b, n);
    if (n >= 8) UNLIKE(u64)
    if (n >= 4) UNLIKE(u32)
    return !n || !((a[0] ^ b[0]) | (a[n / 2] ^ b[n / 2]) | (a[n - 1] ^ b[n - 1]));
}
#endif
#ifdef PLANTED                                              // small mistakes that can be switched on, one at a time
#define SWITCHED(k, on, got) (on ? on == (k) && (got[k] = 1) : (got[k] = 1, 0))
#ifdef SHIP                                                 // in a finished library by whoever loads it: see outside.c. `volatile`, or C notes what a loop reaches when the loop has ended, and one that never does is what a small mistake may make
extern __attribute__((visibility("hidden"))) u32 laser_planted_; extern __attribute__((visibility("hidden"))) volatile u8 *laser_touched_;
#define M(k) SWITCHED(k, laser_planted_, laser_touched_)
#else
static u32 planted; static u8 touched[PLANTED + 1];
#define M(k) SWITCHED(k, planted, touched)
#endif
#endif
#ifdef SHIP
#define INLINE inline __attribute__((always_inline))
#ifndef SAME
#define APART __attribute__((noinline))                      // `ships`
#define ALONE(...) __attribute__((noinline, used, retain))    // and with promises: see promised.py
#endif
#ifdef __AVX__                                              // where these registers are longer, the old form would wait for the rest of one
#define MOVDQU_ "vmovdqu"
#else
#define MOVDQU_ "movdqu"
#endif
#define FEW(n, most) (__builtin_constant_p(n) && (n) < (most))  // a loop of so few turns that C knows how many, now that the function is where it is called: C writes them out
#define JUMP __asm__ volatile("")                           // C has to go around this, so it cannot work out both sides instead
#else
#define INLINE
#define JUMP
#endif
#ifndef ALONE
#define APART
#define ALONE(...)
#endif
#ifdef LOOK_LEADS                                            // `ships no memory`: leads.py asks who calls whom, also of what nobody uses
#define LEADS(...) __attribute__((used))
#else
#define LEADS(...)
#endif
// Nothing has more elements than this. So the number after an element's own always fits, and half of the sum of two is found without a check.
#define MOST 0x7fffffffu
#ifndef SHIP
static inline void free_copy(void *p) { free(*(void **)p); }
#endif
#if !defined SHIP && !defined PROVE
// Of a long list a loop looks at some elements only in each turn: the first and the last eight, and some between them. Later in a long run only at three.
static u32 looked;
static inline u32 SOME_NEXT(u32 k, u32 n) {
    u32 ends = ++looked < 1u << 14 ? 8 : 1, step = n > 2 * ends ? (n - 2 * ends) / (ends * 2) + 1 : 1;
    return k + 1 < ends || k + ends >= n || k + step >= n - ends && k + 1 >= n - ends ? k + 1 : k + step < n - ends ? k + step : n - ends;
}
static inline u32 MOST_NEXT(u32 k, u32 n) { return n <= 300 ? k + 1 : SOME_NEXT(k, n); }
#endif
#ifdef PROVE
#define SOME_NEXT(k, n) ((k) + 1)
#define MOST_NEXT(k, n) ((k) + 1)
#endif
#ifdef SAME
typedef u64 near;                                           // `same` knows this form
#else
typedef u32 near;                                           // where a piece begins and ends, in the width of the numbers that say so: then C sees when it has the answer
#endif
#if defined SHIP && !defined SAME
#define SOON(p, i) __builtin_prefetch((const void *)((u64)(p) + (u64)(i) * sizeof *(p)))      // no element has to be there
#else
#define SOON(p, i) ((void)(p), (void)(i))
#endif
#ifdef SHIP
#define BETWEEN(t, x, y, at) ((t)((x) + (y)))
#else
#define BETWEEN(t, x, y, at) add_##t(x, y, at)
#endif
#if defined PROVE || defined SAME
#define SIZED(x)
#elif defined SHIP
#define SIZED(x) __builtin_assume((x).len <= MOST)
#else
#define SIZED(x) ((x).len <= MOST ? (void)0 : abort())
#endif
static inline u32 wix(u32 i, u32 n, int at) { if (__builtin_expect(i >= n, 0)) stops(at); return i; }
static inline u64 ix(u64 i, u64 n, int at) { if (__builtin_expect(i >= n, 0)) stops(at); return i; }
static inline bool lie_apart(const void *a, u64 n, const void *b, u64 m) { return !(n && m && (const u8 *)a < (const u8 *)b + m && (const u8 *)b < (const u8 *)a + n); }
static inline void apart(const void *a, u64 n, const void *b, u64 m, int at) { if (!lie_apart(a, n, b, m)) stops(at); }
// A word as another one: is it too much? CBMC 6.11 answers the usual question as if the result had the type of what goes in,
// so it never sees one that does not fit.
#ifdef PROVE
#define NARROW(a, from, r) ({ from a_ = (a); *(r) = (__typeof__(*(r)))a_; (from)*(r) != a_ || (*(r) < 0) != (a_ < 0); })
#else
#define NARROW(a, from, r) __builtin_add_overflow(a, (from)0, r)
#endif
#define OP2(op, t, n, TRY) static inline bool try_##op##_##t(t a, n b, t *r) { TRY } \
    static inline t op##_##t(t a, n b, int at) { t r; if (__builtin_expect(!try_##op##_##t(a, b, &r), 0)) stops(at); return r; }
#define OP(op, t, TRY) OP2(op, t, t, TRY)
#define WORD(t, bits, S) \
    OP(add, t, return !__builtin_add_overflow(a, b, r);) OP(sub, t, if (S) return !__builtin_sub_overflow(a, b, r); *r = (t)(a - b); return a >= b;) OP(mul, t, return !__builtin_mul_overflow(a, b, r);) \
    OP(div, t, if (!b || (S && b == (t)-1 && a == (t)((u64)1 << (bits - 1)))) return 0; *r = (t)(a / b); return 1;) \
    OP(rem, t, if (!b || (S && b == (t)-1 && a == (t)((u64)1 << (bits - 1)))) return 0; *r = (t)(a % b); return 1;) \
    OP2(shl, t, u32, if (b >= bits) return 0; *r = (t)((u64)a << b); return (t)(*r >> b) == a;) \
    OP2(shr, t, u32, if (b >= bits) return 0; *r = (t)(a >> b); return 1;) \
    static inline t wrap_##t(t a, u32 n) { return n >= bits ? 0 : (t)((u64)a << n); } \
    static inline t rotl_##t(t a, u32 n) { u64 x = (u64)a & (~0ull >> (64 - bits)); n &= bits - 1; return n ? (t)(x << n | x >> (bits - n)) : a; } \
    static inline t min_##t(t a, t b) { return a < b ? a : b; } static inline t max_##t(t a, t b) { return a > b ? a : b; } \
    static inline bool eq_##t(const t##_ *a, const t##_ *b) { return *a == *b; } \
    static inline void show_##t(const t##_ *a) { S ? (void)printf("%lld", (long long)*a) : (void)printf((u64)*a > 0xffff ? "0x%llx" : "%llu", (unsigned long long)*a); } \
    TO(t, u8) TO(t, u16) TO(t, u32) TO(t, u64) TO(t, i8) TO(t, i16) TO(t, i32) TO(t, i64)
#define TO(t, from) static inline t to_##t##_##from(from a, int at) { t r; if (__builtin_expect(NARROW(a, from, &r), 0)) stops(at); return r; }
WORD(u8, 8, 0) WORD(u16, 16, 0) WORD(u32, 32, 0) WORD(u64, 64, 0) WORD(i8, 8, 1) WORD(i16, 16, 1) WORD(i32, 32, 1) WORD(i64, 64, 1)
// Is there an element x + y? And x, for `(xs + x)[y]`.
static inline u64 to_ix(u64 x, u64 y, u64 n, int sum, int at) { ix(add_u64(x, y, sum), n, at); return x; }
// Floats. An operation on them never stops, and each is rounded by itself. A word stops if it can't be equal to the float that it comes from, and the other way round.
#define NAN_f64 __builtin_nan("")
#define NAN_f32 __builtin_nanf("")
#define INF_f64 __builtin_inf()
#define INF_f32 __builtin_inff()
#if defined PROVE || !__has_builtin(__builtin_elementwise_minimum)
#define LEAST(t, w) static inline t min_##t(t a, t b) { return a != a || b != b ? NAN_##t : a < b || (a == b && raw_##t(a) >> (sizeof(w) * 8 - 1)) ? a : b; } \
    static inline t max_##t(t a, t b) { return a != a || b != b ? NAN_##t : a > b || (a == b && !(raw_##t(a) >> (sizeof(w) * 8 - 1))) ? a : b; }
#else
#define LEAST(t, w) static inline t min_##t(t a, t b) { return __builtin_elementwise_minimum(a, b); } static inline t max_##t(t a, t b) { return __builtin_elementwise_maximum(a, b); }
#endif
#define STEP(t, from) static inline t to_##t##_##from(from a, int at) { t r; if (__builtin_expect(!try_##t##_##from(a, &r), 0)) stops(at); return r; }
// Is a float a word? In a loop on vectors `each_` says it, and for a single one the processor cuts it to 64 bits. If what the word keeps of them is equal to the float, it is one, whatever
// the processor gives for a float that is too large. That doesn't hold for words of 64 bits, as the largest one is rounded on its way back. `fjcvtzs` says it at once, except of -0.
// Its flag comes as a number. With `asm goto` Clang would save a copy, but Clang 21 and 22 then lose other variables, and the jump reaches only 1 MB.
#define EACH(t, from, low, top) static inline bool each_##t##_##from(from a, t *r) { if (!(a >= (from)low && a < (from)top)) return 0; *r = (t)a; return (from)*r == a; }
#define WIDE(t, from, low, top) EACH(t, from, low, top) static inline bool try_##t##_##from(from a, t *r) { return each_##t##_##from(a, r); } STEP(t, from)
#if defined __aarch64__ && !defined PROVE && !defined PLAIN && __has_builtin(__builtin_neon_vcvtd_s64_f64)
#define CUT(a) __builtin_neon_vcvtd_s64_f64(a)
#elif defined __x86_64__ && !defined PROVE && !defined PLAIN && __has_builtin(__builtin_ia32_cvttsd2si64)
#define CUT(a) __builtin_ia32_cvttsd2si64((__attribute__((vector_size(16))) f64){a})
#endif
#if defined CUT && defined __ARM_FEATURE_JCVT
#define AT_ONCE(t, a, r) if (sizeof(t) == 4 && (t)-1 < (t)1) { i32 w; int same; __asm__("fjcvtzs %w0, %d2" : "=r"(w), "=@cceq"(same) : "w"((f64)a)); *r = (t)w; return __builtin_expect(same, 1) || a == 0; }
#else
#define AT_ONCE(t, a, r)
#endif
#ifdef CUT
#define FROM(t, from, low, top) EACH(t, from, low, top) static inline bool try_##t##_##from(from a, t *r) { if (__builtin_constant_p(a)) return each_##t##_##from(a, r); AT_ONCE(t, a, r) *r = (t)CUT((f64)a); return (from)*r == a; } STEP(t, from)
#else
#define FROM WIDE
#endif
#define INTO(t, from, top) static inline bool try_##t##_##from(from a, t *r) { *r = (t)a; return *r < (t)top && (from)*r == a; } STEP(t, from)
#ifdef PROVE                                                // what is certain of them, and no more, where the prover has nothing of its own
#define ROUND_f64(a, F, how) __CPROVER_round_to_integrald(a, how)
#define ROUND_f32(a, F, how) __CPROVER_round_to_integralf(a, how)
#define WHOLE(t, F) static inline t floor_##t(t a) { return ROUND_##t(a, F, 1); } static inline t ceil_##t(t a) { return ROUND_##t(a, F, 2); } \
    static inline t trunc_##t(t a) { return ROUND_##t(a, F, 3); } static inline t nearest_##t(t a) { return ROUND_##t(a, F, 0); } \
    u64 __CPROVER_uninterpreted_times_##t(u64 a, u64 b), __CPROVER_uninterpreted_plus_##t(u64 a, u64 b), __CPROVER_uninterpreted_minus_##t(u64 a, u64 b), __CPROVER_uninterpreted_over_##t(u64 a, u64 b), __CPROVER_uninterpreted_sqrt_##t(u64 a), __CPROVER_uninterpreted_fused_##t(u64 a, u64 b, u64 c), __CPROVER_uninterpreted_rem_##t(u64 a, u64 b); \
    static inline t sqrt_##t(t a) { if (a == 0) return a; if (!(a > 0)) return NAN_##t; if (a == INF_##t) return a; \
        t r = SOME_##t(__CPROVER_uninterpreted_sqrt_##t(raw_##t(a))); __CPROVER_assume(a >= 1 ? r >= 1 && r <= a : r >= a && r <= 1); return r; } \
    static inline t fused_##t(t a, t b, t c) { return SOME_##t(__CPROVER_uninterpreted_fused_##t(raw_##t(a), raw_##t(b), raw_##t(c))); } \
    static inline t rem_##t(t a, t b) { if (a != a || b != b || a - a != 0 || b == 0) return NAN_##t; if (b - b != 0 || a == 0) return a; \
        t r = SOME_##t(__CPROVER_uninterpreted_rem_##t(raw_##t(a), raw_##t(b))), x = a < 0 ? -a : a, y = b < 0 ? -b : b, z = r < 0 ? -r : r; \
        __CPROVER_assume(z <= x && z < y && (raw_##t(r) >> (sizeof(t) * 8 - 1)) == (raw_##t(a) >> (sizeof(t) * 8 - 1))); return r; }
// Rounding never turns two numbers around: if a times b is at most b, then so is the nearest float to it, because b is one. And the same two numbers
// have the same sum and the same product each time. The prover would take minutes for either.
#ifdef ROUGH
#define WORKED(t, a, op, b) of_bits_raw_##t(nondet_u64())
#define of_bits_raw_f64(x) of_bits_u64(x)
#define of_bits_raw_f32(x) of_bits_u32((u32)(x))
#else
#define WORKED(t, a, op, b) ((a) op (b))
#endif
// CBMC 6.11 makes two mistakes, and only when it divides. If the first number is so small that it has fewer bits than others, the quotient is wrong. So only its sign is known then,
// that it is a number, and what `over` says of all of them. And of two numbers that it knows it cuts the quotient off before it rounds, but not of one that it has to look for: `HIDDEN`.
#define SMALLEST_f32 0x1p-126f
#define SMALLEST_f64 0x1p-1022
#define MINUS(t, a) (raw_##t(a) >> (sizeof(t) * 8 - 1) != 0)
#define TINY_OVER(t) static inline t tiny_over_##t(t a, t b) { if (b != b) return NAN_##t; t r = SOME_##t(nondet_u64()), z = abs_##t(r); \
        __CPROVER_assume(r == r && MINUS(t, r) == (MINUS(t, a) != MINUS(t, b)) && (b - b == 0 || z == 0) && (b != 0 || z == INF_##t)); return r; }
#define HIDDEN(t) static inline t hidden_##t(t a) { t h = SOME_##t(nondet_u64()); __CPROVER_assume(raw_##t(h) == raw_##t(a)); return h; }
#define QUOTIENT(t, a, b) ((a) != 0 && abs_##t(a) < SMALLEST_##t ? tiny_over_##t(a, b) : WORKED(t, hidden_##t(a), /, b))
#define SAME(t, r, op, a, b) __CPROVER_assume(bits_##t(r) == __CPROVER_uninterpreted_##op##_##t(raw_##t(a), raw_##t(b)))
#define KNOWN(t) HIDDEN(t) TINY_OVER(t) static inline t times_##t(t a, t b) { t r = WORKED(t, a, *, b), x = abs_##t(a), y = abs_##t(b), z = abs_##t(r); \
        __CPROVER_assume(r != r || ((x <= 1 ? z <= y : z >= y) && (y <= 1 ? z <= x : z >= x))); SAME(t, r, times, a, b); return r; } \
    static inline t over_##t(t a, t b) { t r = QUOTIENT(t, a, b), x = abs_##t(a), y = abs_##t(b), z = abs_##t(r); \
        __CPROVER_assume(r != r || ((y >= 1 ? z <= x : z >= x) && (x <= y ? z <= 1 : z >= 1))); SAME(t, r, over, a, b); return r; } \
    static inline t plus_##t(t a, t b) { t r = WORKED(t, a, +, b); \
        __CPROVER_assume(r != r || ((b >= 0 ? r >= a : r <= a) && (a >= 0 ? r >= b : r <= b))); SAME(t, r, plus, a, b); return r; } \
    static inline t minus_##t(t a, t b) { t r = WORKED(t, a, -, b); \
        __CPROVER_assume(r != r || ((b >= 0 ? r <= a : r >= a) && (a >= b ? r >= 0 : r <= 0))); SAME(t, r, minus, a, b); return r; }
#define SOME_f64(x) of_bits_u64(x)
#define SOME_f32(x) of_bits_u32((u32)(x))
#else
#if defined __x86_64__ && !defined __FMA__                  // then a C library does it, and musl's says 0 where a product with a minus rounds to nothing and 0 is added
#define FUSED_(F, a, b, c) ((c) == 0 && (a) != 0 && (b) != 0 ? (a) * (b) : __builtin_fma##F(a, b, c))
#else
#define FUSED_(F, a, b, c) __builtin_fma##F(a, b, c)
#endif
#define WHOLE(t, F) static inline t rem_##t(t a, t b) { return __builtin_fmod##F(a, b); } static inline t fused_##t(t a, t b, t c) { return FUSED_(F, a, b, c); } \
    static inline t floor_##t(t a) { return __builtin_floor##F(a); } static inline t ceil_##t(t a) { return __builtin_ceil##F(a); } static inline t trunc_##t(t a) { return __builtin_trunc##F(a); } \
    static inline t nearest_##t(t a) { return __builtin_rint##F(a); } static inline t sqrt_##t(t a) { return __builtin_sqrt##F(a); }
#endif
#define REAL(t, w, nan, F) \
    static inline w raw_##t(t a) { union { t f; w u; } x; x.f = a; return x.u; } static inline t of_bits_##w(w a) { union { w u; t f; } x; x.u = a; return x.f; } \
    static inline w bits_##t(t a) { return a != a ? nan : raw_##t(a); } LEAST(t, w) \
    static inline t min_number_##t(t a, t b) { return a != a ? b : b != b ? a : min_##t(a, b); } static inline t max_number_##t(t a, t b) { return a != a ? b : b != b ? a : max_##t(a, b); } \
    WHOLE(t, F) static inline t abs_##t(t a) { return __builtin_fabs##F(a); } \
    static inline bool is_nan_##t(t a) { return a != a; } static inline bool is_finite_##t(t a) { return a - a == 0; } \
    static inline bool eq_##t(const t##_ *a, const t##_ *b) { return *a == *b; } static inline bool alike_##t(const t##_ *a, const t##_ *b) { return bits_##t(*a) == bits_##t(*b); } \
    static inline void show_##t(const t##_ *a) { show_real(*a, sizeof(t) == 4); } \
    FROM(u8, t, 0.0, 256.0) FROM(u16, t, 0.0, 65536.0) FROM(u32, t, 0.0, 4294967296.0) WIDE(u64, t, 0.0, 18446744073709551616.0) \
    FROM(i8, t, -128.0, 128.0) FROM(i16, t, -32768.0, 32768.0) FROM(i32, t, -2147483648.0, 2147483648.0) WIDE(i64, t, -9223372036854775808.0, 9223372036854775808.0) \
    INTO(t, u8, 256.0) INTO(t, u16, 65536.0) INTO(t, u32, 4294967296.0) INTO(t, u64, 18446744073709551616.0) INTO(t, i8, 128.0) INTO(t, i16, 32768.0) INTO(t, i32, 2147483648.0) INTO(t, i64, 9223372036854775808.0)
// Cut to a word, and never a stop: NaN is 0, and what is beyond the last word is that one. The processor does the same, but only Arm's.
#if defined CUT && defined __aarch64__
#define LAST(t, a, asks) if (!__builtin_constant_p(a)) return asks(a);
#else
#define LAST(t, a, asks)
#endif
#define CUTS(t, w, top, asks) static inline w each_whole_##t(t a) { return a != a ? 0 : a >= top ? (w)(~(u64)0 >> (65 - sizeof(w) * 8)) : a < -top ? (w)((u64)1 << (sizeof(w) * 8 - 1)) : (w)a; } \
    static inline w whole_##t(t a) { LAST(t, a, asks) return each_whole_##t(a); }
CUTS(f64, i64, 0x1p63, __builtin_neon_vcvtd_s64_f64)
CUTS(f32, i32, 0x1p31f, __builtin_neon_vcvts_s32_f32)
static inline void show_real(f64 x, bool half) {            // as short as it can be read back
    char s[40] = "nan";
    if (x == x) for (int n = 1; n < 18; n++) { snprintf(s, 40, "%.*g", n, x); if (half ? strtof(s, 0) == (f32)x : strtod(s, 0) == x) break; }
    printf("%s", s);
}
REAL(f64, u64, 0x7ff8000000000000u, ) REAL(f32, u32, 0x7fc00000u, f)
#ifdef PROVE
KNOWN(f64) KNOWN(f32)
static inline f64 some_nan_f64(void) { f64 x = SOME_f64(nondet_u64()); __CPROVER_assume(x != x); return x; } static inline f32 some_nan_f32(void) { f32 x = SOME_f32(nondet_u64()); __CPROVER_assume(x != x); return x; }
#else
#define times_f32(a, b) ((a) * (b))
#define times_f64(a, b) ((a) * (b))
#define over_f32(a, b) ((a) / (b))
#define over_f64(a, b) ((a) / (b))
#define plus_f32(a, b) ((a) + (b))
#define plus_f64(a, b) ((a) + (b))
#define minus_f32(a, b) ((a) - (b))
#define minus_f64(a, b) ((a) - (b))
#endif
static inline bool eq_bool(const bool *a, const bool *b) { return *a == *b; }
static inline bool eq_Luck(const Luck *a, const Luck *b) { return 1; }
static inline void show_bool(const bool *a) { printf(*a ? "true" : "false"); }
static inline void show_Luck(const Luck *a) { printf("..."); }
static inline bool show_text(const u8 *p, u64 n) {          // bytes that are letters are shown as text, up to the zeros at the end, and as a program would write it
    while (n && !p[n - 1]) n--;
    for (u64 i = 0; i < n; i++) if ((p[i] < 32 || p[i] > 126) && p[i] != 9 && p[i] != 10 && p[i] != 13) return 0;
    if (n) putchar('"');
    for (u64 i = 0; i < n && i < 2000; i++) p[i] < 32 ? (void)printf("\\%c", "tn..r"[p[i] - 9]) : (void)printf(p[i] == '"' || p[i] == '\\' ? "\\%c" : "%c", p[i]);
    if (n) putchar('"');
    return n;
}
#if defined SHIP && !defined TIME
static inline u32 pick_odd(u32 n) { return 0; }
static inline u32 pick_any(u32 n) { return 0; }
#elif defined PROVE
static inline u64 pick_word(u32 bits) { u64 x = nondet_u64(); __CPROVER_assume(bits == 64 || x >> bits == 0); return x; }
static inline u32 pick_any(u32 n) { u64 x = nondet_u64(); __CPROVER_assume(x < (n ? n : 1)); return (u32)x; }
static inline u32 pick_odd(u32 n) { u64 x = nondet_u64(); __CPROVER_assume(x <= n); return (u32)x; }
static inline u32 pick_len(u32 most) { return pick_any((PROVE < most ? PROVE : most) + 1); }
#else
static u64 pick_word(u32 bits);
static u32 pick_any(u32 n), pick_odd(u32 n), pick_len(u32 most);
static __attribute__((unused)) void *zeros_(void *was, size_t bytes);
#endif
#define NAME_2(x) #x
#define NAME_1(x) NAME_2(x)
#define NAMED(name) __asm__(NAME_1(__USER_LABEL_PREFIX__) name)       // what others call a door
#ifdef __APPLE__                                            // LTO goes by the name in C, and here that is another one as soon as there is a label
#define DOOR(name) name
#define CALLED(name)
#else
#define DOOR(name) door_##name
#define CALLED(name) NAMED(name)
#endif
// `= unset`: the built program takes the memory as it is, and a law may meet anything there.
#ifdef SHIP
#define UNSET(x) __asm__("" : "=m"(x))                      // C must not think that it knows what is there
#elif defined PROVE
#define UNSET(x) __CPROVER_havoc_slice(&(x), sizeof (x))
#else
static u64 junk;                                            // 0, or what the next one is full of
#define UNSET(x) unset(&(x), sizeof (x))
static inline void unset(void *all, u64 n) {
    u8 *p = all;
    memcpy(p, &junk, n < 8 ? n : 8);
    for (u64 i = 8; i < n; i *= 2) memcpy(p + i, p, i < n - i ? i : n - i);
    junk *= 0x9e3779b97f4a7c15u;
}
#endif
#if !defined SHIP && !defined PROVE
static void same_luck(bool again);                          // what one version drew, the other one draws too
#define SAME_LUCK(again) same_luck(again)
#else
#define SAME_LUCK(again)
#endif
#if !defined SHIP || defined TIME
#define DRAW(t, bits) static inline t draw_##t(void) { return (t)pick_word(bits); }
DRAW(u8, 8) DRAW(u16, 16) DRAW(u32, 32) DRAW(u64, 64) DRAW(i8, 8) DRAW(i16, 16) DRAW(i32, 32) DRAW(i64, 64)
static inline f64 draw_f64(void) {
#ifdef PROVE
    return of_bits_u64(nondet_u64());
#else
    static const f64 odd[] = { 0.5, 1.5, 0.1, 0.25, 1e-3, 255, 256, 65535, 4294967295.0, 4294967296.0, 2147483647, 2147483648.0, 9007199254740991.0, 9007199254740992.0, 9007199254740994.0, 9223372036854775808.0,
        18446744073709551616.0, 16777216, 16777217, 0.1f, 1e10, 1e100, 1e300, 1.7976931348623157e308, 3.4028234663852886e38, 2.220446049250313e-16, 2.2250738585072014e-308, 5e-324, REALS };
    f64 x;
    switch (pick_any(9)) {
    case 0: case 1: return (f64)pick_word(10);
    case 2: return -(f64)pick_word(10);
    case 3: return odd[pick_any(sizeof odd / 8)];
    case 4: return -odd[pick_any(sizeof odd / 8)];
    case 5: x = INF_f64; return (f64[]){ NAN_f64, x, -x }[pick_any(3)];
    case 6: return (f64)pick_word(12) / 16;
    case 7: return (f64)pick_word(64);
    default: x = of_bits_u64(pick_word(64)); return x == x ? x : NAN_f64;
    }
#endif
}
static inline f32 draw_f32(void) {
#ifdef PROVE
    return of_bits_u32((u32)nondet_u64());
#else
    if (pick_any(8) != 7) return (f32)draw_f64();
    f32 x = of_bits_u32((u32)pick_word(32));
    return x == x ? x : NAN_f32;
#endif
}
static inline bool draw_bool(void) { return pick_any(2); }
static inline Luck draw_Luck(void) { return (Luck){0}; }
#endif
#include "share.h"
#ifdef __clang__
// From here on it is C that Laser has written, and there a number only gets smaller, or a sign, where it says so. Anything else is a mistake of the compiler, and must not go by without a word:
// a u64 was once stored in a u8 like that. So for whoever compiles this it is an error, and all else that C could warn of is meant.
#pragma clang diagnostic ignored "-Weverything"
#pragma clang diagnostic error "-Wimplicit-int-conversion"
#pragma clang diagnostic error "-Wshorten-64-to-32"
#pragma clang diagnostic error "-Wsign-conversion"
#pragma clang diagnostic error "-Wimplicit-float-conversion"
#pragma clang diagnostic error "-Wimplicit-int-float-conversion"
#pragma clang diagnostic error "-Wvector-conversion"
#pragma clang diagnostic error "-Wdeprecate-lax-vec-conv-all"
#pragma clang diagnostic error "-Wint-conversion"
#pragma clang diagnostic error "-Wincompatible-pointer-types"
#pragma clang diagnostic error "-Wimplicit-function-declaration"
#endif
