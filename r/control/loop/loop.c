// The interpreter of loop.lsrr in C: with -DTAIL each instruction is a function that jumps to the next one, otherwise a label.
#include <stdint.h>
#include <stdbool.h>
typedef uint8_t u8; typedef uint16_t u16; typedef uint32_t u32; typedef uint64_t u64; typedef int32_t i32; typedef double f64;
#define REF 0xfffa000000000000ull
#define num(x) ((x) < REF)
#define LIKELY(x) __builtin_expect(!!(x), 1)
static inline f64 dbl(u64 x) { f64 r; __builtin_memcpy(&r, &x, 8); return r; }
static inline u64 bits(f64 x) { u64 r; __builtin_memcpy(&r, &x, 8); return r; }
static inline bool idx(f64 x, u32 *n) { int same; i32 i; __asm__("fjcvtzs %w0, %d2" : "=r"(i), "=@cceq"(same) : "w"(x)); *n = (u32)i; return same; }
#define U32(p) (*(const u32 *)(p))
#define H32(at) (*(u32 *)(h + (u32)(at)))
#define H64(at) (*(u64 *)(h + (u32)(at)))
struct Frame { const u16 *pc; u64 *R; };
static __attribute__((noinline)) u64 odd(u8 *h, const u16 *pc) { h[0]++; return (u64)pc + 1; }
#define A R[pc[0]]
#define B R[pc[1]]
#define C R[pc[2]]
#define MATH(NAME, E) OP(NAME) { u64 p = B, q = C; if (LIKELY(num(p) && num(q))) { f64 x = dbl(p), y = dbl(q); A = bits(E); GO(3); } ODD; }
#define ALLOPS \
  OP(0) A = ks[pc[1]]; GO(2); } \
  OP(1) A = B; GO(2); } \
  MATH(2, x + y) } MATH(3, x - y) } MATH(4, x * y) } \
  OP(5) u64 p = B; if (LIKELY(num(p))) { A = bits(dbl(p) + dbl(ks[pc[2]])); GO(3); } ODD; } \
  OP(6) u64 p = A, q = B; if (LIKELY(num(p) && num(q))) { if (dbl(p) < dbl(q)) { pc = (const u16 *)((const u8 *)pc + (i32)U32(pc + 2)) - 1; GO(0); } GO(4); } ODD; } \
  OP(7) pc = (const u16 *)((const u8 *)pc + (i32)U32(pc)) - 1; GO(0); } \
  OP(8) u64 o = B; u32 n; if (LIKELY((u32)(o >> 32) == REF >> 32) && LIKELY(H32(o) == 13) && LIKELY(idx(dbl(C), &n)) && LIKELY(n < H32((u32)o + 4))) { A = ((u64 *)(h + H32((u32)o + 8)))[n]; GO(3); } ODD; } \
  OP(9) u64 o = A; u32 n; if (LIKELY((u32)(o >> 32) == REF >> 32) && LIKELY(H32(o) == 13) && LIKELY(idx(dbl(B), &n)) && LIKELY(n < H32((u32)o + 4))) { ((u64 *)(h + H32((u32)o + 8)))[n] = C; GO(3); } ODD; } \
  OP(10) u64 o = B; const u32 *c = (const u32 *)(cs + pc[2]); if (LIKELY((u32)(o >> 32) == REF >> 32) && LIKELY(H32(o) == c[0])) { A = *(u64 *)(h + (u32)o + c[1]); GO(3); } ODD; } \
  OP(11) sp->pc = pc, sp->R = R, sp++; R += pc[1]; pc = (const u16 *)(h + U32(pc + 2)); GO(0); } \
  OP(12) u64 x = A; sp--; pc = sp->pc, R = sp->R; A = x; GO(4); } \
  OP(13) return A; }
