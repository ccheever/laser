// What every program stands on: words, the checks on them, and `stops`.
#ifdef __clang__                                            // each operation on floats is rounded by itself, in the order that stands there, though who compiles this C may not say so.
#pragma clang fp contract(off) reassociate(off)            // `float_control(precise, on)` would say more, but then `fma` is a call, as it has to set `errno`
#if __clang_major__ >= 18
#pragma clang fp reciprocal(off)
#endif
#endif
#if __FINITE_MATH_ONLY__ || __ARM_FP_FAST
#error "floats can be infinite or no number here, and each operation is rounded by itself, so this C can't have -ffast-math, -Ofast, -ffp-model=fast, -ffinite-math-only or -funsafe-math-optimizations"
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
_Static_assert(_Alignof(struct { u8 a; u64 b; }) == _Alignof(u64), "with -fpack-struct the parts of a record would lie elsewhere than its header says");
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
#if defined __has_feature
#if __has_feature(address_sanitizer) || __has_feature(thread_sanitizer)
#define SANITIZED
#endif
#endif
// A sanitizer doesn't look at what an instruction reads or writes that we have written ourselves. So it gets the plain way, or it wouldn't see that a piece is gone, or closed by `poison`. KEEP_SHORT is for tests/short.py.
#if defined SANITIZED && !defined KEEP_SHORT
#define ALL_SEEN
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
u64 nondet_u64(void), nondet_real_u64(void);              // and one that a float is made of: see `choices` in bounded.py
u32 nondet_real_u32(void);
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
// SOMEWHERE_(p, n) is p, but Clang doesn't know where that is. That is no instruction. Up to version 22 it drops a `memmove(p, p + 50, 80)` behind a `memset(p, 0, 100)`, as it only compares the two lengths, and it makes such a move out of
// two copies by itself, so whatever shows the same bytes in another way goes through this, too. `n` stands for what is seen there, or two that look at one array as two records would get one pointer, and then the distance is known again.
// And Clang takes all elements of an array for one place if each has 4 GB, as it counts that in 32 bits. LLP 0068.007.000 has a program for each.
// LENGTH_(n) is n, and from 512 MB on Clang doesn't know that. Up to version 23 it counts in 32 bits how many bits a `memcmp` compares that is only asked for yes or no, and of 512 MB and 2 bytes it looks at 2.
#if defined PROVE || defined SAME
#define SOMEWHERE_(p, n) (p)
#define LENGTH_(n) (n)
#define copy_ memmove
#define append_(a, b, n, room) memmove(a, b, n)
#define alike_(a, b, n) (!memcmp(a, b, n))
#else                                                       // like those two, but most pieces are short, and then a call costs more than the bytes
#define SOMEWHERE_(p, n) ({ __auto_type p_ = (p); __asm__("" : "+r"(p_) : "i"(n)); p_; })
#define LENGTH_(n) ({ u64 n_ = (n); if (__builtin_constant_p(n_) && n_ >> 29) __asm__("" : "+r"(n_)); n_; })
#define TWICE(T) { T x, y; memcpy(&x, b, sizeof(T)); memcpy(&y, b + n - sizeof(T), sizeof(T)); memcpy(a, &x, sizeof(T)); memcpy(a + n - sizeof(T), &y, sizeof(T)); return; }
static inline void copy_(void *to, const void *from, u64 n) {
    u8 *a = to; const u8 *b = from;
    if (n > 32) { memmove(a, SOMEWHERE_(b, 0), n); return; }
    if (n >= 16) TWICE(unsigned __int128)
    if (n >= 8) TWICE(u64)
    if (n >= 4) TWICE(u32)
    if (n) { u8 x = b[0], y = b[n / 2], z = b[n - 1]; a[0] = x, a[n / 2] = y, a[n - 1] = z; }
}
// To a place where there is room for so many more. 16 bytes at once need no look at how many it are, and what is behind the piece may be anything there.
// Only whole units of 16 bytes are read, and only those in which some of the piece lies. No page ends inside of one, and no memory tag of Arm, so nothing can object.
static inline void append_(void *to, const void *from, u64 n, u64 room) {
#if defined __aarch64__ && __has_builtin(__builtin_neon_vqtbl2q_v) && !defined ALL_SEEN
    if (n - 1 <= 15 && room >= 16) {
        typedef __attribute__((neon_vector_type(16))) signed char Q8;
        typedef u8 V8 __attribute__((vector_size(16)));
        u64 first = (u64)from, last = first + n - 1;
        Q8 x, y;
        __asm__("ldr %q0, [%1]" : "=w"(x) : "r"(first & ~15ull), "m"(*(const u8(*)[n])from));
        __asm__("ldr %q0, [%1]" : "=w"(y) : "r"(last & ~15ull), "m"(*(const u8(*)[n])from));
        V8 at = (V8){0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15} + (u8)(first & 15);
        Q8 r = (Q8)__builtin_neon_vqtbl2q_v(x, y, (Q8)at, 48);
        memcpy(to, &r, 16);
        return;
    }
#endif
    copy_(to, from, n);
}
#define UNLIKE(T) { T x, y, v, w; memcpy(&x, a, sizeof(T)); memcpy(&y, b, sizeof(T)); memcpy(&v, a + n - sizeof(T), sizeof(T)); memcpy(&w, b + n - sizeof(T), sizeof(T)); return !((x ^ y) | (v ^ w)); }
static inline bool alike_(const void *p, const void *q, u64 n) {
    const u8 *a = p, *b = q;
    if (n > 16) return !memcmp(a, b, LENGTH_(n));
    if (n >= 8) UNLIKE(u64)
    if (n >= 4) UNLIKE(u32)
    return !n || !((a[0] ^ b[0]) | (a[n / 2] ^ b[n / 2]) | (a[n - 1] ^ b[n - 1]));
}
#endif
#ifdef PLANTED                                              // small mistakes that can be switched on, one at a time
static u32 planted; static u8 touched[PLANTED + 1];
#define M(k) (planted ? planted == (k) && (touched[k] = 1) : (touched[k] = 1, 0))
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
#ifdef SAME
#define JUMP                                                // there somebody reads what the program does, and nobody makes vectors of it
#define LATER_
#define KNOWN_(n) 0
#else
#define JUMP __asm__ volatile("")                           // C has to go around this, so it cannot work out both sides instead
// If Clang knows how many turns a loop has, it writes out all of them first, and only then looks for loops to make vectors of. So a loop that it may make some of asks for just four, and Clang comes back to that when it has made them.
#define LATER_ _Pragma("clang loop unroll_count(4)")
#define KNOWN_(n) (__builtin_constant_p(n) && (n) >= 8 && (n) <= 256)
#endif
#if __clang_major__ == 22 && defined __ARM_FEATURE_DOTPROD       // it gets some sums wrong in which something is taken away: if it writes out several turns, their issue 201065, and if it counts down in a u8.
#define SUMS 0                                              // What is added may be below zero, so no program shows which sums those are. Loops with one have a JUMP then: see rows.py
#else
#define SUMS 1
#endif
#define TURN(f) ({ JUMP; f; })                              // a call that may lead back to the function it is in, so it may become another turn of a loop: see rings.py
#else
#define INLINE
#define JUMP
#define LATER_
#define KNOWN_(n) 0
#define SUMS 1
#endif
// Of code without a loop Clang makes vectors as well, and it makes mistakes there, on every machine: of four `u32(x) else: 7` beside each other the check was gone, and a number below zero went through. So whoever compiles this for real says
// `-mllvm -vectorize-slp=false`. -fno-slp-vectorize isn't enough, because Apple's Clang forgets it if an -O3 stands behind it. -fno-builtin-memset has to be there too, or stores beside each other become one fill, and -DNO_SLP, as C can't
// see for itself that the first one is there. With -flto Clang makes those vectors when it links, so the linker has to hear it as well.
#if defined SHIP && !defined SAME && defined __OPTIMIZE__ && (!defined NO_SLP || __has_builtin(memset))
#error "Clang has to be called with -mllvm -vectorize-slp=false -fno-builtin-memset -DNO_SLP, and if it links with -flto, also with -Wl,-mllvm,-vectorize-slp=false, or on Linux -Wl,-plugin-opt=-vectorize-slp=false"
#endif
#if defined SHIP && !defined SAME
#pragma clang diagnostic error "-Wframe-larger-than"        // of 4 GB, unless somebody says less. For a Mac, Clang asks whether the stack has so much left, and counts that in 32 bits
#endif
#ifdef NO_SLP
#undef memset
#define memset __builtin_memset                             // those that stand in the text stay what they are
#endif
// The registers for lanes: what `asm` calls them, and how much goes into one, or into half of one.
#if defined __aarch64__
#define LANE_ "+w"
#elif defined __x86_64__
#define LANE_ "+x"
#elif defined __wasm__
#define LANE_ "+r"
#else
#define LANE_ "+m"
#endif
typedef u64 Register_ __attribute__((vector_size(16)));
#if defined __x86_64__
typedef double Halved_;
#else
typedef i8 Halved_ __attribute__((vector_size(8)));
#endif
#if defined __AVX512F__
typedef u64 Widest_ __attribute__((vector_size(64)));
#elif defined __AVX__
typedef u64 Widest_ __attribute__((vector_size(32)));
#else
typedef Register_ Widest_;
#endif
// Clang up to 22 and Apple's 21, for Arm, take the lower half of a word of 64 bits for all of it in a product of two lanes. LLP 0068.007.000 says where. If both are `k & 0xffffffffffff` or the like, they take the mask for the one that
// leaves just the lower half. Clang makes products of sums, of `<<` and of what is taken away as well, and it may learn late what a word is. So whatever goes into one of these in lanes goes through a register first, `whole_`, and then C
// knows nothing of it. That is no instruction. Only what is LITTLE may be seen: a number that is known, or a word whose upper half is known to be 0, or copies of its sign. What a loop on vectors is given goes through `whole_` and HIDDEN_.
//
// Where a program does without the registers for vectors, as with nothing under it, that can't happen.
// So whoever compiles without vectors may say -DHALVES=0: `loops.py` does, to see what a turn does also where a block is never asked for otherwise.
#if !defined HALVES && defined __ARM_NEON && defined __aarch64__ && !defined PROVE && !defined SAME && (defined __apple_build_version__ || __clang_major__ < 23)
#define HALVES 1
#define LITTLE_(x) (__builtin_constant_p(x) || (__builtin_constant_p((x) >> 32 == 0) && (x) >> 32 == 0) || (__builtin_constant_p((i64)(i32)(x) == (i64)(x)) && (i64)(i32)(x) == (i64)(x)))
static INLINE u64 whole_(u64 x) { if (!LITTLE_(x)) __asm__("" : "+r"(x)); return x; }
#define WHOLE_LANES(x) { Register_ h_[sizeof(x) / 16]; memcpy(h_, &x, sizeof(x)); \
    for (u32 k_ = 0; k_ < sizeof(x) / 16; k_++) if (!(LITTLE_((u64)h_[k_][0]) && LITTLE_((u64)h_[k_][1]))) __asm__("" : "+w"(h_[k_])); memcpy(&x, h_, sizeof(x)); }
