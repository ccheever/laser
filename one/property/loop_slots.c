#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <sys/mman.h>
#include "get_s.h"
#define TAGB 0xfffb000000000000ull
#define NULLV 0xfffa000000000002ull
#define REF(r) (0xfffa000000000000ull | (r))
#define W0 ((World *)0x800000000ull)
#define H ((uint8_t *)W0 + offsetof(World, w))
#define KEY(n) (REF(n))
struct Hdr { uint32_t hdr, len, proto, ents; }; struct E { uint64_t key, val; };
__attribute__((noinline)) uint64_t get_slow(uint64_t o, uint32_t name, uint32_t site) { printf("slow %llx %u %u\n", o, name, site); return 0xfffc000000000000ull; }
/* The same in C, with its checks for the kind, the length and the name, and without the masks. */
static inline __attribute__((always_inline)) uint64_t get_c(World *wo, uint64_t o, uint32_t name, uint32_t site) {
  if (__builtin_expect(o > NULLV && o < TAGB, 1)) {
    struct Hdr *d = (struct Hdr *)((uint8_t *)wo->w + 8ull * (uint32_t)o); uint32_t at = wo->cache[site].at;
    if (__builtin_expect(d->hdr - 4u <= 5u && at < d->len, 1)) { struct E *e = (struct E *)((uint8_t *)wo->w + 8ull * d->ents) + at; if (__builtin_expect(e->key == KEY(name), 1)) return e->val; }
  }
  return get_slow(o, name, site);
}
#ifdef USE_S
#define GET(o, n, c) get_s(wo, o, n, c)
#elif defined(NONE)
#define GET(o, n, c) (o)
#else
#define GET(o, n, c) get_c(wo, o, n, c)
#endif
__attribute__((noinline)) uint64_t work(World *wo, uint64_t p, long n) { uint64_t s = 0; for (; n; n--) { p = GET(p, 80, 1); s += GET(p, 96, 2); __asm__ volatile("" : "+r"(p)); } return s; }
int main(void) {
  if (mmap(W0, sizeof(World), 3, MAP_PRIVATE | MAP_ANON | MAP_FIXED | MAP_NORESERVE, -1, 0) != W0) return 1;
  for (uint32_t i = 0; i < 64; i++) { struct Hdr *d = (struct Hdr *)(H + 8 * (0x1000 + i * 8)); uint32_t e = 0x4000 + i * 8; *d = (struct Hdr){ 4, 3, 0, e }; struct E *q = (struct E *)(H + 8 * e); q[1] = (struct E){ KEY(80), REF(0x1000 + (i + 1) % 64 * 8) }; q[2] = (struct E){ KEY(96), i }; }
  W0->cache[1].at = 1; W0->cache[2].at = 2;
  World *volatile hidden = W0; printf("%llu\n", work(hidden, REF(0x1000), 50000000)); return 0;
}