#ifdef TAIL
#define ARGS const u16 *pc, u64 *R, struct Frame *sp, const struct Op *L, u8 *h, const u64 *ks, const u64 *cs
#define ALL pc, R, sp, L, h, ks, cs
#define LOOPS __attribute__((preserve_none))
struct Op { LOOPS u64 (*go)(ARGS); };
#define GO(n) do { u32 o_ = pc[n]; pc += (n) + 1; __attribute__((musttail)) return L[o_].go(ALL); } while (0)
static LOOPS __attribute__((noinline)) u64 rare(ARGS) { return odd(h, pc); }
#define ODD __attribute__((musttail)) return rare(ALL)
#define OP(k) static LOOPS u64 op_##k(ARGS) {
ALLOPS
static const struct Op ops[] = {{op_0},{op_1},{op_2},{op_3},{op_4},{op_5},{op_6},{op_7},{op_8},{op_9},{op_10},{op_11},{op_12},{op_13}};
u64 run(u8 *h, u32 start, u32 regs, u32 ks, u32 cs, u32 frames) { const u16 *pc = (const u16 *)(h + start); return ops[*pc].go(pc + 1, (u64 *)(h + regs), (struct Frame *)(h + frames), ops, h, (u64 *)(h + ks), (u64 *)(h + cs)); }
#elif !defined S_
#define GO(n) do { u32 o_ = pc[n]; pc += (n) + 1; goto *L[o_]; } while (0)
#define ODD return odd(h, pc)
#define OP(k) op_##k: {
u64 run(u8 *h, u32 start, u32 regs, u32 ks_, u32 cs_, u32 frames) {
  static const void *const L[] = {&&op_0,&&op_1,&&op_2,&&op_3,&&op_4,&&op_5,&&op_6,&&op_7,&&op_8,&&op_9,&&op_10,&&op_11,&&op_12,&&op_13};
  const u16 *pc = (const u16 *)(h + start); u64 *R = (u64 *)(h + regs); struct Frame *sp = (struct Frame *)(h + frames); const u64 *ks = (u64 *)(h + ks_), *cs = (u64 *)(h + cs_);
  GO(0);
  ALLOPS
}
#endif
#ifdef S_
u64 run(u8 *h, u32 start, u32 regs, u32 ks, u32 cs, u32 frames);
#endif
#include <stdio.h>
#include <string.h>
#include <sys/mman.h>
#include "prog.h"
int main(int n, char **v) {
  u8 *h = mmap(0, 0x100100000, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANON | MAP_NORESERVE, -1, 0);
  const char *p = v[1]; const u16 *w = p[0] == 'f' ? fib_ : p[0] == 'd' ? dot_ : prop_; size_t s = p[0] == 'f' ? sizeof fib_ : p[0] == 'd' ? sizeof dot_ : sizeof prop_;
  memcpy(h + 0x10000, w, s);
  u64 *ks = (u64 *)(h + 0x8000); f64 c[] = {0, 1, -1, -2, 2, 20000}; for (int i = 0; i < 6; i++) ks[i] = bits(c[i]);
  ks[6] = REF | 0x1000000, ks[7] = REF | 0x1100000, ks[8] = REF | 0x1200000, ks[9] = bits(1000), ks[10] = bits(35);
  for (int k = 0; k < 2; k++) { u32 *a = (u32 *)(h + 0x1000000 + k * 0x100000); a[0] = 13, a[1] = 1000, a[2] = 0x1000000 + k * 0x100000 + 64; f64 *d = (f64 *)(a + 16); for (int i = 0; i < 1000; i++) d[i] = i * 0.25 + k; }
  u32 *o = (u32 *)(h + 0x1200000); o[0] = 77; for (int i = 0; i < 3; i++) *(f64 *)(o + 2 + 2 * i) = i + 1.5, ((u32 *)(h + 0x9000))[2 * i] = 77, ((u32 *)(h + 0x9000))[2 * i + 1] = 8 + 8 * i;
  printf("%s %.17g\n", p, dbl(run(h, 0x10000, 0x100000, 0x8000, 0x9000, 0x200000)));
}