#else
#undef HALVES
#define HALVES 0
#define whole_(x) ((u64)(x))
#define WHOLE_LANES(x)
#endif
// PASSED_(x) is x, and C knows nothing of it unless it is a number that is known. That is no instruction. A `bool` goes through as a number of 8 bits: C gives a register only the lowest bit of a `bool`, and reads all 8 of them back.
// PASSED_AS_ also says what type x has: C makes an `int` of `c ? a : b` if a and b are small, and then it doesn't fit a lane.
#define PASSED_(x) PASSED_AS_(__auto_type, x)
#define PASSED_AS_(T, x) ({ T y_ = (x); __typeof__(_Generic(y_, bool: (u8)0, default: y_)) x_ = y_; if (!__builtin_constant_p(x_)) __asm__("" : "+r"(x_)); x_; })
// Clang forgets half of a distance as well, on every machine with addresses of 64 bits, and up to 23: if an element becomes a lane, or is spread over a vector, and what stands 4 GB of elements before it was read or written as well, it takes
// the element there, or its neighbour. LLP 0068.007.000 says where. So what becomes a lane goes through a register, SPREAD_, unless it is one of other lanes. And lanes only come from memory and go there as a whole register that C takes
// for one number, READ_ and WRITE_. `volatile` says: all of it, by itself, and not from what C knows was written there. If C saw a vector there, it could make one of an array that a function has, or of a copy of that, and put each element
// that is set into its lane. But nobody may calculate with such a number: of `x | {...}` in two of them a half was gone whose bits were all set. So it goes through a register as one, and once more as lanes, and C sees no way from one to
// the other. A list or a loan has at most 4,000,000,000 bytes, see LIMIT_, so there a half is never a small distance.
#if !defined PROVE && !defined SAME && (defined __x86_64__ || defined __aarch64__ && defined __ARM_NEON)
#define SPREAD_(T, x) PASSED_AS_(T, x)
#define SPREAD_REAL_(x) ({ __auto_type x_ = (x); if (!__builtin_constant_p(x_)) __asm__("" : LANE_(x_)); x_; })
#define SPREAD_ALL_(x) __asm__("" : "+m"(x))                // a record
#define ACROSS_(how, x, y) __asm__("" : how(x)); memcpy(&y, &x, sizeof(x)); __asm__("" : how(y));
#define EACH_(T, L, ...) { typedef T Loose_ __attribute__((aligned(1), may_alias)); for (u32 k_ = 0; k_ < sizeof(all_) / sizeof(T); k_++) { T part_; L lanes_; __VA_ARGS__ } }
#define IN_(how, T, L) EACH_(T, L, part_ = ((const volatile Loose_ *)from_)[k_]; ACROSS_(how, part_, lanes_) memcpy((u8 *)&all_ + k_ * sizeof(T), &lanes_, sizeof(T));)
#define OUT_(how, T, L) EACH_(T, L, memcpy(&lanes_, (const u8 *)&all_ + k_ * sizeof(T), sizeof(T)); ACROSS_(how, lanes_, part_) ((volatile Loose_ *)to_)[k_] = part_;)
#define PARTS_(do_) if (sizeof(all_) < 4) do_("+r", u16, u16) else if (sizeof(all_) < 8) do_(LANE_, float, float) else if (sizeof(all_) < 16) do_(LANE_, double, Halved_) else do_(LANE_, unsigned __int128, Register_)
#if defined __AVX__ && !defined ALL_SEEN                      // here one instruction moves more than such a number has, and C doesn't look at what stands in the text of one
#define WIDE_(...) if (sizeof(all_) % sizeof(Widest_) == 0) EACH_(Widest_, Widest_, __VA_ARGS__) else
#ifdef __AVX512F__
#define MOVE_ "vmovdqu64 %1, %0"
#else
#define MOVE_ "vmovdqu %1, %0"
#endif
#else
#define WIDE_(...)
#endif
#define READ_(v, from) do { const void *from_ = (from); __typeof__(v) all_; \
    WIDE_(__asm__(MOVE_ : "=x"(part_) : "m"(((const Loose_ *)from_)[k_])); (void)lanes_; memcpy((u8 *)&all_ + k_ * sizeof(part_), &part_, sizeof(part_));) PARTS_(IN_) (v) = all_; } while (0)
