#include <stdint.h>
#include <stdlib.h>
#include <string.h>
typedef uint32_t u32; typedef uint64_t u64;
typedef struct { u32 *p; u32 len, room; } L;
__attribute__((noinline, cold, preserve_most)) static void more(void *l, u64 n, u64 size) { L *x = l; u64 want = x->room * 2ull; if (want < n) want = n; if (want < 4) want = 4; if (want >> 32) abort(); void *p = realloc(x->p, want * size); if (!p) abort(); x->p = p; x->room = (u32)want; }
static inline void add(L *l, u32 x) { if (__builtin_expect(l->len == l->room, 0)) more(l, l->len + 1ull, 4); l->p[l->len++] = x; }
__attribute__((noinline)) u64 c_push(const u32 *xs, u32 n) { L l = {0}; for (u32 i = 0; i < n; i++) if (xs[i] % 3) add(&l, xs[i]); u64 s = l.len; for (u32 i = 0; i < l.len; i += 97) s += l.p[i]; free(l.p); return s; }