#define WRITE_(to, v) do { void *to_ = (to); const __auto_type all_ = (v); \
    WIDE_((void)lanes_; memcpy(&part_, (const u8 *)&all_ + k_ * sizeof(part_), sizeof(part_)); __asm__(MOVE_ : "=m"(((Loose_ *)to_)[k_]) : "x"(part_));) PARTS_(OUT_) } while (0)
#else
#define SPREAD_(T, x) (x)
#define SPREAD_REAL_(x) (x)
#define SPREAD_ALL_(x) ((void)0)
#define READ_(v, from) memcpy(&(v), from, sizeof(v))
#define WRITE_(to, v) memcpy(to, &(v), sizeof(v))
#endif
// What a loop is given that was asked for by what its turns do. C knows nothing else of it, wherever it comes from, except a number that is known now: see rows.py.
#if defined SHIP && !defined SAME
#define HIDDEN_(x) PASSED_(x)
// NOTHING_ is 0, and C doesn't know that. From there a loop counts, if its turns work with their number. For if it has as many turns as a vector has lanes, C would know each lane, and that they aren't the same. Up to version 23
// it then makes one instruction of `x - c if x > c - 1 else 0` that stops at 0. But if c is 0 in a lane, nothing is larger than c - 1 there, and it gives x. In lanes that are written by hand it doesn't see what was added: see ADDED_.
#define NOTHING_ ({ i64 o_ = 0; __asm__("" : "+r"(o_)); o_; })
#else
#define HIDDEN_(x) (x)
#define NOTHING_ ((i64)0)
#endif
// PART_(x) is x, which is compared, and Clang for x86-64 knows nothing else of it. Up to version 23 it makes `x + (y == 0)` of `x if y > 1 else 1`, also if y is only the low part of x. It finds out by itself that it is, as of two numbers that a
// loop counts up side by side. But it has to see that in what is compared. So that, or the answer, goes through a register. Whoever looks at what comes out leaves this away first: see joins.py. LLP 0068.007.000.
#if defined __x86_64__ && !defined PROVE && !defined SAME && !defined WATCHED
#define PART_(x) PASSED_(x)
#else
#define PART_(x) (x)
#endif
// UNSEEN_(x) is x, but C knows nothing of it, register by register. That is no instruction. It stands where Clang makes a mistake with what it knows. LLP 0068.007.000 has a program for each, and tests/two_ops.py looks for more.
#if defined PROVE || defined SAME
#define UNSEEN_(v) (v)
#else
#define BY_(does, how, T, v) { T h_[sizeof(v) / sizeof(T) + 1]; memcpy(h_, &(v), sizeof(v)); for (u32 k_ = 0; k_ < sizeof(v) / sizeof(T); k_++) __asm__(does : how(h_[k_])); memcpy(&(v), h_, sizeof(v)); }
#define THROUGH_(how, T, v) BY_("", how, T, v)
#define UNSEEN_(v) __extension__({ __auto_type v_ = (v); if (sizeof(v_) < 4) THROUGH_("+r", u16, v_) else if (sizeof(v_) < 8) THROUGH_(LANE_, float, v_) else if (sizeof(v_) < 16) THROUGH_(LANE_, double, v_) \
    else if (sizeof(v_) < sizeof(Widest_)) THROUGH_(LANE_, Register_, v_) else THROUGH_(LANE_, Widest_, v_) v_; })
#endif
// - Up to 23, on Arm: of two look-ups in two registers each, whose results go into one vector, it makes one in four. It adds 32 to what the second one looks for, and 224 and more run over there; and where the first one found nothing,
//   from 32 on, there is something now. Of `-fused(a, b, c)` it makes one instruction that works out `-(a * b) - c`, which is 0 and not -0 if nothing is left. So it doesn't see what these two gave.
#if defined __aarch64__
#define FOUND_ UNSEEN_
#else
#define FOUND_(v) (v)
#endif
// - Up to 21, on every machine: where a lane of one factor is 0, it says that nobody needs the other one, which may be anything then, and so may the product. {x, 7} times {0, 5} was {35, 35}, or what a register had in it. So each
//   register is multiplied by itself, and of the two factors it sees one there: a known one only if both are.
#if !defined PROVE && !defined SAME && (defined __apple_build_version__ || __clang_major__ < 22)
#define ONE_FACTOR 1
#define TIMES_(V, x, y) { V a_[sizeof(x) / sizeof(V)], b_[sizeof(x) / sizeof(V)]; memcpy(a_, &(x), sizeof(x)); memcpy(b_, &(y), sizeof(y)); for (u32 r_ = 0; r_ < sizeof(x) / sizeof(V); r_++) { \
    if (__builtin_constant_p(a_[r_][0])) b_[r_] = UNSEEN_(b_[r_]); else a_[r_] = UNSEEN_(a_[r_]); a_[r_] *= b_[r_]; } memcpy(&(x), a_, sizeof(x)); }
#else
#define ONE_FACTOR 0
#define TIMES_(V, x, y) (x) *= (y);
#endif
//   If both factors were made larger, from lanes of half the size H, Arm has an instruction for that, and C doesn't look at what goes into it. `how` is what arm_neon.h calls the type.
#define LONG_(V, H, how, x, y) { V a_[sizeof(x) / 16], b_[sizeof(x) / 16]; memcpy(a_, &(x), sizeof(x)); memcpy(b_, &(y), sizeof(y)); for (u32 r_ = 0; r_ < sizeof(x) / 16; r_++) \
    a_[r_] = (V)__builtin_neon_vmull_v((Halved_)__builtin_convertvector(a_[r_], H), (Halved_)__builtin_convertvector(b_[r_], H), how); memcpy(&(x), a_, sizeof(x)); }
// - Up to 23, on x86-64: of `x & {...} | {...}` with known lanes nothing was left where both have all bits, if none of `x` was needed in that register. So of two vectors that `&` or `|` joins it sees one. On WebAssembly, that keeps it from
//   making one shift of two that a program chooses from.
#if defined __x86_64__ || defined __wasm__
#define ONE_OF_ UNSEEN_
#else
#define ONE_OF_(v) (v)
#endif
// - Up to 23, on every machine: `x - c if x > c - 1 else 0`, see NOTHING_. That can be asked and chosen in many ways, also with `min`, `sub_sat` and `*%`. But it always has to see `x - c`, and of `c` each lane.
//   So of lanes it doesn't see that something was added or taken away.
#define ADDED_ UNSEEN_
//   On Arm it doesn't see what a comparison of words gave either. That is for speed: else it may take the question for any of 64 lanes apart, lane by lane, and put them together again.
#if defined __aarch64__
#define CHOICE_ UNSEEN_
#else
#define CHOICE_(v) (v)
#endif
// - Up to 23, on WebAssembly: lanes of 8 or 16 bits that go to the right, each by a number of its own, still have above them what was cut off, if it knows what they were made of. {128} >> {1} was {192}. It makes
//   such a shift by itself as well: 23 makes {128} >> x of {1} << (7 - x), and both make one of choices, truths and products in loops. So it sees neither what a program moves nor what comes of that, and not that a choice is one, see ONE_OF_.
//   And of all loops it gets only those there whose turns have nothing of that kind: `steady` in rows.py.
#if defined __wasm__ && defined SHIP && !defined SAME
#define UNSTEADY 0
#define SHIFTED_ UNSEEN_
#else
#define UNSTEADY 1
#define SHIFTED_(v) (v)
#endif
// - Up to 22, on WebAssembly: `x if x <= y else y` of floats in lanes gives the other one of two zeros, as it takes the instruction for `<`. So it doesn't see what a comparison gives there.
//   And what a comparison gave for 32 or 64 lanes it asks in parts of 16, and puts them together with `16 << x` where `x << 16` was meant. `x.join(y).all()` said no where all were set. So whoever asks more than 16 lanes
//   doesn't let it see where they come from. That is each `__builtin_reduce_`.
#if defined __wasm__ && __clang_major__ < 23 && defined SHIP && !defined SAME
#define COMPARED_ UNSEEN_
#define ASKED_(v) __extension__({ __auto_type a_ = (v); if (sizeof(a_) / sizeof(a_[0]) > 16) THROUGH_(LANE_, Register_, a_) a_; })
#else
#define COMPARED_(v) (v)
#define ASKED_(v) (v)
#endif
// - Up to 23, on every machine: what is 0 in a lane on both sides of `/` was 0 afterwards, and not a NaN. So it doesn't see what is divided. By what may stay visible, as `x / 2.0` becomes `x * 0.5`.
// - From 23 on, on every machine: if the two sides of a minimum can't be two zeros with different signs, it says that the sign of a zero is nothing to it, and forgets it on the way there as well. Of `max(-1.0, x + 0.0)` it left
//   `max(-1.0, x)`, which is -0 for -0. So it sees neither side. That costs a loop its vectors.
#if __clang_major__ >= 23
#define SIDE_ UNSEEN_
#else
#define SIDE_(v) (v)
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
#define LIMIT_(size) ((size) > 1 && BYTES_(size) / (size) < MOST ? (u32)(BYTES_(size) / (size)) : MOST)
#define BYTES_(size) ((size) < 1 << 20 ? 4000000000ull : 1ull << 47)      // and none has more bytes than this: see HALVES. If an element is as large as a megabyte, it is what a machine can have, so nobody ever counts bytes in vain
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
#define SIZED(x) __builtin_assume((x).len <= LIMIT_(sizeof *(x).p))
#else
#define SIZED(x) ((x).len <= MOST ? (void)0 : abort())
#endif
#define LENT(p, n) ((n) ? (p) : (__typeof__(p))16)            // what has no elements may lie nowhere, or where no word may begin. C may ask for a place, so it gets one
static inline u32 wix(u32 i, u32 n, int at) { if (__builtin_expect(i >= n, 0)) stops(at); return i; }
static inline u64 ix(u64 i, u64 n, int at) { if (__builtin_expect(i >= n, 0)) stops(at); return i; }
#if __SIZEOF_POINTER__ == 4                                 // what whoever calls lays at the very end of 4 GB would end at 0
static inline bool lie_apart(const void *a, u64 n, const void *b, u64 m) { u64 x = (uintptr_t)a, y = (uintptr_t)b; return !(n && m && x < y + m && y < x + n); }
#else
static inline bool lie_apart(const void *a, u64 n, const void *b, u64 m) { return !(n && m && (const u8 *)a < (const u8 *)b + m && (const u8 *)b < (const u8 *)a + n); }
#endif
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
#define MOVED(wrap, rotl, seen, t, bits) static inline t wrap(t a, u32 n) { return n >= bits ? 0 : (t)(seen((u64)a) << n); } \
    static inline t rotl(t a, u32 n) { u64 x = seen((u64)a & (~0ull >> (64 - bits))); n &= bits - 1; return n ? (t)(x << n | x >> (bits - n)) : a; }
#define WORD(t, bits, S) \
    OP(add, t, return !__builtin_add_overflow(a, b, r);) OP(sub, t, if (S) return !__builtin_sub_overflow(a, b, r); *r = (t)(a - b); return a >= b;) OP(mul, t, return !__builtin_mul_overflow(a, b, r);) \
    OP(div, t, if (!b || (S && b == (t)-1 && a == (t)((u64)1 << (bits - 1)))) return 0; *r = (t)(a / b); return 1;) \
    OP(rem, t, if (!b || (S && b == (t)-1 && a == (t)((u64)1 << (bits - 1)))) return 0; *r = (t)(a % b); return 1;) \
    OP2(shl, t, u32, if (b >= bits) return 0; *r = (t)((u64)a << b); return (t)(*r >> b) == a;) \
    OP2(shr, t, u32, if (b >= bits) return 0; *r = (t)(a >> b); return 1;) \
    MOVED(wrap_##t, rotl_##t, whole_, t, bits) MOVED(wrap_text_##t, rotl_text_##t, (u64), t, bits) \
    static inline t min_##t(t a, t b) { return PART_(a) < PART_(b) ? a : b; } static inline t max_##t(t a, t b) { return PART_(a) > PART_(b) ? a : b; } \
    static inline bool eq_##t(const t##_ *a, const t##_ *b) { return PART_(*a) == PART_(*b); } \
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
// Clang makes one comparison of `a < c || b < c`, and Arm's instruction for that loses `b < c` if `a` is a NaN that signals: see joins.py. What is QUIET doesn't signal. Clang would drop it if it stood on both
// sides, so BOTH says it in two ways. That takes time, so whoever looks at what comes out leaves it out first.
// Clang 18 and 19 know the builtin for it, and then have no instruction for that. So they get the one that later ones take, for one number or for a register of them: a 1 has other bits at its start as an f32 than as an f64.
#if defined __aarch64__ && !defined PROVE && !defined WATCHED
#if __clang_major__ >= 20
#define QUIET(x) __builtin_elementwise_canonicalize(x)
#else
#define QUIET(x) __extension__({ __auto_type q_ = (x); __typeof__(q_) one_ = {1}; u32 f32s_; memcpy(&f32s_, &one_, 4); if (sizeof(q_) < 8) BY_("fminnm %s0, %s0, %s0", "+w", float, q_) \
    else if (sizeof(q_) < 16) { if (f32s_) BY_("fminnm %0.2s, %0.2s, %0.2s", "+w", double, q_) else BY_("fminnm %d0, %d0, %d0", "+w", double, q_) } \
    else if (f32s_) BY_("fminnm %0.4s, %0.4s, %0.4s", "+w", Register_, q_) else BY_("fminnm %0.2d, %0.2d, %0.2d", "+w", Register_, q_) q_; })
#endif
#define BOTH(a, op, b) (QUIET(a) op -QUIET(-(b)))
#else
#define QUIET(x) (x)
#define BOTH(a, op, b) ((a) op (b))
#endif
#if defined PROVE || !__has_builtin(__builtin_elementwise_minimum)
#define LEAST(t, w) static inline t min_##t(t a, t b) { return a != a || b != b ? NAN_##t : a < b || (a == b && raw_##t(a) >> (sizeof(w) * 8 - 1)) ? a : b; } \
    static inline t max_##t(t a, t b) { return a != a || b != b ? NAN_##t : a > b || (a == b && !(raw_##t(a) >> (sizeof(w) * 8 - 1))) ? a : b; }
#else
#define LEAST(t, w) static inline t min_##t(t a, t b) { return __builtin_elementwise_minimum(SIDE_(a), SIDE_(b)); } static inline t max_##t(t a, t b) { return __builtin_elementwise_maximum(SIDE_(a), SIDE_(b)); }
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
#define WHOLE(t, F) static inline t rem_##t(t a, t b) { return __builtin_fmod##F(a, b); } static inline t fused_##t(t a, t b, t c) { return FOUND_(FUSED_(F, a, b, c)); } \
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
#define THERE_UNSET(p, n) __CPROVER_havoc_slice(p, n)
#else
static u64 junk;                                            // 0, or what the next one is full of
#define UNSET(x) unset(&(x), sizeof (x))
#define THERE_UNSET(p, n) unset(p, n)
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
    return of_bits_u64(nondet_real_u64());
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
    return of_bits_u32(nondet_real_u32());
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
// a u64 was once stored in a u8 like that. So for whoever compiles this it is an error.
#pragma clang diagnostic error "-Wimplicit-int-conversion"
#ifdef __wasm__                                              // there a size has 32 bits, and no list is longer than that: see LIMIT_
#pragma clang diagnostic ignored "-Wshorten-64-to-32"
#else
#pragma clang diagnostic error "-Wshorten-64-to-32"
#endif
#pragma clang diagnostic error "-Wsign-conversion"
#pragma clang diagnostic error "-Wimplicit-float-conversion"
#pragma clang diagnostic error "-Wimplicit-int-float-conversion"
#pragma clang diagnostic error "-Wvector-conversion"
#pragma clang diagnostic error "-Wdeprecate-lax-vec-conv-all"
#pragma clang diagnostic error "-Wint-conversion"
#pragma clang diagnostic error "-Wincompatible-pointer-types"
#pragma clang diagnostic error "-Wimplicit-function-declaration"
#endif
